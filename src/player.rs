use std::fs::{self, OpenOptions};
use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::os::unix::net::UnixStream;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use crate::{comando, erro::Erro};

const NOME_SOCKET: &str = "rusttube-mpv.sock";

/// Formato preferido: H.264 até 720p (único codec com VA-API nesta GPU).
const FORMATO_YTDLP: &str = "bv*[height<=720][vcodec^=avc1]+ba/b[height<=720]";

const ESPERA_SOCKET: Duration = Duration::from_secs(5);
const INTERVALO_ESPERA: Duration = Duration::from_millis(100);
const TEMPO_LIMITE_IPC: Duration = Duration::from_secs(10);

/// Devolve a primeira linha de `mpv --version`, que traz a versão do player.
pub fn versao() -> Result<String, Erro> {
    let saida = comando::capturar("mpv", &["--version"])?;
    Ok(saida
        .lines()
        .next()
        .unwrap_or("versão desconhecida")
        .trim()
        .to_string())
}

/// Caminho do socket IPC, compartilhado entre execuções do RustTube.
///
/// Prefere `XDG_RUNTIME_DIR`, que é privado do usuário. Sem ele, usa um
/// diretório em `/tmp` com o nome do usuário.
pub fn caminho_socket() -> PathBuf {
    if let Ok(diretorio) = std::env::var("XDG_RUNTIME_DIR") {
        if !diretorio.trim().is_empty() {
            return PathBuf::from(diretorio).join(NOME_SOCKET);
        }
    }

    std::env::temp_dir()
        .join(format!("rusttube-{}", identificador_usuario()))
        .join("mpv.sock")
}

/// Caminho do log do mpv, útil quando a reprodução falha.
pub fn caminho_log() -> PathBuf {
    let base = std::env::var("XDG_CACHE_HOME")
        .ok()
        .filter(|diretorio| !diretorio.trim().is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var("HOME")
                .ok()
                .filter(|diretorio| !diretorio.trim().is_empty())
                .map(|diretorio| PathBuf::from(diretorio).join(".cache"))
        })
        .unwrap_or_else(std::env::temp_dir);

    base.join("rusttube").join("mpv.log")
}

fn identificador_usuario() -> String {
    std::env::var("USER")
        .or_else(|_| std::env::var("LOGNAME"))
        .unwrap_or_else(|_| "usuario".to_string())
        .chars()
        .filter(|caractere| {
            caractere.is_ascii_alphanumeric() || *caractere == '-' || *caractere == '_'
        })
        .collect()
}

fn preparar_diretorio(caminho: &Path) -> Result<(), Erro> {
    let Some(diretorio) = caminho.parent() else {
        return Ok(());
    };

    if diretorio.exists() {
        return Ok(());
    }

    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(diretorio)
        .map_err(|fonte| Erro::Ambiente {
            descricao: format!("o diretório {}", diretorio.display()),
            fonte,
        })
}

/// Garante que o mpv esteja rodando com o socket IPC do RustTube.
///
/// Se já houver uma instância respondendo no socket, nada é feito. Caso
/// contrário, inicia o mpv em segundo plano, sem terminal e com a saída em
/// `caminho_log`.
pub fn garantir_mpv() -> Result<(), Erro> {
    let socket = caminho_socket();

    if UnixStream::connect(&socket).is_ok() {
        return Ok(());
    }

    // Socket órfão de uma instância que morreu: remove antes de recriar.
    let _ = fs::remove_file(&socket);
    preparar_diretorio(&socket)?;

    let log = caminho_log();
    preparar_diretorio(&log)?;

    // Evita crescimento indefinido do log entre sessões.
    if fs::metadata(&log)
        .map(|metadados| metadados.len() > 1_000_000)
        .unwrap_or(false)
    {
        let _ = fs::write(&log, b"");
    }

    let arquivo = OpenOptions::new()
        .create(true)
        .append(true)
        .mode(0o600)
        .open(&log)
        .map_err(|fonte| Erro::Ambiente {
            descricao: format!("o log {}", log.display()),
            fonte,
        })?;

    let saida = arquivo.try_clone().map_err(|fonte| Erro::Ambiente {
        descricao: format!("o log {}", log.display()),
        fonte,
    })?;

    Command::new("mpv")
        .arg("--no-config")
        .arg("--idle=yes")
        .arg("--force-window=yes")
        .arg("--geometry=960x540")
        .arg(format!("--input-ipc-server={}", socket.display()))
        .arg("--hwdec=vaapi")
        .arg("--vo=gpu")
        .arg(format!("--ytdl-format={FORMATO_YTDLP}"))
        .arg("--cache=yes")
        .arg("--cache-on-disk=no")
        .stdin(Stdio::null())
        .stdout(Stdio::from(saida))
        .stderr(Stdio::from(arquivo))
        .process_group(0)
        .spawn()
        .map_err(|fonte| {
            if fonte.kind() == io::ErrorKind::NotFound {
                Erro::ProgramaNaoEncontrado {
                    programa: "mpv".to_string(),
                    fonte,
                }
            } else {
                Erro::FalhaAoExecutar {
                    programa: "mpv".to_string(),
                    fonte,
                }
            }
        })?;

    let limite = Instant::now() + ESPERA_SOCKET;
    while Instant::now() < limite {
        if UnixStream::connect(&socket).is_ok() {
            return Ok(());
        }
        std::thread::sleep(INTERVALO_ESPERA);
    }

    Err(Erro::PlayerIndisponivel {
        motivo: format!(
            "o socket não apareceu em {} s; veja o log em {}",
            ESPERA_SOCKET.as_secs(),
            log.display()
        ),
    })
}

/// Carrega uma URL no mpv, iniciando o player se necessário.
pub fn tocar(url: &str) -> Result<(), Erro> {
    validar_url(url)?;
    garantir_mpv()?;

    let mut conexao = Conexao::conectar()?;
    conexao.comando(&[json!("loadfile"), json!(url), json!("replace")])?;
    Ok(())
}

/// Define o estado de pausa. `true` pausa; `false` continua.
pub fn definir_pausa(pausado: bool) -> Result<(), Erro> {
    let mut conexao = Conexao::conectar()?;
    conexao.comando(&[json!("set_property"), json!("pause"), json!(pausado)])?;
    Ok(())
}

/// Alterna entre pausado e tocando, devolvendo o novo estado.
pub fn alternar_pausa() -> Result<bool, Erro> {
    let mut conexao = Conexao::conectar()?;
    conexao.comando(&[json!("cycle"), json!("pause")])?;
    let pausado = conexao
        .consultar("pause")?
        .and_then(|valor| valor.as_bool())
        .unwrap_or(false);
    Ok(pausado)
}

/// Ajusta o volume (0 a 100).
pub fn definir_volume(volume: u32) -> Result<(), Erro> {
    let mut conexao = Conexao::conectar()?;
    conexao.comando(&[json!("set_property"), json!("volume"), json!(volume)])?;
    Ok(())
}

/// Lê o volume atual do mpv.
pub fn consultar_volume() -> Result<f64, Erro> {
    let mut conexao = Conexao::conectar()?;
    conexao
        .consultar("volume")?
        .and_then(|valor| valor.as_f64())
        .ok_or_else(|| Erro::PlayerIndisponivel {
            motivo: "o mpv não devolveu o volume".to_string(),
        })
}

/// Move a reprodução em `segundos` para frente ou para trás.
pub fn mover(segundos: f64) -> Result<(), Erro> {
    let mut conexao = Conexao::conectar()?;
    conexao.comando(&[json!("seek"), json!(segundos), json!("relative")])?;
    Ok(())
}

/// Para o vídeo atual e deixa o mpv ocioso.
pub fn parar() -> Result<(), Erro> {
    let mut conexao = Conexao::conectar()?;
    conexao.comando(&[json!("stop")])?;
    Ok(())
}

/// Encerra o processo do mpv.
///
/// O comando é enviado sem `request_id` porque o mpv fecha a conexão ao sair
/// e não chega a responder.
pub fn sair() -> Result<(), Erro> {
    let mut conexao = Conexao::conectar()?;
    conexao.enviar(&[json!("quit")])?;

    // O mpv costuma deixar o arquivo do socket para trás.
    let _ = fs::remove_file(caminho_socket());
    Ok(())
}

/// Estado resumido do player, usado pelo comando `status` e, no futuro, pela UI.
#[derive(Debug, Clone, PartialEq)]
pub struct EstadoPlayer {
    pub ocioso: bool,
    pub fim: bool,
    pub titulo: Option<String>,
    pub posicao: Option<f64>,
    pub duracao: Option<f64>,
    pub pausado: bool,
    pub volume: Option<f64>,
}

/// Consulta o estado atual do mpv.
pub fn estado() -> Result<EstadoPlayer, Erro> {
    let mut conexao = Conexao::conectar()?;

    Ok(EstadoPlayer {
        ocioso: conexao
            .consultar("idle-active")?
            .and_then(|valor| valor.as_bool())
            .unwrap_or(true),
        fim: conexao
            .consultar("eof-reached")?
            .and_then(|valor| valor.as_bool())
            .unwrap_or(false),
        titulo: conexao
            .consultar("media-title")?
            .and_then(|valor| valor.as_str().map(str::to_string)),
        posicao: conexao
            .consultar("time-pos")?
            .and_then(|valor| valor.as_f64()),
        duracao: conexao
            .consultar("duration")?
            .and_then(|valor| valor.as_f64()),
        pausado: conexao
            .consultar("pause")?
            .and_then(|valor| valor.as_bool())
            .unwrap_or(false),
        volume: conexao
            .consultar("volume")?
            .and_then(|valor| valor.as_f64()),
    })
}

fn validar_url(url: &str) -> Result<(), Erro> {
    if url.starts_with("https://") || url.starts_with("http://") {
        Ok(())
    } else {
        Err(Erro::ArgumentoInvalido(format!(
            "URL inválida: {url} (use http:// ou https://)"
        )))
    }
}

/// Conexão de curta duração com o socket IPC do mpv.
struct Conexao {
    escrita: UnixStream,
    leitura: BufReader<UnixStream>,
    proximo_id: u64,
}

impl Conexao {
    fn conectar() -> Result<Self, Erro> {
        let fluxo =
            UnixStream::connect(caminho_socket()).map_err(|fonte| Erro::PlayerIndisponivel {
                motivo: format!(
                    "não foi possível conectar ao mpv ({fonte}); inicie com `rusttube tocar <url>`"
                ),
            })?;

        fluxo
            .set_read_timeout(Some(TEMPO_LIMITE_IPC))
            .map_err(|fonte| Erro::PlayerIndisponivel {
                motivo: format!("não foi possível configurar o socket IPC: {fonte}"),
            })?;

        let leitura =
            BufReader::new(
                fluxo
                    .try_clone()
                    .map_err(|fonte| Erro::PlayerIndisponivel {
                        motivo: format!("não foi possível duplicar o socket IPC: {fonte}"),
                    })?,
            );

        Ok(Self {
            escrita: fluxo,
            leitura,
            proximo_id: 0,
        })
    }

    /// Envia um comando e espera a resposta com o mesmo `request_id`.
    ///
    /// Eventos e respostas de outros comandos são descartados.
    fn comando(&mut self, partes: &[Value]) -> Result<Value, Erro> {
        self.proximo_id += 1;
        let id = self.proximo_id;

        self.enviar_com_id(partes, Some(id))?;

        loop {
            let Some(resposta) = self.ler_mensagem()? else {
                return Err(Erro::PlayerIndisponivel {
                    motivo: "o mpv encerrou a conexão".to_string(),
                });
            };

            if resposta.get("request_id").and_then(Value::as_u64) != Some(id) {
                continue;
            }

            if resposta.get("error").and_then(Value::as_str) == Some("success") {
                return Ok(resposta.get("data").cloned().unwrap_or(Value::Null));
            }

            let motivo = resposta
                .get("error")
                .and_then(Value::as_str)
                .unwrap_or("erro desconhecido")
                .to_string();

            return Err(Erro::ComandoRejeitado {
                comando: descrever(partes),
                motivo,
            });
        }
    }

    /// Envia um comando sem esperar resposta (usado por `quit`).
    fn enviar(&mut self, partes: &[Value]) -> Result<(), Erro> {
        self.enviar_com_id(partes, None)
    }

    fn enviar_com_id(&mut self, partes: &[Value], id: Option<u64>) -> Result<(), Erro> {
        let mut mensagem = json!({ "command": partes });
        if let Some(id) = id {
            mensagem["request_id"] = json!(id);
        }

        writeln!(self.escrita, "{mensagem}").map_err(|fonte| Erro::PlayerIndisponivel {
            motivo: format!("falha ao enviar comando ao mpv: {fonte}"),
        })?;

        self.escrita
            .flush()
            .map_err(|fonte| Erro::PlayerIndisponivel {
                motivo: format!("falha ao enviar comando ao mpv: {fonte}"),
            })
    }

    fn ler_mensagem(&mut self) -> Result<Option<Value>, Erro> {
        loop {
            let mut linha = String::new();
            let lidos =
                self.leitura
                    .read_line(&mut linha)
                    .map_err(|fonte| Erro::PlayerIndisponivel {
                        motivo: format!("falha ao ler do mpv: {fonte}"),
                    })?;

            if lidos == 0 {
                return Ok(None);
            }

            match serde_json::from_str(&linha) {
                Ok(mensagem) => return Ok(Some(mensagem)),
                Err(_) => continue,
            }
        }
    }

    /// Consulta uma propriedade; `None` quando o mpv não a tem no momento
    /// (por exemplo, `time-pos` com o player ocioso).
    fn consultar(&mut self, propriedade: &str) -> Result<Option<Value>, Erro> {
        match self.comando(&[json!("get_property"), json!(propriedade)]) {
            Ok(valor) => Ok(Some(valor)),
            Err(Erro::ComandoRejeitado { .. }) => Ok(None),
            Err(erro) => Err(erro),
        }
    }
}

fn descrever(partes: &[Value]) -> String {
    partes
        .iter()
        .map(|parte| {
            parte
                .as_str()
                .map(str::to_string)
                .unwrap_or_else(|| parte.to_string())
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn aceita_http_e_https() {
        assert!(validar_url("https://www.youtube.com/watch?v=abc").is_ok());
        assert!(validar_url("http://exemplo.com/video").is_ok());
    }

    #[test]
    fn rejeita_url_sem_esquema() {
        assert!(matches!(
            validar_url("www.youtube.com/watch?v=abc"),
            Err(Erro::ArgumentoInvalido(_))
        ));
        assert!(matches!(
            validar_url("file:///etc/passwd"),
            Err(Erro::ArgumentoInvalido(_))
        ));
    }

    #[test]
    fn sanitiza_nome_de_usuario() {
        assert_eq!(identificador_usuario().contains('/'), false);
    }

    #[test]
    fn descreve_comando_com_varios_tipos() {
        assert_eq!(
            descrever(&[json!("set_property"), json!("volume"), json!(50)]),
            "set_property volume 50"
        );
    }
}

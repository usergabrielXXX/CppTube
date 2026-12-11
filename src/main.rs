mod comando;
mod diagnostico;
mod erro;
mod player;
mod ytdlp;

use std::process::ExitCode;

fn main() -> ExitCode {
    match executar() {
        Ok(()) => ExitCode::SUCCESS,
        Err(erro) => {
            eprintln!("erro: {erro}");
            ExitCode::FAILURE
        }
    }
}

fn executar() -> Result<(), erro::Erro> {
    let comando = std::env::args().nth(1);

    match comando.as_deref() {
        None | Some("ajuda") | Some("--ajuda") | Some("-h") => {
            imprimir_ajuda();
            Ok(())
        }
        Some("versao") | Some("--versao") | Some("-V") => {
            println!("RustTube {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Some("diagnostico") => diagnostico::executar(),
        Some(desconhecido) => Err(erro::Erro::ComandoDesconhecido(desconhecido.to_string())),
    }
}

fn imprimir_ajuda() {
    println!(
        "\
RustTube — player de YouTube leve

Uso:
  rusttube <comando>

Comandos:
  diagnostico    mostra yt-dlp, mpv e o caminho do socket IPC
  ajuda          mostra esta ajuda
  versao         mostra a versão

Planejados:
  buscar <termo>   busca vídeos via yt-dlp
  tocar <url>      abre um vídeo no mpv"
    );
}

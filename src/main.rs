mod comando;
mod diagnostico;
mod erro;
mod formato;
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
    let mut argumentos = std::env::args().skip(1);
    let comando = argumentos.next();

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
        Some("buscar") => {
            let termo = argumentos.collect::<Vec<_>>().join(" ");
            executar_busca(&termo)
        }
        Some(desconhecido) => Err(erro::Erro::ComandoDesconhecido(desconhecido.to_string())),
    }
}

fn executar_busca(termo: &str) -> Result<(), erro::Erro> {
    let termo = termo.trim();

    if termo.is_empty() {
        return Err(erro::Erro::ArgumentoAusente("buscar <termo>".to_string()));
    }

    let videos = ytdlp::buscar(termo, ytdlp::LIMITE_PADRAO)?;

    if videos.is_empty() {
        println!("nenhum resultado para: {termo}");
        return Ok(());
    }

    let quantidade = if videos.len() == 1 {
        "1 resultado".to_string()
    } else {
        format!("{} resultados", videos.len())
    };

    println!("{quantidade} para \"{termo}\":");
    println!();

    for (indice, video) in videos.iter().enumerate() {
        let canal = video.canal.as_deref().unwrap_or("canal desconhecido");

        println!("{}. {}", indice + 1, video.titulo);
        println!(
            "   {canal} · {} · {}",
            formato::duracao(video.duracao_segundos),
            formato::visualizacoes(video.visualizacoes)
        );
        println!("   {}", video.url);
        println!();
    }

    Ok(())
}

fn imprimir_ajuda() {
    println!(
        "\
RustTube — player de YouTube leve

Uso:
  rusttube <comando>

Comandos:
  buscar <termo>   busca vídeos via yt-dlp
  diagnostico      mostra yt-dlp, mpv e o caminho do socket IPC
  ajuda            mostra esta ajuda
  versao           mostra a versão

Planejados:
  tocar <url>      abre um vídeo no mpv"
    );
}

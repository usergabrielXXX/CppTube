use crate::erro::Erro;
use crate::{player, ytdlp};

/// Mostra as dependências externas e o ambiente usado pelo player.
pub fn executar() -> Result<(), Erro> {
    println!("RustTube {}", env!("CARGO_PKG_VERSION"));
    println!();

    imprimir_dependencia("yt-dlp", ytdlp::versao());
    imprimir_dependencia("mpv", player::versao());

    println!();
    imprimir_ambiente();

    Ok(())
}

fn imprimir_dependencia(nome: &str, resultado: Result<String, Erro>) {
    match resultado {
        Ok(versao) => println!("{nome}: {versao}"),
        Err(erro @ Erro::ProgramaNaoEncontrado { .. }) => {
            println!("{nome}: não encontrado ({erro})")
        }
        Err(erro) => println!("{nome}: erro ({erro})"),
    }
}

fn imprimir_ambiente() {
    println!("socket do mpv: {}", player::caminho_socket().display());
    println!("log do mpv: {}", player::caminho_log().display());
    println!("próxima parte: interface Relm4/GTK4 ligada à busca");
}

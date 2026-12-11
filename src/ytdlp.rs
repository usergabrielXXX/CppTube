use crate::{comando, erro::Erro};

/// Devolve a versão do yt-dlp instalado.
pub fn versao() -> Result<String, Erro> {
    Ok(comando::capturar("yt-dlp", &["--version"])?
        .trim()
        .to_string())
}

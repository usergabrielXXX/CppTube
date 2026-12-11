use crate::{comando, erro::Erro};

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

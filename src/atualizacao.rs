use serde_json::Value;

use crate::{comando, erro::Erro};

const REPO: &str = "usergabrielXXX/RustTube";
const API_LATEST: &str = "https://api.github.com/repos/usergabrielXXX/RustTube/releases/latest";

#[derive(Debug, Clone)]
pub struct Atualizacao {
    pub versao_atual: String,
    pub versao_nova: String,
    pub url: String,
    pub asset_deb: Option<String>,
}

pub fn verificar() -> Result<Option<Atualizacao>, Erro> {
    let corpo = comando::capturar(
        "curl",
        &[
            "-fsSL",
            "-H",
            "Accept: application/vnd.github+json",
            "-H",
            "User-Agent: RustTube",
            API_LATEST,
        ],
    )?;

    let v: Value = serde_json::from_str(&corpo).map_err(|e| Erro::RespostaInvalida {
        programa: "GitHub".to_string(),
        motivo: e.to_string(),
    })?;

    let tag = v
        .get("tag_name")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .trim()
        .trim_start_matches('v')
        .to_string();
    if tag.is_empty() {
        return Ok(None);
    }

    let atual = env!("CARGO_PKG_VERSION").to_string();
    if !versao_mais_nova(&tag, &atual) {
        return Ok(None);
    }

    let url = v
        .get("html_url")
        .and_then(Value::as_str)
        .unwrap_or(&format!("https://github.com/{REPO}/releases/latest"))
        .to_string();

    let asset_deb = v
        .get("assets")
        .and_then(Value::as_array)
        .and_then(|assets| {
            assets.iter().find_map(|a| {
                let nome = a.get("name").and_then(Value::as_str).unwrap_or("");
                let url = a.get("browser_download_url").and_then(Value::as_str)?;
                if nome.ends_with(".deb") {
                    Some(url.to_string())
                } else {
                    None
                }
            })
        });

    Ok(Some(Atualizacao {
        versao_atual: atual,
        versao_nova: tag,
        url,
        asset_deb,
    }))
}

pub fn instalar_deb(url: &str) -> Result<(), Erro> {
    let destino = "/tmp/rusttube-update.deb".to_string();
    comando::capturar("curl", &["-fL", "-o", &destino, url])?;
    // pkexec atualiza sem desinstalar manualmente.
    comando::capturar("pkexec", &["dpkg", "-i", &destino])?;
    Ok(())
}

fn versao_mais_nova(nova: &str, atual: &str) -> bool {
    let parse = |s: &str| {
        s.split('.')
            .map(|p| p.parse::<u32>().unwrap_or(0))
            .collect::<Vec<_>>()
    };
    let n = parse(nova);
    let a = parse(atual);
    for i in 0..n.len().max(a.len()) {
        let nv = *n.get(i).unwrap_or(&0);
        let av = *a.get(i).unwrap_or(&0);
        if nv > av {
            return true;
        }
        if nv < av {
            return false;
        }
    }
    false
}

#[cfg(test)]
mod testes {
    use super::versao_mais_nova;
    #[test]
    fn compara_versoes() {
        assert!(versao_mais_nova("0.2.0", "0.1.0"));
        assert!(versao_mais_nova("0.1.1", "0.1.0"));
        assert!(!versao_mais_nova("0.1.0", "0.1.0"));
        assert!(!versao_mais_nova("0.0.9", "0.1.0"));
    }
}

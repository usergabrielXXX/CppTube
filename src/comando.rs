use std::process::Command;

use crate::erro::Erro;

/// Executa um programa e devolve a saída padrão.
///
/// Programas ausentes viram `Erro::ProgramaNaoEncontrado`, para o diagnóstico
/// distinguir "não instalado" de "falhou".
pub fn capturar(programa: &str, argumentos: &[&str]) -> Result<String, Erro> {
    let saida = Command::new(programa)
        .args(argumentos)
        .output()
        .map_err(|fonte| {
            if fonte.kind() == std::io::ErrorKind::NotFound {
                Erro::ProgramaNaoEncontrado {
                    programa: programa.to_string(),
                    fonte,
                }
            } else {
                Erro::FalhaAoExecutar {
                    programa: programa.to_string(),
                    fonte,
                }
            }
        })?;

    if !saida.status.success() {
        return Err(Erro::ComandoFalhou {
            programa: programa.to_string(),
            codigo: saida.status.code(),
            saida_erro: String::from_utf8_lossy(&saida.stderr).trim().to_string(),
        });
    }

    Ok(String::from_utf8_lossy(&saida.stdout).into_owned())
}

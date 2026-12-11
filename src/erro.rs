use std::fmt;
use std::io;

/// Erros do aplicativo, com mensagens em português.
#[derive(Debug)]
pub enum Erro {
    ComandoDesconhecido(String),
    ProgramaNaoEncontrado {
        programa: String,
        fonte: io::Error,
    },
    FalhaAoExecutar {
        programa: String,
        fonte: io::Error,
    },
    ComandoFalhou {
        programa: String,
        codigo: Option<i32>,
        saida_erro: String,
    },
    ArgumentoAusente(String),
    RespostaInvalida {
        programa: String,
        motivo: String,
    },
}

impl fmt::Display for Erro {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ComandoDesconhecido(comando) => {
                write!(f, "comando desconhecido: {comando} (use --ajuda)")
            }
            Self::ProgramaNaoEncontrado { programa, .. } => {
                write!(f, "programa não encontrado: {programa}")
            }
            Self::FalhaAoExecutar { programa, fonte } => {
                write!(f, "falha ao executar {programa}: {fonte}")
            }
            Self::ComandoFalhou {
                programa,
                codigo,
                saida_erro,
            } => {
                write!(f, "{programa} falhou")?;
                if let Some(codigo) = codigo {
                    write!(f, " (código {codigo})")?;
                }
                if !saida_erro.is_empty() {
                    write!(f, ": {saida_erro}")?;
                }
                Ok(())
            }
            Self::ArgumentoAusente(argumento) => {
                write!(f, "falta o argumento: {argumento}")
            }
            Self::RespostaInvalida { programa, motivo } => {
                write!(f, "{programa} devolveu uma resposta inesperada: {motivo}")
            }
        }
    }
}

impl std::error::Error for Erro {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::ProgramaNaoEncontrado { fonte, .. } | Self::FalhaAoExecutar { fonte, .. } => {
                Some(fonte)
            }
            _ => None,
        }
    }
}

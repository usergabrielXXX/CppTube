/// Formata a duração em segundos como `m:ss` ou `h:mm:ss`.
pub fn duracao(segundos: Option<u64>) -> String {
    match segundos {
        None => "duração desconhecida".to_string(),
        Some(total) => {
            let horas = total / 3600;
            let minutos = (total % 3600) / 60;
            let segundos = total % 60;

            if horas > 0 {
                format!("{horas}:{minutos:02}:{segundos:02}")
            } else {
                format!("{minutos}:{segundos:02}")
            }
        }
    }
}

/// Formata a contagem de visualizações com separador de milhares.
pub fn visualizacoes(total: Option<u64>) -> String {
    match total {
        None => "visualizações desconhecidas".to_string(),
        Some(1) => "1 visualização".to_string(),
        Some(valor) => format!("{} visualizações", agrupar_milhares(valor)),
    }
}

fn agrupar_milhares(valor: u64) -> String {
    let digitos: Vec<char> = valor.to_string().chars().rev().collect();
    let mut blocos: Vec<String> = digitos
        .chunks(3)
        .map(|bloco| bloco.iter().rev().collect())
        .collect();

    blocos.reverse();
    blocos.join(".")
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn formata_duracao_curta() {
        assert_eq!(duracao(Some(35)), "0:35");
        assert_eq!(duracao(Some(635)), "10:35");
    }

    #[test]
    fn formata_duracao_longa() {
        assert_eq!(duracao(Some(3600)), "1:00:00");
        assert_eq!(duracao(Some(3725)), "1:02:05");
    }

    #[test]
    fn duracao_ausente() {
        assert_eq!(duracao(None), "duração desconhecida");
    }

    #[test]
    fn formata_visualizacoes() {
        assert_eq!(visualizacoes(Some(1)), "1 visualização");
        assert_eq!(visualizacoes(Some(999)), "999 visualizações");
        assert_eq!(visualizacoes(Some(1000)), "1.000 visualizações");
        assert_eq!(visualizacoes(Some(23_674_965)), "23.674.965 visualizações");
        assert_eq!(visualizacoes(None), "visualizações desconhecidas");
    }
}

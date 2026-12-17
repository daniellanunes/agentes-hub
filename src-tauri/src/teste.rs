//! Comando de teste do projeto: o Hub roda o comando que a pessoa definiu
//! (nunca um inventado pela IA), na pasta do projeto, e guarda o resultado.

use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

/// Teto de tempo de uma rodada de teste.
pub const TEMPO_TESTE: Duration = Duration::from_secs(600);
/// Quantos caracteres do fim da saída ficam guardados (e vão para a IA corrigir).
const MAX_SAIDA: usize = 6000;

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ResultadoTeste {
    pub comando: String,
    pub passou: bool,
    #[serde(default)]
    pub codigo: Option<i32>,
    /// Final da saída (stdout + stderr).
    pub saida: String,
    pub duracao_ms: u64,
    #[serde(default)]
    pub estourou_tempo: bool,
}

/// Roda `comando` com o `cmd` do Windows na pasta `pasta`, sem abrir janela.
pub async fn rodar(pasta: &str, comando: &str) -> ResultadoTeste {
    let inicio = Instant::now();
    let mut r = ResultadoTeste {
        comando: comando.to_string(),
        passou: false,
        codigo: None,
        saida: String::new(),
        duracao_ms: 0,
        estourou_tempo: false,
    };
    let mut cmd = tokio::process::Command::new("cmd");
    #[cfg(windows)]
    {
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.raw_arg("/D /S /C \"").raw_arg(comando).raw_arg("\"");
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    cmd.arg("/C").arg(comando);
    crate::llm::limpar_ambiente(cmd.as_std_mut());
    cmd.current_dir(pasta)
        .env("PYTHONIOENCODING", "utf-8")
        .env("PYTHONUTF8", "1")
        .env("CI", "1")
        .env("FORCE_COLOR", "0")
        .env("NO_COLOR", "1")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true);
    let filho = match cmd.spawn() {
        Ok(f) => f,
        Err(e) => {
            r.saida = format!("Não consegui rodar o comando: {e}");
            return r;
        }
    };
    let pid = filho.id();
    match tokio::time::timeout(TEMPO_TESTE, filho.wait_with_output()).await {
        Ok(Ok(s)) => {
            r.codigo = s.status.code();
            r.passou = s.status.success();
            let mut t = String::from_utf8_lossy(&s.stdout).into_owned();
            let err = String::from_utf8_lossy(&s.stderr);
            if !err.trim().is_empty() {
                if !t.is_empty() {
                    t.push('\n');
                }
                t.push_str(&err);
            }
            r.saida = final_do_texto(&t, MAX_SAIDA);
        }
        Ok(Err(e)) => r.saida = format!("O comando falhou ao rodar: {e}"),
        Err(_) => {
            r.estourou_tempo = true;
            r.saida = format!("O teste passou de {} minutos e foi interrompido.", TEMPO_TESTE.as_secs() / 60);
            // kill_on_drop mata só o cmd; os processos filhos (python, node…) saem com taskkill /T.
            if let Some(pid) = pid {
                let mut k = std::process::Command::new("taskkill");
                k.args(["/T", "/F", "/PID", &pid.to_string()]);
                #[cfg(windows)]
                {
                    use std::os::windows::process::CommandExt;
                    k.creation_flags(0x0800_0000);
                }
                let _ = k.output();
            }
        }
    }
    r.duracao_ms = inicio.elapsed().as_millis() as u64;
    r
}

/// Os últimos `max` caracteres, começando numa linha inteira.
fn final_do_texto(t: &str, max: usize) -> String {
    let t = t.trim_end();
    let n = t.chars().count();
    if n <= max {
        return t.to_string();
    }
    let corte: String = t.chars().skip(n - max).collect();
    let corte = corte.split_once('\n').map_or(corte.as_str(), |(_, resto)| resto).to_string();
    format!("[… início da saída cortado …]\n{corte}")
}

#[cfg(test)]
mod testes {
    use super::*;

    #[tokio::test]
    async fn roda_comando_e_le_codigo() {
        let pasta = std::env::temp_dir();
        let pasta = pasta.to_str().unwrap();
        let ok = rodar(pasta, "echo tudo certo").await;
        assert!(ok.passou, "{ok:?}");
        assert!(ok.saida.contains("tudo certo"));
        let falha = rodar(pasta, "echo quebrou 1>&2 && exit /b 3").await;
        assert!(!falha.passou);
        assert_eq!(falha.codigo, Some(3));
        assert!(falha.saida.contains("quebrou"));
    }

    #[test]
    fn corta_o_comeco_da_saida() {
        let t = (0..2000).map(|i| format!("linha {i}")).collect::<Vec<_>>().join("\n");
        let f = final_do_texto(&t, 100);
        assert!(f.starts_with("[… início"));
        assert!(f.ends_with("linha 1999"));
    }
}

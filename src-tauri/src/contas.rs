//! Contas com login (Claude Code, Antigravity, OpenCode): modelos que a conta oferece e consumo do plano.
//! Tudo é perguntado ao próprio CLI instalado; nenhuma credencial é lida pelo Agentes Hub.

use crate::llm;
use crate::store;
use serde::Serialize;
use serde_json::{json, Value};
use std::process::Stdio;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

const TEMPO: Duration = Duration::from_secs(45);

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Janela {
    /// Ex.: "Sessão (5 h)", "Semana".
    pub nome: String,
    /// Porcentagem que ainda resta (0–100).
    pub restante: f64,
    /// Quando a janela reinicia (ISO 8601), se a conta informar.
    pub reinicia_em: Option<String>,
}

#[derive(Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct ConsumoConta {
    pub provedor: String,
    pub conta: Option<String>,
    pub plano: Option<String>,
    pub janelas: Vec<Janela>,
    pub nota: Option<String>,
    pub erro: Option<String>,
}

#[derive(Serialize, Clone, Debug)]
pub struct ModeloConta {
    pub id: String,
    pub nome: String,
}

fn comando(exe: &std::path::Path) -> tokio::process::Command {
    let mut cmd = tokio::process::Command::new(exe);
    cmd.current_dir(std::env::temp_dir())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    #[cfg(windows)]
    {
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

async fn rodar(cli: &str, args: &[&str]) -> Result<String, String> {
    let exe = llm::localizar_cli(cli).ok_or_else(|| format!("'{cli}' não instalado"))?;
    let filho = comando(&exe).args(args).spawn().map_err(|e| e.to_string())?;
    let saida = tokio::time::timeout(TEMPO, filho.wait_with_output())
        .await
        .map_err(|_| "demorou demais para responder".to_string())?
        .map_err(|e| e.to_string())?;
    Ok(String::from_utf8_lossy(&saida.stdout).to_string())
}

// ---------- Claude Code ----------

/// Abre o Claude Code em modo de controle (sem rodar tarefa) e pede a lista de modelos e, opcionalmente, o consumo.
async fn sessao_claude(com_consumo: bool) -> Result<(Value, Value), String> {
    let exe = llm::localizar_cli("claude").ok_or("Claude Code não instalado")?;
    let mut filho = comando(&exe)
        .args(["-p", "--input-format", "stream-json", "--output-format", "stream-json", "--verbose", "--strict-mcp-config"])
        .spawn()
        .map_err(|e| e.to_string())?;
    let mut entrada = filho.stdin.take().ok_or("sem stdin")?;
    let mut linhas = BufReader::new(filho.stdout.take().ok_or("sem stdout")?).lines();
    let pedir = |id: &str, pedido: Value| format!("{}\n", json!({ "type": "control_request", "request_id": id, "request": pedido }));
    let trabalho = async {
        entrada.write_all(pedir("i1", json!({ "subtype": "initialize" })).as_bytes()).await.map_err(|e| e.to_string())?;
        let mut init = Value::Null;
        let mut uso = Value::Null;
        while let Some(l) = linhas.next_line().await.map_err(|e| e.to_string())? {
            let Ok(v) = serde_json::from_str::<Value>(&l) else { continue };
            if v["type"] != "control_response" {
                continue;
            }
            let r = &v["response"];
            match r["request_id"].as_str() {
                Some("i1") => {
                    init = r["response"].clone();
                    if !com_consumo {
                        break;
                    }
                    let p = pedir("u1", json!({ "subtype": "get_usage", "skip_behaviors": true }));
                    entrada.write_all(p.as_bytes()).await.map_err(|e| e.to_string())?;
                }
                Some("u1") => {
                    uso = r["response"].clone();
                    break;
                }
                _ => {}
            }
        }
        Ok::<_, String>((init, uso))
    };
    let r = tokio::time::timeout(TEMPO, trabalho).await.map_err(|_| "Claude Code demorou demais".to_string())?;
    let _ = filho.kill().await;
    r
}

fn modelos_do_init(init: &Value) -> Vec<ModeloConta> {
    init["models"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|m| {
            let id = m["value"].as_str()?;
            (id != "default").then(|| ModeloConta { id: id.to_string(), nome: m["displayName"].as_str().unwrap_or(id).to_string() })
        })
        .collect()
}

fn janela_claude(v: &Value, nome: &str) -> Option<Janela> {
    let usado = v["utilization_precise"].as_f64().or_else(|| v["utilization"].as_f64())?;
    Some(Janela {
        nome: nome.into(),
        restante: (100.0 - usado).clamp(0.0, 100.0),
        reinicia_em: v["resets_at"].as_str().map(String::from),
    })
}

pub async fn consumo_claude() -> ConsumoConta {
    let mut c = ConsumoConta { provedor: "claude-cli".into(), ..Default::default() };
    match sessao_claude(true).await {
        Ok((init, uso)) => {
            c.conta = init["account"]["email"].as_str().map(String::from);
            c.plano = uso["subscription_type"].as_str().or(init["account"]["subscriptionType"].as_str()).map(String::from);
            let rl = &uso["rate_limits"];
            for (chave, nome) in [("five_hour", "Sessão (5 h)"), ("seven_day", "Semana"), ("seven_day_opus", "Semana · Opus"), ("seven_day_sonnet", "Semana · Sonnet")] {
                if let Some(j) = janela_claude(&rl[chave], nome) {
                    c.janelas.push(j);
                }
            }
            if c.janelas.is_empty() {
                c.nota = Some("A conta não informou limites.".into());
            }
        }
        Err(e) => c.erro = Some(e),
    }
    c
}

pub async fn modelos_claude() -> Result<Vec<ModeloConta>, String> {
    Ok(modelos_do_init(&sessao_claude(false).await?.0))
}

// ---------- Antigravity (Gemini, conta Google) ----------

fn conta_google() -> Option<String> {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(store::home_dir().join(".gemini").join("google_accounts.json")).ok()?).ok()?;
    v["active"].as_str().filter(|s| !s.is_empty()).map(String::from)
}

pub async fn consumo_agy() -> ConsumoConta {
    let mut c = ConsumoConta { provedor: "agy".into(), conta: conta_google(), ..Default::default() };
    match rodar("agy", &["usage", "--json"]).await {
        Ok(saida) => {
            let v: Value = serde_json::from_str(saida.trim()).unwrap_or(Value::Null);
            for g in v["command"]["data"]["groups"].as_array().into_iter().flatten() {
                let grupo = g["name"].as_str().unwrap_or("Modelos").replace(" Models", "").replace(" models", "").replace(" and ", " e ");
                for b in g["buckets"].as_array().into_iter().flatten() {
                    let janela = match b["window"].as_str() {
                        Some("5h") => "5 h",
                        Some("weekly") => "semana",
                        Some(o) => o,
                        None => "",
                    };
                    c.janelas.push(Janela {
                        nome: format!("{grupo} · {janela}"),
                        restante: (b["remaining_fraction"].as_f64().unwrap_or(0.0) * 100.0).clamp(0.0, 100.0),
                        reinicia_em: b["reset_time"].as_str().filter(|s| !s.is_empty()).map(String::from),
                    });
                }
            }
            if c.janelas.is_empty() {
                c.erro = Some(v["error"].as_str().unwrap_or("Sem login: entre na conta Google pelo Antigravity.").to_string());
            }
        }
        Err(e) => c.erro = Some(e),
    }
    c
}

pub async fn modelos_agy() -> Result<Vec<ModeloConta>, String> {
    let saida = rodar("agy", &["models"]).await?;
    Ok(saida
        .lines()
        .filter_map(|l| {
            let (id, nome) = l.split_once('\t')?;
            Some(ModeloConta { id: id.trim().to_string(), nome: traduzir_esforco(nome.trim()) })
        })
        .collect())
}

fn traduzir_esforco(nome: &str) -> String {
    nome.replace("(XHigh)", "(muito alto)").replace("(High)", "(alto)").replace("(Medium)", "(médio)").replace("(Low)", "(baixo)")
}

// ---------- OpenCode (modelos gratuitos) ----------

pub async fn modelos_opencode() -> Result<Vec<ModeloConta>, String> {
    let saida = rodar("opencode", &["models"]).await?;
    Ok(saida
        .lines()
        .filter_map(|l| l.trim().strip_prefix("opencode/"))
        .map(|id| ModeloConta { id: id.to_string(), nome: nome_legivel(id) })
        .collect())
}

fn nome_legivel(id: &str) -> String {
    id.trim_end_matches("-free")
        .split('-')
        .map(|p| {
            let mut c = p.chars();
            match c.next() {
                Some(f) if p.starts_with('v') && p[1..].chars().next().is_some_and(|x| x.is_ascii_digit()) => format!("{f}{}", c.as_str()).to_uppercase(),
                Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn consumo_opencode() -> ConsumoConta {
    ConsumoConta {
        provedor: "opencode".into(),
        nota: Some("Modelos gratuitos: sem limite informado.".into()),
        ..Default::default()
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Contas reais desta máquina. Rode com: cargo test -- --ignored e2e_contas --nocapture
    #[tokio::test]
    #[ignore]
    async fn e2e_contas() {
        let c = consumo_claude().await;
        println!("claude plano={:?} erro={:?}", c.plano, c.erro);
        for j in &c.janelas { println!("  {} restante {:.0}% reinicia {:?}", j.nome, j.restante, j.reinicia_em); }
        let g = consumo_agy().await;
        println!("agy erro={:?}", g.erro);
        for j in &g.janelas { println!("  {} restante {:.0}%", j.nome, j.restante); }
        for (n, l) in [("claude", modelos_claude().await), ("agy", modelos_agy().await), ("opencode", modelos_opencode().await)] {
            let l = l.unwrap_or_default();
            println!("{n}: {} modelos; ex.: {:?}", l.len(), l.iter().take(4).map(|m| &m.nome).collect::<Vec<_>>());
        }
    }

    #[test]
    fn nomes_legiveis() {
        assert_eq!(nome_legivel("big-pickle"), "Big Pickle");
        assert_eq!(nome_legivel("deepseek-v4.1-flash-free"), "Deepseek V4.1 Flash");
        assert_eq!(traduzir_esforco("Gemini 4 Neon (High)"), "Gemini 4 Neon (alto)");
    }
}

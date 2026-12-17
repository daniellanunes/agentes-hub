//! Chamadas às IAs: APIs (Anthropic, compatíveis com OpenAI, Gemini) e CLIs com login.

use crate::secrets;
use crate::store;
use crate::types::*;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;
use tokio::io::AsyncWriteExt;

pub struct Pedido<'a> {
    /// Parte estável (instruções do agente + contexto do projeto): vai para cache quando possível.
    pub sistema: &'a str,
    pub usuario: &'a str,
    pub max_saida: u32,
    pub pasta_trabalho: &'a str,
    /// Esforço de raciocínio (low…max). Só vai para IAs que aceitam.
    pub esforco: Option<&'a str>,
}

#[derive(Default, Debug, Clone)]
pub struct Resposta {
    pub texto: String,
    pub tokens_entrada: u64,
    pub tokens_saida: u64,
    pub tokens_cache: u64,
    /// Custo informado pelo próprio provedor/CLI, quando houver.
    pub custo_informado: Option<f64>,
}

const TEMPO_API: Duration = Duration::from_secs(300);
const TEMPO_CLI: Duration = Duration::from_secs(900);

fn cliente() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .timeout(TEMPO_API)
        .build()
        .map_err(|e| e.to_string())
}

pub async fn chamar(provedor: &Provedor, modelo: &str, pedido: &Pedido<'_>) -> Result<Resposta, String> {
    match provedor.tipo {
        TipoProvedor::Cli => chamar_cli(provedor, modelo, pedido).await,
        TipoProvedor::Acp => crate::acp::chamar(provedor, modelo, pedido).await,
        _ => {
            let chave = if provedor.precisa_chave {
                secrets::ler(&provedor.id, &provedor.env_chave)
                    .ok_or_else(|| format!("{} sem chave de API.", provedor.nome))?
            } else {
                String::new()
            };
            let r = match provedor.tipo {
                TipoProvedor::Anthropic => chamar_anthropic(provedor, &chave, modelo, pedido).await,
                TipoProvedor::Gemini => chamar_gemini(provedor, &chave, modelo, pedido).await,
                _ => chamar_openai(provedor, &chave, modelo, pedido).await,
            };
            r.map_err(|e| secrets::mascarar(&e, &chave))
        }
    }
}

async fn ler_json(resp: reqwest::Response, nome: &str) -> Result<Value, String> {
    let status = resp.status();
    let corpo = resp.text().await.map_err(|e| format!("{nome}: {e}"))?;
    if !status.is_success() {
        let msg = serde_json::from_str::<Value>(&corpo)
            .ok()
            .and_then(|v| {
                v.pointer("/error/message")
                    .or_else(|| v.pointer("/error"))
                    .map(|m| m.as_str().map(String::from).unwrap_or_else(|| m.to_string()))
            })
            .unwrap_or_else(|| corpo.chars().take(300).collect());
        return Err(format!("{nome} respondeu {}: {msg}", status.as_u16()));
    }
    serde_json::from_str(&corpo).map_err(|e| format!("{nome}: resposta inválida ({e})"))
}

fn n(v: &Value, ptr: &str) -> u64 {
    v.pointer(ptr).and_then(Value::as_u64).unwrap_or(0)
}

async fn chamar_anthropic(p: &Provedor, chave: &str, modelo: &str, pedido: &Pedido<'_>) -> Result<Resposta, String> {
    // cache_control no bloco de sistema: tarefas seguidas no mesmo projeto pagam ~10% pela parte repetida.
    let corpo = json!({
        "model": modelo,
        // A API da Anthropic exige um teto: sem limite usa um valor alto que os modelos atuais aceitam.
        "max_tokens": if pedido.max_saida == 0 { 32_000 } else { pedido.max_saida },
        "system": [{ "type": "text", "text": pedido.sistema, "cache_control": { "type": "ephemeral" } }],
        "messages": [{ "role": "user", "content": pedido.usuario }]
    });
    let resp = cliente()?
        .post(format!("{}/v1/messages", p.url_base.trim_end_matches('/')))
        .header("x-api-key", chave)
        .header("anthropic-version", "2023-06-01")
        .json(&corpo)
        .send()
        .await
        .map_err(|e| format!("{}: {e}", p.nome))?;
    let v = ler_json(resp, &p.nome).await?;
    let texto = v["content"]
        .as_array()
        .map(|blocos| {
            blocos
                .iter()
                .filter_map(|b| b["text"].as_str())
                .collect::<Vec<_>>()
                .join("")
        })
        .unwrap_or_default();
    Ok(Resposta {
        texto,
        tokens_entrada: n(&v, "/usage/input_tokens") + n(&v, "/usage/cache_creation_input_tokens"),
        tokens_saida: n(&v, "/usage/output_tokens"),
        tokens_cache: n(&v, "/usage/cache_read_input_tokens"),
        custo_informado: None,
    })
}

async fn chamar_openai(p: &Provedor, chave: &str, modelo: &str, pedido: &Pedido<'_>) -> Result<Resposta, String> {
    let mut corpo = json!({
        "model": modelo,
        "messages": [
            { "role": "system", "content": pedido.sistema },
            { "role": "user", "content": pedido.usuario }
        ]
    });
    // A OpenAI usa max_completion_tokens nos modelos novos; os compatíveis aceitam max_tokens.
    // 0 = sem limite: não manda o campo e o modelo usa o máximo dele.
    if pedido.max_saida > 0 {
        let campo = if p.id == "openai" { "max_completion_tokens" } else { "max_tokens" };
        corpo[campo] = json!(pedido.max_saida);
    }
    if p.id == "openrouter" {
        corpo["usage"] = json!({ "include": true });
    }
    let mut req = cliente()?
        .post(format!("{}/chat/completions", p.url_base.trim_end_matches('/')))
        .json(&corpo);
    if !chave.is_empty() {
        req = req.bearer_auth(chave);
    }
    let resp = req.send().await.map_err(|e| {
        if p.local {
            format!("{}: não respondeu ({e}). O Ollama está aberto?", p.nome)
        } else {
            format!("{}: {e}", p.nome)
        }
    })?;
    let v = ler_json(resp, &p.nome).await?;
    let texto = v.pointer("/choices/0/message/content").and_then(Value::as_str).unwrap_or_default().to_string();
    let cache = n(&v, "/usage/prompt_tokens_details/cached_tokens") + n(&v, "/usage/prompt_cache_hit_tokens");
    Ok(Resposta {
        texto,
        tokens_entrada: n(&v, "/usage/prompt_tokens").saturating_sub(cache),
        tokens_saida: n(&v, "/usage/completion_tokens"),
        tokens_cache: cache,
        custo_informado: v.pointer("/usage/cost").and_then(Value::as_f64),
    })
}

async fn chamar_gemini(p: &Provedor, chave: &str, modelo: &str, pedido: &Pedido<'_>) -> Result<Resposta, String> {
    let mut corpo = json!({
        "systemInstruction": { "parts": [{ "text": pedido.sistema }] },
        "contents": [{ "role": "user", "parts": [{ "text": pedido.usuario }] }]
    });
    if pedido.max_saida > 0 {
        corpo["generationConfig"] = json!({ "maxOutputTokens": pedido.max_saida });
    }
    let resp = cliente()?
        .post(format!("{}/models/{}:generateContent", p.url_base.trim_end_matches('/'), modelo))
        .header("x-goog-api-key", chave)
        .json(&corpo)
        .send()
        .await
        .map_err(|e| format!("{}: {e}", p.nome))?;
    let v = ler_json(resp, &p.nome).await?;
    let texto = v
        .pointer("/candidates/0/content/parts")
        .and_then(Value::as_array)
        .map(|ps| ps.iter().filter_map(|x| x["text"].as_str()).collect::<Vec<_>>().join(""))
        .unwrap_or_default();
    if texto.is_empty() {
        let motivo = v.pointer("/candidates/0/finishReason").and_then(Value::as_str).unwrap_or("sem texto");
        return Err(format!("{}: resposta vazia ({motivo}).", p.nome));
    }
    let cache = n(&v, "/usageMetadata/cachedContentTokenCount");
    Ok(Resposta {
        texto,
        tokens_entrada: n(&v, "/usageMetadata/promptTokenCount").saturating_sub(cache),
        tokens_saida: n(&v, "/usageMetadata/candidatesTokenCount") + n(&v, "/usageMetadata/thoughtsTokenCount"),
        tokens_cache: cache,
        custo_informado: None,
    })
}

/// Lista os modelos que a conta tem disponíveis (para preencher o catálogo).
pub async fn listar_modelos(p: &Provedor) -> Result<Vec<String>, String> {
    let chave = if p.precisa_chave {
        secrets::ler(&p.id, &p.env_chave).ok_or_else(|| format!("{} sem chave de API.", p.nome))?
    } else {
        String::new()
    };
    let c = cliente()?;
    let base = p.url_base.trim_end_matches('/');
    let v = match p.tipo {
        TipoProvedor::Anthropic => {
            let r = c.get(format!("{base}/v1/models?limit=100")).header("x-api-key", &chave).header("anthropic-version", "2023-06-01").send().await;
            ler_json(r.map_err(|e| e.to_string())?, &p.nome).await?
        }
        TipoProvedor::Gemini => {
            let r = c.get(format!("{base}/models?pageSize=200")).header("x-goog-api-key", &chave).send().await;
            ler_json(r.map_err(|e| e.to_string())?, &p.nome).await?
        }
        TipoProvedor::Openai => {
            let mut r = c.get(format!("{base}/models"));
            if !chave.is_empty() {
                r = r.bearer_auth(&chave);
            }
            ler_json(r.send().await.map_err(|e| e.to_string())?, &p.nome).await?
        }
        TipoProvedor::Cli | TipoProvedor::Acp => return Err("Os modelos desta IA vêm da própria conta: use Atualizar modelos.".into()),
    };
    let lista = v["data"].as_array().or_else(|| v["models"].as_array()).cloned().unwrap_or_default();
    let mut ids: Vec<String> = lista
        .iter()
        .filter_map(|m| m["id"].as_str().or_else(|| m["name"].as_str()))
        .map(|s| s.trim_start_matches("models/").to_string())
        .collect();
    ids.sort();
    Ok(ids)
}

// ---------- CLIs com login ----------

/// Encontra o executável de um CLI: PATH (com .cmd/.exe no Windows) e a pasta global do npm.
/// Tira as variáveis de uma sessão do Claude Code que tenha aberto o Hub:
/// com elas o programa filho ignora o login da pessoa e não acha a conta.
pub fn limpar_ambiente(cmd: &mut std::process::Command) {
    let hospedado = std::env::var_os("CLAUDECODE").is_some();
    for (k, _) in std::env::vars_os() {
        let k = k.to_string_lossy().to_string();
        if k == "CLAUDECODE" || k.starts_with("CLAUDE_CODE_") || k.starts_with("CLAUDE_AGENT_SDK") || (hospedado && k == "ANTHROPIC_BASE_URL") {
            cmd.env_remove(&k);
        }
    }
}

pub fn localizar_cli(comando: &str) -> Option<PathBuf> {
    let exts: &[&str] = if cfg!(windows) { &[".exe", ".cmd", ".bat", ""] } else { &[""] };
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect())
        .unwrap_or_default();
    if let Some(appdata) = std::env::var_os("APPDATA") {
        dirs.push(PathBuf::from(appdata).join("npm"));
    }
    let home = store::home_dir();
    dirs.push(home.join(".local").join("bin"));
    dirs.push(home.join(".claude").join("local"));
    // Instaladores oficiais: agy em %LOCALAPPDATA%\agy\bin, OpenCode em ~/.opencode/bin.
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        dirs.push(PathBuf::from(local).join(comando).join("bin"));
    }
    dirs.push(home.join(format!(".{comando}")).join("bin"));
    // Nunca usa as cópias que outros apps baixaram para si (ex.: OpenBot): só o que o usuário instalou.
    for d in dirs.into_iter().filter(|d| !d.to_string_lossy().to_lowercase().contains("openbot")) {
        for e in exts {
            let c = d.join(format!("{comando}{e}"));
            if c.is_file() {
                return Some(c);
            }
        }
    }
    None
}

pub fn expandir_home(caminho: &str) -> PathBuf {
    match caminho.strip_prefix("~/") {
        Some(resto) => store::home_dir().join(resto),
        None => PathBuf::from(caminho),
    }
}

pub fn cli_logado(spec: &CliSpec) -> bool {
    spec.arquivos_credencial.is_empty() || spec.arquivos_credencial.iter().any(|f| credencial_valida(&expandir_home(f)))
}

/// O arquivo existe e, se for o login do Claude, ainda tem o token (sair da conta deixa o arquivo vazio).
fn credencial_valida(arq: &std::path::Path) -> bool {
    if arq.file_name().is_some_and(|n| n == ".credentials.json") {
        let Ok(v) = std::fs::read_to_string(arq).map(|t| serde_json::from_str::<serde_json::Value>(&t).unwrap_or_default()) else {
            return false;
        };
        let o = &v["claudeAiOauth"];
        return ["refreshToken", "accessToken"].iter().any(|k| o[k].as_str().is_some_and(|s| !s.is_empty()));
    }
    // Conta Google do Antigravity: precisa ter uma conta ativa.
    if arq.file_name().is_some_and(|n| n == "google_accounts.json") {
        return std::fs::read_to_string(arq)
            .ok()
            .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
            .is_some_and(|v| v["active"].as_str().is_some_and(|s| !s.is_empty()));
    }
    arq.exists()
}

/// Tira o motivo de uma saída de erro: o texto de "result"/"error" quando é JSON,
/// senão a primeira linha útil, sem despejar o JSON inteiro na tela.
pub fn motivo_legivel(saida: &str) -> String {
    for l in saida.lines().rev() {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(l.trim()) else { continue };
        for chave in ["/result", "/error/message", "/error", "/message"] {
            if let Some(t) = v.pointer(chave).and_then(|x| x.as_str()).filter(|t| !t.trim().is_empty()) {
                return t.trim().chars().take(300).collect();
            }
        }
        if v.get("duration_api_ms").is_some() {
            return "o programa terminou sem resposta (o modelo pode não estar disponível no seu plano)".into();
        }
    }
    let linha = saida.lines().map(str::trim).find(|l| !l.is_empty() && !l.starts_with('{')).unwrap_or("erro desconhecido");
    linha.chars().take(300).collect()
}

/// Sai da conta do programa (sem abrir janela).
pub async fn sair_cli(p: &Provedor) -> Result<(), String> {
    let spec = p.cli.as_ref().ok_or("Este provedor usa chave de API, não conta.")?;
    if spec.args_logout.is_empty() {
        return Err(format!("{} não tem como sair da conta pelo Hub.", p.nome));
    }
    let exe = localizar_cli(&spec.comando).ok_or_else(|| format!("'{}' não está instalado.", spec.comando))?;
    let mut cmd = tokio::process::Command::new(&exe);
    limpar_ambiente(cmd.as_std_mut());
    cmd.args(&spec.args_logout).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped()).kill_on_drop(true);
    #[cfg(windows)]
    {
        cmd.creation_flags(0x0800_0000);
    }
    let saida = tokio::time::timeout(std::time::Duration::from_secs(60), cmd.output())
        .await
        .map_err(|_| "O programa demorou demais para sair da conta.".to_string())?
        .map_err(|e| e.to_string())?;
    if !saida.status.success() {
        let erro = String::from_utf8_lossy(&saida.stderr);
        return Err(format!("Não consegui sair da conta: {}", erro.trim().chars().take(300).collect::<String>()));
    }
    Ok(())
}

async fn chamar_cli(p: &Provedor, modelo: &str, pedido: &Pedido<'_>) -> Result<Resposta, String> {
    let spec = p.cli.as_ref().ok_or("CLI sem configuração.")?;
    let exe = localizar_cli(&spec.comando).ok_or_else(|| format!("{}: comando '{}' não encontrado.", p.nome, spec.comando))?;
    let saida_arquivo = std::env::temp_dir().join(format!("agentes-hub-{}.txt", store::random_id()));
    let sistema_arquivo = std::env::temp_dir().join(format!("agentes-hub-sis-{}.md", store::random_id()));
    let usa_arquivo_sistema = spec.args.iter().any(|a| a.contains("{sistema_arquivo}"));
    if usa_arquivo_sistema {
        std::fs::write(&sistema_arquivo, pedido.sistema).map_err(|e| e.to_string())?;
    }
    let esforco = pedido.esforco.filter(|e| !e.is_empty());
    let extras: Vec<String> = if esforco.is_some() { spec.args_esforco.clone() } else { Vec::new() };
    let args: Vec<String> = spec
        .args
        .iter()
        .chain(extras.iter())
        .map(|a| {
            a.replace("{modelo}", modelo)
                .replace("{saida_arquivo}", &saida_arquivo.to_string_lossy())
                .replace("{sistema_arquivo}", &sistema_arquivo.to_string_lossy())
                .replace("{esforco}", esforco.unwrap_or_default())
        })
        .collect();
    // Se o CLI aceita arquivo de sistema, o stdin leva só a tarefa; senão, leva tudo.
    let texto = if usa_arquivo_sistema {
        pedido.usuario.to_string()
    } else {
        format!("# Instruções\n{}\n\n# Tarefa\n{}", pedido.sistema, pedido.usuario)
    };
    let entrada = match spec.formato_entrada.as_str() {
        "antigravity-json" => format!("{}\n", json!({ "event": "user", "message": { "content": texto } })),
        _ => texto.clone(),
    };
    // CLIs com ferramentas próprias rodam numa pasta vazia: quem grava no projeto é o Agentes Hub.
    let pasta_isolada = std::env::temp_dir().join(format!("agentes-hub-cli-{}", store::random_id()));
    let pasta = if spec.pasta_isolada {
        std::fs::create_dir_all(&pasta_isolada).map_err(|e| e.to_string())?;
        pasta_isolada.clone()
    } else {
        PathBuf::from(pedido.pasta_trabalho)
    };

    let mut cmd = tokio::process::Command::new(&exe);
    limpar_ambiente(cmd.as_std_mut());
    cmd.args(&args)
        .current_dir(&pasta)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    #[cfg(windows)]
    {
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let mut filho = cmd.spawn().map_err(|e| format!("{}: não iniciou ({e}).", p.nome))?;
    if let Some(mut stdin) = filho.stdin.take() {
        stdin.write_all(entrada.as_bytes()).await.map_err(|e| e.to_string())?;
        drop(stdin);
    }
    let saida = tokio::time::timeout(TEMPO_CLI, filho.wait_with_output())
        .await
        .map_err(|_| format!("{}: passou de {} min sem terminar.", p.nome, TEMPO_CLI.as_secs() / 60))?
        .map_err(|e| e.to_string())?;
    let stdout = String::from_utf8_lossy(&saida.stdout).to_string();
    let stderr = String::from_utf8_lossy(&saida.stderr).to_string();
    let arquivo = std::fs::read_to_string(&saida_arquivo).ok();
    let _ = std::fs::remove_file(&saida_arquivo);
    let _ = std::fs::remove_file(&sistema_arquivo);
    if spec.pasta_isolada {
        let _ = std::fs::remove_dir_all(&pasta_isolada);
    }
    if !saida.status.success() && arquivo.is_none() && !stdout.contains("\"event\":\"result\"") {
        let msg = if stderr.trim().is_empty() { stdout.clone() } else { stderr.clone() };
        return Err(format!("{} falhou: {}", p.nome, motivo_legivel(&msg)));
    }
    let estimativa = |t: &str| (t.len() / 4) as u64;
    let mut r = Resposta::default();
    match spec.formato_saida.as_str() {
        "claude-json" => {
            let v: Value = serde_json::from_str(stdout.trim()).map_err(|_| format!("{}: saída inesperada: {}", p.nome, stdout.chars().take(300).collect::<String>()))?;
            if v["is_error"].as_bool() == Some(true) {
                return Err(format!("{}: {}", p.nome, v["result"].as_str().unwrap_or("erro")));
            }
            r.texto = v["result"].as_str().unwrap_or_default().to_string();
            r.tokens_entrada = n(&v, "/usage/input_tokens") + n(&v, "/usage/cache_creation_input_tokens");
            r.tokens_saida = n(&v, "/usage/output_tokens");
            r.tokens_cache = n(&v, "/usage/cache_read_input_tokens");
        }
        "gemini-json" => {
            let v: Value = serde_json::from_str(stdout.trim()).unwrap_or(Value::Null);
            r.texto = v["response"].as_str().map(String::from).unwrap_or_else(|| stdout.clone());
            r.tokens_entrada = estimativa(&entrada);
            r.tokens_saida = estimativa(&r.texto);
        }
        "antigravity-stream" => {
            // Última linha {"event":"result",...} traz a resposta e os tokens.
            let fim = stdout
                .lines()
                .rev()
                .filter_map(|l| serde_json::from_str::<Value>(l).ok())
                .find(|v| v["event"] == "result")
                .ok_or_else(|| format!("{}: sem resultado. {}", p.nome, stderr.chars().take(300).collect::<String>()))?;
            let res = &fim["result"];
            if res["status"] != "SUCCESS" {
                return Err(format!("{}: {}", p.nome, res["error"].as_str().unwrap_or("falhou")));
            }
            r.texto = res["response"].as_str().unwrap_or_default().to_string();
            r.tokens_entrada = n(res, "/usage/input_tokens");
            r.tokens_saida = n(res, "/usage/output_tokens") + n(res, "/usage/thinking_tokens");
            r.tokens_cache = n(res, "/usage/cache_read_tokens");
        }
        "opencode-json" => {
            for v in stdout.lines().filter_map(|l| serde_json::from_str::<Value>(l).ok()) {
                match v["type"].as_str() {
                    Some("text") => r.texto.push_str(v["part"]["text"].as_str().unwrap_or_default()),
                    Some("step_finish") => {
                        r.tokens_entrada += n(&v, "/part/tokens/input");
                        r.tokens_saida += n(&v, "/part/tokens/output") + n(&v, "/part/tokens/reasoning");
                        r.tokens_cache += n(&v, "/part/tokens/cache/read");
                    }
                    Some("error") => {
                        return Err(format!("{}: {}", p.nome, v["error"]["data"]["message"].as_str().or(v["error"]["name"].as_str()).unwrap_or("falhou")));
                    }
                    _ => {}
                }
            }
        }
        "arquivo" => {
            r.texto = arquivo.unwrap_or(stdout);
            r.tokens_entrada = estimativa(&entrada);
            r.tokens_saida = estimativa(&r.texto);
        }
        _ => {
            r.texto = stdout;
            r.tokens_entrada = estimativa(&entrada);
            r.tokens_saida = estimativa(&r.texto);
        }
    }
    if r.texto.trim().is_empty() {
        return Err(format!("{}: resposta vazia.", p.nome));
    }
    // Assinatura: o custo por token já está pago.
    r.custo_informado = Some(0.0);
    Ok(r)
}

/// Abre um terminal visível para o usuário fazer login no CLI.
pub fn abrir_login(p: &Provedor) -> Result<(), String> {
    let spec = p.cli.as_ref().ok_or("Este provedor usa chave de API, não login.")?;
    let exe = localizar_cli(&spec.comando).ok_or_else(|| {
        format!("'{}' não está instalado. Instale e tente de novo.", spec.comando)
    })?;
    #[cfg(windows)]
    {
        let mut linha = format!("\"{}\"", exe.display());
        for a in &spec.args_login {
            linha.push(' ');
            linha.push_str(a);
        }
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let titulo = format!("Entrar na conta - {}", p.nome.replace(['&', '|', '<', '>', '^', '"'], ""));
        let mut c = std::process::Command::new("cmd");
        limpar_ambiente(&mut c);
        // "start" cria um terminal próprio e interativo (sem herdar a saída do Hub).
        // raw_arg mantém as aspas: o título precisa delas, senão o start o trata como programa.
        c.raw_arg(format!("/C start \"{titulo}\" cmd /K \"{linha}\""))
            .creation_flags(CREATE_NO_WINDOW)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(not(windows))]
    {
        let mut c = std::process::Command::new(exe);
        limpar_ambiente(&mut c);
        c.args(&spec.args_login).spawn().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn motivo_sem_json_cru() {
        assert_eq!(motivo_legivel(r#"{"type":"result","is_error":true,"result":"Model not available"}"#), "Model not available");
        assert!(motivo_legivel(r#"{"duration_api_ms":0,"stop_reason":"stop_sequence","usage":{"input_tokens":0}}"#).contains("não estar disponível"));
        assert_eq!(motivo_legivel("Error: sem rede\n  at x"), "Error: sem rede");
    }
    use crate::{entregas, presets};

    /// Teste real contra o Ollama local (grátis). Rode com: cargo test -- --ignored e2e_ollama
    #[tokio::test]
    #[ignore]
    async fn e2e_ollama() {
        let cat = presets::catalogo_padrao();
        let p = cat.provedores.iter().find(|p| p.id == "ollama").unwrap();
        let sistema = format!("Você é um desenvolvedor.{}", presets::instrucoes_entrega());
        let pedido = Pedido {
            sistema: &sistema,
            usuario: "Crie o arquivo ola.txt contendo exatamente a linha: ola mundo",
            max_saida: 300,
            pasta_trabalho: ".",
            esforco: None,
        };
        let r = chamar(p, "qwen2.5:1.5b", &pedido).await.expect("Ollama respondeu");
        println!("RESPOSTA:\n{}\nTOKENS {} -> {}", r.texto, r.tokens_entrada, r.tokens_saida);
        assert!(r.tokens_saida > 0);
        let (arqs, _) = entregas::extrair_arquivos(&r.texto);
        println!("ARQUIVOS: {:?}", arqs.iter().map(|a| (&a.caminho, &a.conteudo)).collect::<Vec<_>>());
    }

    /// Antigravity e OpenCode reais. Rode com: cargo test -- --ignored e2e_contas_cli --nocapture
    #[tokio::test]
    #[ignore]
    async fn e2e_contas_cli() {
        let cat = presets::catalogo_padrao();
        for (prov, modelo) in [("agy", "gemini-4-neon-low"), ("opencode", "big-pickle")] {
            let p = cat.provedores.iter().find(|p| p.id == prov).unwrap();
            if let Some(c) = p.cli.as_ref() {
                println!("{prov} usa {:?}", localizar_cli(&c.comando));
            }
            let pedido = Pedido { sistema: "Responda em uma palavra.", usuario: "Qual a cor do céu limpo?", max_saida: 50, pasta_trabalho: ".", esforco: Some("low") };
            match chamar(p, modelo, &pedido).await {
                Ok(r) => println!("{prov}: {:?} entrada={} saida={}", r.texto.trim(), r.tokens_entrada, r.tokens_saida),
                Err(e) => panic!("{prov}: {e}"),
            }
        }
    }
}
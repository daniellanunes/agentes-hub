//! Agentes ACP (Agent Client Protocol): ChatGPT/Codex, Grok, Cursor, Cline, Copilot, Kimi, Devin…
//!
//! O Hub instala cada agente a partir do registro oficial (cdn.agentclientprotocol.com) numa pasta
//! própria (%APPDATA%\agentes-hub\acp\<id>), sem depender de outro app, e conversa com ele por
//! JSON-RPC no stdin/stdout. Modelos e níveis de esforço vêm do próprio agente ao abrir a sessão.

use crate::llm::{self, Pedido, Resposta};
use crate::store;
use crate::types::Provedor;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::process::{Child, ChildStdin, ChildStdout};

pub const URL_REGISTRO: &str = "https://cdn.agentclientprotocol.com/registry/v1/latest/registry.json";
const TEMPO_TAREFA: Duration = Duration::from_secs(900);
const TEMPO_SONDA: Duration = Duration::from_secs(120);
const TEMPO_LOGIN: Duration = Duration::from_secs(600);

/// Como rodar um agente já instalado (gravado pelo instalador em `instalado.json`).
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Instalado {
    pub versao: String,
    /// "npx" (pacote do npm instalado na pasta do agente) ou "binario".
    pub tipo: String,
    #[serde(default)]
    pub pacote: String,
    #[serde(default)]
    pub cmd: String,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub env: std::collections::BTreeMap<String, String>,
}

/// O que o agente oferece: modelos, níveis de esforço e formas de login.
#[derive(Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Sondagem {
    pub modelos: Vec<(String, String)>,
    pub esforcos: Vec<String>,
}

fn prefixo(p: &Provedor) -> &str {
    p.acp.as_ref().map_or("", |a| a.prefixo_modelo.as_str())
}

pub fn pasta(id: &str) -> PathBuf {
    store::data_dir().join("acp").join(id)
}

fn id_registro(p: &Provedor) -> Result<&str, String> {
    p.acp.as_ref().map(|a| a.registro.as_str()).filter(|s| !s.is_empty()).ok_or_else(|| format!("{}: não é um agente ACP.", p.nome))
}

pub fn instalado(p: &Provedor) -> Option<Instalado> {
    let id = id_registro(p).ok()?;
    let inst: Instalado = store::load_json(&pasta(id).join("instalado.json")).ok().flatten()?;
    comando(id, &inst).map(|_| inst)
}

/// Login já conferido (uma sessão abriu sem pedir conta).
pub fn verificado(p: &Provedor) -> bool {
    id_registro(p).map_or(false, |id| pasta(id).join("conta-ok").is_file())
}

/// O Hub para de usar o agente até a pessoa entrar de novo.
pub fn sair(p: &Provedor) -> Result<(), String> {
    let id = id_registro(p)?;
    marcar_verificado(id, false);
    Ok(())
}

fn marcar_verificado(id: &str, ok: bool) {
    let f = pasta(id).join("conta-ok");
    if ok {
        let _ = std::fs::write(f, chrono::Local::now().to_rfc3339());
    } else {
        let _ = std::fs::remove_file(f);
    }
}

/// Programa e argumentos para iniciar o agente.
fn comando(id: &str, inst: &Instalado) -> Option<(PathBuf, Vec<String>)> {
    let base = pasta(id);
    if inst.tipo == "npx" {
        let nome = nome_pacote(&inst.pacote);
        let dir = base.join("node_modules").join(nome.replace('/', std::path::MAIN_SEPARATOR_STR));
        let pj: Value = serde_json::from_str(&std::fs::read_to_string(dir.join("package.json")).ok()?).ok()?;
        let bin = match pj.get("bin")? {
            Value::String(s) => s.clone(),
            Value::Object(m) => {
                let curto = nome.rsplit('/').next().unwrap_or(nome);
                m.get(curto).or_else(|| m.values().next())?.as_str()?.to_string()
            }
            _ => return None,
        };
        let script = dir.join(bin);
        let node = llm::localizar_cli("node")?;
        if !script.is_file() {
            return None;
        }
        let mut args = vec![script.to_string_lossy().to_string()];
        args.extend(inst.args.iter().cloned());
        Some((node, args))
    } else {
        let rel = inst.cmd.trim_start_matches("./").trim_start_matches(".\\");
        let exe = base.join("bin").join(rel.replace('/', std::path::MAIN_SEPARATOR_STR));
        if !exe.is_file() {
            return None;
        }
        let ext = exe.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        if ext == "cmd" || ext == "bat" {
            let mut args = vec!["/C".to_string(), exe.to_string_lossy().to_string()];
            args.extend(inst.args.iter().cloned());
            Some((PathBuf::from("cmd"), args))
        } else {
            Some((exe, inst.args.clone()))
        }
    }
}

/// "@scope/pacote@1.2.3" -> "@scope/pacote".
fn nome_pacote(p: &str) -> &str {
    match p.rfind('@') {
        Some(i) if i > 0 => &p[..i],
        _ => p,
    }
}

pub async fn registro() -> Result<Value, String> {
    let r = reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| e.to_string())?
        .get(URL_REGISTRO)
        .send()
        .await
        .map_err(|e| format!("Não consegui baixar o registro ACP: {e}"))?;
    r.json::<Value>().await.map_err(|e| format!("Registro ACP inválido: {e}"))
}

fn ps(s: &str) -> String {
    s.replace('\'', "''")
}

/// Monta o script do PowerShell que instala a versão atual do agente (do registro).
/// Só grava `instalado.json` se tudo der certo.
pub async fn script_instalacao(p: &Provedor) -> Result<String, String> {
    let id = id_registro(p)?;
    let reg = registro().await?;
    let ag = reg["agents"]
        .as_array()
        .and_then(|l| l.iter().find(|a| a["id"] == id))
        .ok_or_else(|| format!("O agente '{id}' não está mais no registro ACP."))?;
    let versao = ag["version"].as_str().unwrap_or("").to_string();
    let dist = &ag["distribution"];
    let dir = pasta(id);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let env_de = |v: &Value| -> std::collections::BTreeMap<String, String> {
        v.as_object()
            .map(|m| m.iter().filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string()))).collect())
            .unwrap_or_default()
    };
    let strs = |v: &Value| -> Vec<String> { v.as_array().map(|l| l.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default() };

    let (inst, passos) = if let Some(w) = dist["binary"].get("windows-x86_64") {
        let url = w["archive"].as_str().ok_or("Registro sem endereço de download.")?;
        let cmd = w["cmd"].as_str().unwrap_or("").to_string();
        let sha = w["sha256"].as_str().unwrap_or("").to_uppercase();
        let bin = dir.join("bin");
        let arq_nome = if url.to_lowercase().contains(".zip") {
            "pacote.zip"
        } else if url.to_lowercase().contains(".tar.gz") || url.to_lowercase().contains(".tgz") {
            "pacote.tar.gz"
        } else {
            "pacote.exe"
        };
        let arq = dir.join(arq_nome);
        let mut s = format!(
            "if (Test-Path '{bin}') {{ Remove-Item -Recurse -Force '{bin}' }}; New-Item -ItemType Directory -Force '{bin}' | Out-Null; \
             Write-Host 'Baixando...'; $ProgressPreference='SilentlyContinue'; Invoke-WebRequest -UseBasicParsing '{url}' -OutFile '{arq}'; ",
            bin = ps(&bin.to_string_lossy()),
            url = ps(url),
            arq = ps(&arq.to_string_lossy())
        );
        if !sha.is_empty() {
            s += &format!(
                "if ((Get-FileHash '{arq}' -Algorithm SHA256).Hash -ne '{sha}') {{ throw 'O arquivo baixado não confere com o registro (sha256).' }}; Write-Host 'Arquivo conferido (sha256).'; ",
                arq = ps(&arq.to_string_lossy())
            );
        }
        if arq_nome == "pacote.exe" {
            let destino = bin.join(cmd.trim_start_matches("./").trim_start_matches(".\\"));
            s += &format!("Move-Item -Force '{}' '{}'; ", ps(&arq.to_string_lossy()), ps(&destino.to_string_lossy()));
        } else {
            // Zip: Expand-Archive. tar.gz: o tar.exe do próprio Windows (outro "tar" no PATH, como o do Git, não entende C:\).
            let arq_ps = ps(&arq.to_string_lossy());
            let bin_ps = ps(&bin.to_string_lossy());
            if arq_nome == "pacote.zip" {
                s += &format!("Expand-Archive -Force -LiteralPath '{arq_ps}' -DestinationPath '{bin_ps}'; ");
            } else {
                s += &format!(
                    "& (Join-Path $env:SystemRoot 'System32\\tar.exe') -xf '{arq_ps}' -C '{bin_ps}'; if ($LASTEXITCODE) {{ throw 'Falha ao extrair o pacote.' }}; "
                );
            }
            s += &format!("Remove-Item -Force '{arq_ps}'; ");
        }
        (Instalado { versao, tipo: "binario".into(), pacote: String::new(), cmd, args: strs(&w["args"]), env: env_de(&w["env"]) }, s)
    } else if let Some(n) = dist.get("npx") {
        if llm::localizar_cli("npm").is_none() || llm::localizar_cli("node").is_none() {
            return Err(format!("{} precisa do Node.js. Baixe em nodejs.org, instale e tente de novo.", p.nome));
        }
        let pacote = n["package"].as_str().ok_or("Registro sem pacote do npm.")?.to_string();
        let s = format!(
            "npm install --prefix '{dir}' '{pac}' --no-audit --no-fund --loglevel=error; if ($LASTEXITCODE) {{ throw 'O npm não conseguiu instalar.' }}; ",
            dir = ps(&dir.to_string_lossy()),
            pac = ps(&pacote)
        );
        (Instalado { versao, tipo: "npx".into(), pacote, cmd: String::new(), args: strs(&n["args"]), env: env_de(&n["env"]) }, s)
    } else {
        return Err(format!("{} não tem versão para Windows no registro ACP.", p.nome));
    };

    let pendente = dir.join("instalando.json");
    store::save_json(&pendente, &inst)?;
    let final_ = dir.join("instalado.json");
    marcar_verificado(id, false);
    Ok(format!(
        "$ErrorActionPreference='Stop'; try {{ {passos} Move-Item -Force '{pend}' '{fin}'; Write-Host ''; Write-Host '{nome} {versao} instalado.' -ForegroundColor Green }} catch {{ Write-Host ''; Write-Host ('Falhou: ' + $_) -ForegroundColor Red }}",
        pend = ps(&pendente.to_string_lossy()),
        fin = ps(&final_.to_string_lossy()),
        nome = ps(&p.nome),
        versao = ps(&inst.versao),
    ))
}

// ---------- Conversa JSON-RPC ----------

struct Conexao {
    filho: Child,
    entrada: ChildStdin,
    saida: Lines<BufReader<ChildStdout>>,
    proximo: u64,
    texto: String,
}

#[derive(Debug)]
enum Falha {
    Login(String),
    Outra(String),
}

impl From<String> for Falha {
    fn from(s: String) -> Self {
        Falha::Outra(s)
    }
}

impl Falha {
    fn texto(self, nome: &str) -> String {
        match self {
            Falha::Login(m) => format!("{nome}: falta entrar na conta ({m})."),
            Falha::Outra(m) => format!("{nome}: {m}"),
        }
    }
}

impl Conexao {
    async fn abrir(p: &Provedor, cwd: &Path) -> Result<Self, String> {
        let id = id_registro(p)?;
        let inst = instalado(p).ok_or_else(|| format!("{} não está instalado.", p.nome))?;
        let (exe, args) = comando(id, &inst).ok_or_else(|| format!("{}: instalação incompleta, instale de novo.", p.nome))?;
        let mut cmd = tokio::process::Command::new(&exe);
        crate::llm::limpar_ambiente(cmd.as_std_mut());
        cmd.args(&args)
            .envs(&inst.env)
            .current_dir(cwd)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true);
        #[cfg(windows)]
        {
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
        let mut filho = cmd.spawn().map_err(|e| format!("Não consegui iniciar {}: {e}", p.nome))?;
        let entrada = filho.stdin.take().ok_or("sem stdin")?;
        let saida = BufReader::new(filho.stdout.take().ok_or("sem stdout")?).lines();
        Ok(Self { filho, entrada, saida, proximo: 1, texto: String::new() })
    }

    async fn enviar(&mut self, v: &Value) -> Result<(), String> {
        let mut linha = serde_json::to_string(v).map_err(|e| e.to_string())?;
        linha.push('\n');
        self.entrada.write_all(linha.as_bytes()).await.map_err(|e| format!("o agente fechou: {e}"))?;
        self.entrada.flush().await.map_err(|e| e.to_string())
    }

    /// Envia um pedido e espera a resposta, atendendo no caminho os pedidos e avisos do agente.
    async fn pedir(&mut self, metodo: &str, params: Value) -> Result<Value, Falha> {
        let id = self.proximo;
        self.proximo += 1;
        self.enviar(&json!({ "jsonrpc": "2.0", "id": id, "method": metodo, "params": params })).await?;
        loop {
            let linha = self
                .saida
                .next_line()
                .await
                .map_err(|e| Falha::Outra(e.to_string()))?
                .ok_or_else(|| Falha::Outra("o agente encerrou sem responder".into()))?;
            let Ok(msg) = serde_json::from_str::<Value>(linha.trim()) else { continue };
            if let Some(m) = msg.get("method").and_then(|m| m.as_str()) {
                if let Some(rid) = msg.get("id").cloned() {
                    let resposta = atender(m, &msg["params"]);
                    let mut r = json!({ "jsonrpc": "2.0", "id": rid });
                    match resposta {
                        Ok(v) => r["result"] = v,
                        Err((code, texto)) => r["error"] = json!({ "code": code, "message": texto }),
                    }
                    self.enviar(&r).await?;
                } else if m == "session/update" {
                    let u = &msg["params"]["update"];
                    if u["sessionUpdate"] == "agent_message_chunk" && u["content"]["type"] == "text" {
                        self.texto.push_str(u["content"]["text"].as_str().unwrap_or(""));
                    }
                }
                continue;
            }
            if msg.get("id").and_then(|v| v.as_u64()) != Some(id) {
                continue;
            }
            if let Some(err) = msg.get("error") {
                let texto = err["message"].as_str().unwrap_or("erro").to_string();
                let code = err["code"].as_i64().unwrap_or(0);
                let baixo = texto.to_lowercase();
                if code == -32000 || baixo.contains("auth") || baixo.contains("login") || baixo.contains("sign in") {
                    return Err(Falha::Login(texto));
                }
                return Err(Falha::Outra(texto));
            }
            return Ok(msg.get("result").cloned().unwrap_or(Value::Null));
        }
    }

    async fn iniciar(&mut self) -> Result<Value, Falha> {
        self.pedir(
            "initialize",
            json!({
                "protocolVersion": 1,
                "clientCapabilities": { "fs": { "readTextFile": false, "writeTextFile": false }, "terminal": false },
                "clientInfo": { "name": "agentes-hub", "title": "Agentes Hub", "version": env!("CARGO_PKG_VERSION") }
            }),
        )
        .await
    }

    async fn nova_sessao(&mut self, cwd: &Path) -> Result<Value, Falha> {
        self.pedir("session/new", json!({ "cwd": cwd.to_string_lossy(), "mcpServers": [] })).await
    }
}

/// Pedidos do agente para o Hub. O Hub não deixa o agente mexer em arquivos nem rodar comandos:
/// a entrega volta como texto e o próprio Hub grava os arquivos.
fn atender(metodo: &str, params: &Value) -> Result<Value, (i64, String)> {
    match metodo {
        "session/request_permission" => {
            let opcoes = params["options"].as_array().cloned().unwrap_or_default();
            let recusa = opcoes.iter().find(|o| o["kind"].as_str().is_some_and(|k| k.starts_with("reject")));
            Ok(match recusa {
                Some(o) => json!({ "outcome": { "outcome": "selected", "optionId": o["optionId"] } }),
                None => json!({ "outcome": { "outcome": "cancelled" } }),
            })
        }
        _ => Err((-32601, format!("O Agentes Hub não oferece '{metodo}'."))),
    }
}

fn opcoes_config(sessao: &Value) -> Vec<Value> {
    sessao["configOptions"].as_array().cloned().unwrap_or_default()
}

/// Valores possíveis de uma opção de configuração (aceita lista simples ou em grupos).
fn valores(opcao: &Value) -> Vec<(String, String)> {
    let mut v = Vec::new();
    for o in opcao["options"].as_array().into_iter().flatten() {
        if let Some(grupo) = o["options"].as_array() {
            for g in grupo {
                if let Some(id) = g["value"].as_str() {
                    v.push((id.to_string(), g["name"].as_str().unwrap_or(id).to_string()));
                }
            }
        } else if let Some(id) = o["value"].as_str() {
            v.push((id.to_string(), o["name"].as_str().unwrap_or(id).to_string()));
        }
    }
    v
}

fn opcao_de<'a>(cfg: &'a [Value], categoria: &str, palavras: &[&str]) -> Option<&'a Value> {
    cfg.iter().find(|o| o["category"] == categoria).or_else(|| {
        cfg.iter().find(|o| {
            let id = format!("{} {}", o["id"].as_str().unwrap_or(""), o["name"].as_str().unwrap_or("")).to_lowercase();
            palavras.iter().any(|p| id.contains(p))
        })
    })
}

fn modelos_da_sessao(sessao: &Value) -> Vec<(String, String)> {
    let cfg = opcoes_config(sessao);
    if let Some(o) = opcao_de(&cfg, "model", &["model"]) {
        let v = valores(o);
        if !v.is_empty() {
            return v;
        }
    }
    sessao["models"]["availableModels"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|m| {
            let id = m["modelId"].as_str()?;
            Some((id.to_string(), m["name"].as_str().unwrap_or(id).to_string()))
        })
        .collect()
}

fn esforcos_da_sessao(sessao: &Value) -> Vec<String> {
    let cfg = opcoes_config(sessao);
    opcao_de(&cfg, "thought_level", &["effort", "reasoning", "thought", "thinking"])
        .map(|o| valores(o).into_iter().map(|(id, _)| id).collect())
        .unwrap_or_default()
}

/// Escolhe, entre os níveis do agente, o mais parecido com o esforço do Hub (low…max).
fn esforco_equivalente(pedido: &str, disponiveis: &[String]) -> Option<String> {
    let alvo = pedido.to_lowercase();
    if let Some(v) = disponiveis.iter().find(|v| v.to_lowercase() == alvo) {
        return Some(v.clone());
    }
    let ordem = ["minimal", "low", "medium", "high", "xhigh", "max"];
    let pos = ordem.iter().position(|o| *o == alvo)?;
    // procura o mais próximo, preferindo o de baixo para não gastar mais do que o pedido
    for d in 0..ordem.len() {
        for cand in [pos.checked_sub(d), Some(pos + d)].into_iter().flatten() {
            if let Some(nome) = ordem.get(cand) {
                if let Some(v) = disponiveis.iter().find(|v| v.to_lowercase().contains(nome)) {
                    return Some(v.clone());
                }
            }
        }
    }
    None
}

fn pasta_temp() -> Result<PathBuf, String> {
    let d = std::env::temp_dir().join(format!("agentes-hub-acp-{}", store::random_id()));
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    Ok(d)
}

/// Abre uma sessão para descobrir modelos e níveis; marca o login como conferido.
pub async fn sondar(p: &Provedor) -> Result<Sondagem, String> {
    let id = id_registro(p)?.to_string();
    let cwd = pasta_temp()?;
    let r = tokio::time::timeout(TEMPO_SONDA, async {
        let mut c = Conexao::abrir(p, &cwd).await?;
        c.iniciar().await.map_err(|e| e.texto(&p.nome))?;
        let s = c.nova_sessao(&cwd).await;
        let _ = c.filho.kill().await;
        match s {
            Ok(s) => {
                let pre = prefixo(p);
                let modelos = modelos_da_sessao(&s)
                    .into_iter()
                    .map(|(id, nome)| {
                        let id = id.strip_prefix(pre).filter(|_| !pre.is_empty()).map(String::from).unwrap_or(id);
                        // "OpenCode / Big Pickle" -> "Big Pickle"
                        let nome = nome.rsplit(" / ").next().unwrap_or(&nome).to_string();
                        (id, nome)
                    })
                    .collect();
                Ok(Sondagem { modelos, esforcos: esforcos_da_sessao(&s) })
            }
            Err(Falha::Login(m)) => {
                marcar_verificado(&id, false);
                Err(format!("LOGIN: {m}"))
            }
            Err(e) => Err(e.texto(&p.nome)),
        }
    })
    .await
    .unwrap_or_else(|_| Err(format!("{}: não respondeu a tempo.", p.nome)));
    let _ = std::fs::remove_dir_all(&cwd);
    if r.is_ok() {
        marcar_verificado(&id, true);
    }
    r
}

/// Login: se o agente pede o terminal, abre a janela com o comando dele; senão pede ao próprio
/// agente que faça o login (normalmente ele abre o navegador) e espera terminar.
pub async fn entrar(p: &Provedor) -> Result<String, String> {
    let id = id_registro(p)?.to_string();
    let cwd = pasta_temp()?;
    let mut c = Conexao::abrir(p, &cwd).await?;
    let init = c.iniciar().await.map_err(|e| e.texto(&p.nome))?;
    let metodos = init["authMethods"].as_array().cloned().unwrap_or_default();
    if metodos.is_empty() {
        let _ = c.filho.kill().await;
        return Ok("Esta IA não pede login.".into());
    }
    let inst = instalado(p).unwrap_or_default();
    if let Some(m) = metodos.iter().find(|m| m["type"] == "terminal") {
        let _ = c.filho.kill().await;
        let (exe, mut args) = comando(&id, &inst).ok_or("instalação incompleta")?;
        args.retain(|a| !inst.args.contains(a));
        args.extend(m["args"].as_array().into_iter().flatten().filter_map(|a| a.as_str().map(String::from)));
        abrir_terminal(&p.nome, &exe, &args, &inst.env)?;
        return Ok("Abri uma janela para você entrar na conta.".into());
    }
    let metodo = metodos.iter().find(|m| m.get("type").is_none() || m["type"] == "agent").unwrap_or(&metodos[0]).clone();
    if metodo["type"] == "env_var" {
        let _ = c.filho.kill().await;
        return Err(format!("{} pede uma chave em variável de ambiente ({}).", p.nome, metodo["name"].as_str().unwrap_or("")));
    }
    let nome = p.nome.clone();
    tokio::spawn(async move {
        let r = tokio::time::timeout(TEMPO_LOGIN, c.pedir("authenticate", json!({ "methodId": metodo["id"] }))).await;
        let _ = c.filho.kill().await;
        if matches!(r, Ok(Ok(_))) {
            marcar_verificado(&id, true);
        }
        let _ = std::fs::remove_dir_all(&cwd);
        let _ = nome;
    });
    Ok("O agente vai abrir o navegador para você entrar na conta.".into())
}

fn abrir_terminal(titulo: &str, exe: &Path, args: &[String], env: &std::collections::BTreeMap<String, String>) -> Result<(), String> {
    let mut linha = format!("& '{}'", ps(&exe.to_string_lossy()));
    for a in args {
        linha.push_str(&format!(" '{}'", ps(a)));
    }
    let mut defs = String::new();
    for (k, v) in env {
        defs.push_str(&format!("$env:{k}='{}'; ", ps(v)));
    }
    let script = format!("$Host.UI.RawUI.WindowTitle = 'Entrar: {}'; {defs}{linha}", ps(titulo));
    let mut cmd = std::process::Command::new("powershell");
    crate::llm::limpar_ambiente(&mut cmd);
    cmd.args(["-NoLogo", "-NoExit", "-ExecutionPolicy", "Bypass", "-Command", &script]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0000_0010);
    }
    cmd.spawn().map(|_| ()).map_err(|e| e.to_string())
}

/// Roda uma tarefa no agente.
pub async fn chamar(p: &Provedor, modelo: &str, pedido: &Pedido<'_>) -> Result<Resposta, String> {
    let cwd = pasta_temp()?;
    let r = tokio::time::timeout(TEMPO_TAREFA, async {
        let mut c = Conexao::abrir(p, &cwd).await?;
        c.iniciar().await.map_err(|e| e.texto(&p.nome))?;
        let sessao = c.nova_sessao(&cwd).await.map_err(|e| e.texto(&p.nome))?;
        let sid = sessao["sessionId"].clone();
        let cfg = opcoes_config(&sessao);
        let pre = prefixo(p);
        let modelo = if !pre.is_empty() && !modelo.is_empty() && !modelo.starts_with(pre) { format!("{pre}{modelo}") } else { modelo.to_string() };
        let modelo = modelo.as_str();
        if !modelo.is_empty() && modelo != "padrao" {
            if let Some(o) = opcao_de(&cfg, "model", &["model"]) {
                let _ = c.pedir("session/set_config_option", json!({ "sessionId": sid, "configId": o["id"], "value": modelo })).await;
            } else if sessao["models"].is_object() {
                let _ = c.pedir("session/set_model", json!({ "sessionId": sid, "modelId": modelo })).await;
            }
        }
        if let Some(e) = pedido.esforco.filter(|e| !e.is_empty()) {
            if let Some(o) = opcao_de(&cfg, "thought_level", &["effort", "reasoning", "thought", "thinking"]) {
                let disp: Vec<String> = valores(o).into_iter().map(|(id, _)| id).collect();
                if let Some(v) = esforco_equivalente(e, &disp) {
                    let _ = c.pedir("session/set_config_option", json!({ "sessionId": sid, "configId": o["id"], "value": v })).await;
                }
            }
        }
        let texto = format!("{}\n\n---\n\n{}", pedido.sistema, pedido.usuario);
        let fim = c
            .pedir("session/prompt", json!({ "sessionId": sid, "prompt": [{ "type": "text", "text": texto }] }))
            .await
            .map_err(|e| e.texto(&p.nome))?;
        let _ = c.filho.kill().await;
        let uso = &fim["usage"];
        let est = |s: &str| (s.chars().count() / 4) as u64;
        Ok(Resposta {
            tokens_entrada: uso["inputTokens"].as_u64().unwrap_or_else(|| est(&texto)),
            tokens_saida: uso["outputTokens"].as_u64().unwrap_or_else(|| est(&c.texto)),
            tokens_cache: uso["cachedReadTokens"].as_u64().unwrap_or(0),
            texto: std::mem::take(&mut c.texto),
            custo_informado: None,
        })
    })
    .await
    .unwrap_or_else(|_| Err(format!("{}: passou do tempo limite.", p.nome)));
    let _ = std::fs::remove_dir_all(&cwd);
    r
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn esforco_mais_proximo() {
        let d: Vec<String> = ["low", "medium", "high"].iter().map(|s| s.to_string()).collect();
        assert_eq!(esforco_equivalente("high", &d).as_deref(), Some("high"));
        assert_eq!(esforco_equivalente("max", &d).as_deref(), Some("high"));
        assert_eq!(esforco_equivalente("minimal", &d).as_deref(), Some("low"));
    }

    #[test]
    fn nome_do_pacote() {
        assert_eq!(nome_pacote("@github/copilot@1.0.128"), "@github/copilot");
        assert_eq!(nome_pacote("cline@3.0.77"), "cline");
        assert_eq!(nome_pacote("cline"), "cline");
    }

    #[test]
    fn le_modelos_e_niveis() {
        let s = json!({
            "configOptions": [
                { "id": "model", "category": "model", "options": [{ "value": "gpt-5", "name": "GPT-5" }] },
                { "id": "effort", "name": "Reasoning effort", "options": [{ "value": "low" }, { "value": "high" }] }
            ]
        });
        assert_eq!(modelos_da_sessao(&s), vec![("gpt-5".to_string(), "GPT-5".to_string())]);
        assert_eq!(esforcos_da_sessao(&s), vec!["low".to_string(), "high".to_string()]);
        let s2 = json!({ "models": { "availableModels": [{ "modelId": "a", "name": "A" }] } });
        assert_eq!(modelos_da_sessao(&s2).len(), 1);
    }
}

#[cfg(test)]
mod teste_real {
    use super::*;

    /// Instala o OpenCode pelo registro ACP, abre a sessão e faz uma pergunta.
    #[tokio::test]
    #[ignore]
    async fn e2e_acp_opencode() {
        let p = crate::presets::agente_acp("opencode", "OpenCode (ACP)");
        if instalado(&p).is_none() {
            let script = script_instalacao(&p).await.expect("script");
            let st = std::process::Command::new("powershell").args(["-NoProfile", "-Command", &script]).status().unwrap();
            println!("instalação: {st}");
        }
        println!("instalado: {:?}", instalado(&p));
        let s = sondar(&p).await;
        match &s {
            Ok(s) => println!("modelos ({}): {:?}\nesforços: {:?}", s.modelos.len(), s.modelos.iter().take(8).collect::<Vec<_>>(), s.esforcos),
            Err(e) => println!("sondar: {e}"),
        }
        let pedido = Pedido { sistema: "Responda em uma palavra.", usuario: "Qual a cor do céu limpo?", max_saida: 50, pasta_trabalho: ".", esforco: Some("low") };
        let modelo = s.ok().and_then(|s| s.modelos.iter().find(|(id, _)| id.contains("big-pickle")).map(|(id, _)| id.clone())).unwrap_or_default();
        match chamar(&p, &modelo, &pedido).await {
            Ok(r) => println!("resposta [{modelo}]: {:?} entrada={} saida={}", r.texto.trim(), r.tokens_entrada, r.tokens_saida),
            Err(e) => println!("ERRO: {e}"),
        }
    }
}

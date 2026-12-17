mod acp;
mod atualizar;
mod contas;
mod entregas;
mod instalar;
mod llm;
mod presets;
mod project;
mod router;
mod secrets;
mod store;
mod tarefa;
mod teste;
mod types;

use serde::Serialize;
use serde_json::json;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tauri::State;
use types::*;

struct Estado {
    config: Mutex<ConfigApp>,
    catalogo: Mutex<Catalogo>,
}

fn arquivo_config() -> PathBuf {
    store::data_dir().join("config.json")
}
fn arquivo_catalogo() -> PathBuf {
    store::data_dir().join("catalogo.json")
}

fn carregar_config() -> ConfigApp {
    let mut c = match store::load_json::<ConfigApp>(&arquivo_config()) {
        Ok(Some(c)) => c,
        _ => ConfigApp::default(),
    };
    if c.ajustes.obsidian_pasta.is_empty() {
        let sugestao = store::home_dir()
            .join("Documents")
            .join("Obsidian Vault")
            .join("Memoria-Unificada")
            .join("projetos");
        if sugestao.is_dir() {
            c.ajustes.obsidian_pasta = sugestao.to_string_lossy().to_string();
        }
    }
    c
}

/// Carrega o catálogo do usuário e acrescenta provedores/modelos novos do padrão sem apagar edições.
fn carregar_catalogo() -> Catalogo {
    let padrao = presets::catalogo_padrao();
    let mut c = match store::load_json::<Catalogo>(&arquivo_catalogo()) {
        Ok(Some(c)) => c,
        _ => padrao.clone(),
    };
    for p in &padrao.provedores {
        if !c.provedores.iter().any(|x| x.id == p.id) {
            c.provedores.push(p.clone());
        }
    }
    if c.versao < padrao.versao {
        // Atualiza os argumentos dos CLIs (ex.: modo enxuto do Claude Code), mantendo o resto.
        for p in &padrao.provedores {
            if let (Some(atual), Some(spec)) = (c.provedores.iter_mut().find(|x| x.id == p.id), p.cli.as_ref()) {
                atual.cli = Some(spec.clone());
            }
        }
        for m in &padrao.modelos {
            match c.modelos.iter_mut().find(|x| x.chave() == m.chave()) {
                Some(x) if x.nome.is_empty() => x.nome = m.nome.clone(),
                Some(_) => {}
                None => c.modelos.push(m.clone()),
            }
        }
        if c.versao < 6 {
            // OpenCode agora roda pelo agente ACP oficial (sem Node.js).
            if let Some(novo) = padrao.provedores.iter().find(|p| p.id == "opencode") {
                for x in c.provedores.iter_mut().filter(|p| p.id == "opencode") {
                    *x = novo.clone();
                }
            }
        }
        if c.versao < 5 {
            // Codex agora entra como "ChatGPT" pelo agente ACP oficial; o Gemini CLI antigo saiu.
            c.provedores.retain(|p| p.id != "codex-cli" && p.id != "gemini-cli");
            c.modelos.retain(|m| m.provedor != "codex-cli" && m.provedor != "gemini-cli");
        }
        if c.versao < 3 {
            // Nomes novos dos provedores e o Gemini CLI antigo (conta pessoal descontinuada) fora da rota.
            for p in &padrao.provedores {
                if let Some(atual) = c.provedores.iter_mut().find(|x| x.id == p.id) {
                    atual.nome = p.nome.clone();
                }
            }
            for m in c.modelos.iter_mut().filter(|m| m.provedor == "gemini-cli") {
                m.ativo = false;
            }
        }
        c.versao = padrao.versao;
    }
    let _ = store::save_json(&arquivo_catalogo(), &c);
    c
}

fn projeto_por_id(config: &ConfigApp, id: &str) -> Result<ProjetoRef, String> {
    config
        .projetos
        .iter()
        .find(|p| p.id == id)
        .cloned()
        .ok_or_else(|| "Projeto não encontrado.".into())
}

// ---------------- Estado geral ----------------

#[tauri::command]
fn estado_geral(estado: State<Estado>) -> serde_json::Value {
    let c = estado.config.lock().unwrap();
    let gasto: f64 = c.projetos.iter().map(|p| entregas::gasto_mes(p, None)).sum();
    let modelos_projeto: Vec<_> = presets::MODELOS_PROJETO
        .iter()
        .map(|m| json!({ "id": m.id, "nome": m.nome, "descricao": m.descricao, "agentes": m.agentes }))
        .collect();
    json!({
        "ajustes": c.ajustes,
        "projetos": c.projetos,
        "gastoMes": gasto,
        "modelosProjeto": modelos_projeto,
        "presets": presets::todos_presets(),
        "pastaDados": store::data_dir(),
    })
}

#[tauri::command]
fn salvar_ajustes(estado: State<Estado>, ajustes: Ajustes) -> Result<(), String> {
    let mut c = estado.config.lock().unwrap();
    c.ajustes = ajustes;
    store::save_json(&arquivo_config(), &*c)
}

// ---------------- Projetos ----------------

#[tauri::command]
fn criar_projeto(
    estado: State<Estado>,
    nome: String,
    caminho: String,
    modelo_projeto: String,
    contexto: String,
) -> Result<ProjetoRef, String> {
    let nome = nome.trim().to_string();
    if nome.is_empty() || caminho.trim().is_empty() {
        return Err("Informe nome e pasta do projeto.".into());
    }
    if !Path::new(caminho.trim()).is_absolute() {
        return Err("Escolha uma pasta (caminho completo).".into());
    }
    let mut c = estado.config.lock().unwrap();
    if c.projetos.iter().any(|p| Path::new(&p.caminho) == Path::new(caminho.trim())) {
        return Err("Esta pasta já é um projeto aberto.".into());
    }
    let p = ProjetoRef {
        id: store::random_id(),
        nome,
        caminho: caminho.trim().to_string(),
        modelo_projeto,
        criado_em: store::now_iso(),
        orcamento_mensal_usd: None,
        comando_teste: None,
    };
    project::inicializar(&p, &contexto)?;
    c.projetos.push(p.clone());
    store::save_json(&arquivo_config(), &*c)?;
    Ok(p)
}

#[tauri::command]
fn remover_projeto(estado: State<Estado>, id: String) -> Result<(), String> {
    let mut c = estado.config.lock().unwrap();
    c.projetos.retain(|p| p.id != id);
    store::save_json(&arquivo_config(), &*c)
}

#[tauri::command]
fn salvar_comando_teste(estado: State<Estado>, id: String, comando: String) -> Result<(), String> {
    let mut c = estado.config.lock().unwrap();
    let p = c.projetos.iter_mut().find(|p| p.id == id).ok_or("Projeto não encontrado.")?;
    let cmd = comando.trim();
    p.comando_teste = (!cmd.is_empty()).then(|| cmd.to_string());
    store::save_json(&arquivo_config(), &*c)
}

#[tauri::command]
fn salvar_orcamento_projeto(estado: State<Estado>, id: String, valor: Option<f64>) -> Result<(), String> {
    let mut c = estado.config.lock().unwrap();
    let p = c.projetos.iter_mut().find(|p| p.id == id).ok_or("Projeto não encontrado.")?;
    p.orcamento_mensal_usd = valor.filter(|v| *v > 0.0);
    store::save_json(&arquivo_config(), &*c)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DetalheProjeto {
    projeto: ProjetoRef,
    agentes: Vec<Agente>,
    contexto: String,
    gasto_mes: f64,
}

#[tauri::command]
fn abrir_projeto(estado: State<Estado>, id: String) -> Result<DetalheProjeto, String> {
    let p = projeto_por_id(&estado.config.lock().unwrap(), &id)?;
    project::inicializar(&p, "")?;
    let mut agentes = project::carregar_agentes(&p)?;
    // Agentes pré-configurados criados antes das IAs preferidas: recebem as IAs fortes do padrão.
    let mut mudou = false;
    for a in agentes.iter_mut().filter(|a| a.modelos_preferidos.is_empty() && a.esforco.is_none()) {
        if let Some(padrao) = a.preset.as_deref().and_then(presets::agente_preset) {
            a.modelos_preferidos = padrao.modelos_preferidos;
            a.nivel = padrao.nivel;
            a.esforco = padrao.esforco;
            mudou = true;
        }
    }
    if mudou {
        project::salvar_agentes(&p, &agentes)?;
    }
    Ok(DetalheProjeto {
        agentes,
        contexto: project::ler_contexto(&p),
        gasto_mes: entregas::gasto_mes(&p, None),
        projeto: p,
    })
}

#[tauri::command]
fn salvar_contexto(estado: State<Estado>, id: String, texto: String) -> Result<(), String> {
    let p = projeto_por_id(&estado.config.lock().unwrap(), &id)?;
    store::write_atomic(&project::arquivo_contexto(&p), texto.as_bytes())
}

#[tauri::command]
fn listar_arquivos_projeto(estado: State<Estado>, id: String) -> Result<Vec<String>, String> {
    let p = projeto_por_id(&estado.config.lock().unwrap(), &id)?;
    Ok(project::listar_arquivos(&p, 3000))
}

// ---------------- Agentes ----------------

#[tauri::command]
fn salvar_agente(estado: State<Estado>, projeto_id: String, agente: Agente) -> Result<Vec<Agente>, String> {
    let p = projeto_por_id(&estado.config.lock().unwrap(), &projeto_id)?;
    let mut agente = agente;
    agente.nome = agente.nome.trim().to_string();
    if agente.nome.is_empty() {
        return Err("O agente precisa de um nome.".into());
    }
    if agente.id.trim().is_empty() {
        agente.id = format!("{}-{}", store::slug(&agente.nome), &store::random_id()[..4]);
    }
    let mut lista = project::carregar_agentes(&p)?;
    match lista.iter_mut().find(|a| a.id == agente.id) {
        Some(a) => *a = agente,
        None => lista.push(agente),
    }
    project::salvar_agentes(&p, &lista)?;
    Ok(lista)
}

#[tauri::command]
fn remover_agente(estado: State<Estado>, projeto_id: String, agente_id: String) -> Result<Vec<Agente>, String> {
    let p = projeto_por_id(&estado.config.lock().unwrap(), &projeto_id)?;
    let mut lista = project::carregar_agentes(&p)?;
    lista.retain(|a| a.id != agente_id);
    project::salvar_agentes(&p, &lista)?;
    Ok(lista)
}

#[tauri::command]
fn adicionar_preset(estado: State<Estado>, projeto_id: String, preset_id: String) -> Result<Vec<Agente>, String> {
    let p = projeto_por_id(&estado.config.lock().unwrap(), &projeto_id)?;
    let mut novo = presets::agente_preset(&preset_id).ok_or("Agente pré-configurado não encontrado.")?;
    let mut lista = project::carregar_agentes(&p)?;
    if lista.iter().any(|a| a.id == novo.id) {
        novo.id = format!("{}-{}", novo.id, &store::random_id()[..4]);
        novo.nome = format!("{} 2", novo.nome);
    }
    lista.push(novo);
    project::salvar_agentes(&p, &lista)?;
    Ok(lista)
}

#[tauri::command]
fn restaurar_agente(estado: State<Estado>, projeto_id: String, agente_id: String) -> Result<Vec<Agente>, String> {
    let p = projeto_por_id(&estado.config.lock().unwrap(), &projeto_id)?;
    let mut lista = project::carregar_agentes(&p)?;
    let a = lista.iter_mut().find(|a| a.id == agente_id).ok_or("Agente não encontrado.")?;
    let preset_id = a.preset.clone().ok_or("Este agente não veio de um pré-configurado.")?;
    let mut padrao = presets::agente_preset(&preset_id).ok_or("Pré-configurado não existe mais.")?;
    padrao.id = a.id.clone();
    *a = padrao;
    project::salvar_agentes(&p, &lista)?;
    Ok(lista)
}

// ---------------- Provedores ----------------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct StatusProvedor {
    provedor: Provedor,
    disponivel: bool,
    motivo: String,
    tem_chave_salva: bool,
    cli_instalado: bool,
    /// Comando do instalador oficial (vazio quando não dá para instalar pelo app).
    comando_instalacao: Option<String>,
    /// Provedor próprio ou agente adicionado do registro: dá para tirar do Hub.
    removivel: bool,
}

#[tauri::command]
fn status_provedores(estado: State<Estado>) -> Vec<StatusProvedor> {
    let ajustes = estado.config.lock().unwrap().ajustes.clone();
    let cat = estado.catalogo.lock().unwrap().clone();
    cat.provedores
        .into_iter()
        .map(|p| {
            let d = router::disponivel(&p, &ajustes);
            StatusProvedor {
                tem_chave_salva: p.precisa_chave && secrets::ler(&p.id, "").is_some(),
                cli_instalado: match p.tipo {
                    TipoProvedor::Acp => acp::instalado(&p).is_some(),
                    _ => p.cli.as_ref().map_or(false, |s| llm::localizar_cli(&s.comando).is_some()),
                },
                removivel: removivel(&p.id),
                comando_instalacao: if p.tipo == TipoProvedor::Acp {
                    Some("baixa a versão oficial do registro ACP".into())
                } else {
                    instalar::comando_instalacao(&p)
                },
                disponivel: d.is_ok(),
                motivo: d.unwrap_or_else(|e| e),
                provedor: p,
            }
        })
        .collect()
}

#[tauri::command]
fn salvar_chave(provedor: String, chave: String) -> Result<(), String> {
    secrets::salvar(&provedor, &chave)
}

#[tauri::command]
fn apagar_chave(provedor: String) -> Result<(), String> {
    secrets::apagar(&provedor)
}

fn provedor_de(estado: &State<'_, Estado>, id: &str) -> Result<Provedor, String> {
    let cat = estado.catalogo.lock().unwrap().clone();
    cat.provedores.into_iter().find(|p| p.id == id).ok_or_else(|| "Provedor não encontrado.".into())
}

#[tauri::command]
async fn instalar_cli(estado: State<'_, Estado>, provedor: String) -> Result<(), String> {
    let p = provedor_de(&estado, &provedor)?;
    if p.tipo == TipoProvedor::Acp {
        let script = acp::script_instalacao(&p).await?;
        return instalar::abrir_powershell(&p.nome, &script);
    }
    instalar::abrir_instalacao(&p)
}

/// Acrescenta ao catálogo os modelos que a conta informou (e atualiza os nomes dos que já existem).
fn mesclar_modelos(cat: &mut Catalogo, prov: &str, lista: &[(String, String)]) {
    for (id, nome) in lista {
        match cat.modelos.iter_mut().find(|x| x.provedor == prov && &x.modelo == id) {
            Some(x) => x.nome = nome.clone(),
            None => cat.modelos.push(Modelo {
                provedor: prov.into(),
                nivel: presets::nivel_pelo_nome(id),
                modelo: id.clone(),
                nome: nome.clone(),
                preco_entrada: 0.0,
                preco_saida: 0.0,
                preco_cache: 0.0,
                ativo: true,
            }),
        }
    }
}

/// Confere se o agente ACP abre uma sessão (login ok) e traz os modelos dele para o catálogo.
#[tauri::command]
async fn verificar_acp(estado: State<'_, Estado>, provedor: String) -> Result<serde_json::Value, String> {
    let p = provedor_de(&estado, &provedor)?;
    match acp::sondar(&p).await {
        Ok(s) => {
            let mut cat = estado.catalogo.lock().unwrap().clone();
            let mut lista = s.modelos.clone();
            if lista.is_empty() {
                lista.push(("padrao".into(), "Modelo padrão da conta".into()));
            }
            mesclar_modelos(&mut cat, &p.id, &lista);
            store::save_json(&arquivo_catalogo(), &cat)?;
            *estado.catalogo.lock().unwrap() = cat;
            Ok(json!({ "pronto": true, "modelos": lista.len(), "esforcos": s.esforcos }))
        }
        Err(e) if e.starts_with("LOGIN:") => Ok(json!({ "pronto": false, "login": true, "motivo": e.trim_start_matches("LOGIN:").trim() })),
        Err(e) => Err(e),
    }
}

/// Agentes do registro ACP oficial, marcando os que já estão no Hub.
#[tauri::command]
async fn registro_acp(estado: State<'_, Estado>) -> Result<Vec<serde_json::Value>, String> {
    let reg = acp::registro().await?;
    let cat = estado.catalogo.lock().unwrap().clone();
    let ja: Vec<String> = cat.provedores.iter().filter_map(|p| p.acp.as_ref().map(|a| a.registro.clone())).collect();
    Ok(reg["agents"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|a| a["distribution"]["npx"].is_object() || a["distribution"]["binary"]["windows-x86_64"].is_object())
        .map(|a| {
            json!({
                "id": a["id"], "nome": a["name"], "descricao": a["description"], "versao": a["version"],
                "adicionado": a["id"].as_str().is_some_and(|i| ja.iter().any(|x| x == i)),
                "precisaNode": !a["distribution"]["binary"]["windows-x86_64"].is_object(),
            })
        })
        .collect())
}

#[tauri::command]
fn adicionar_acp(estado: State<Estado>, id: String, nome: String) -> Result<(), String> {
    let mut cat = estado.catalogo.lock().unwrap().clone();
    let p = presets::agente_acp(&id, &nome);
    if !cat.provedores.iter().any(|x| x.id == p.id) {
        cat.provedores.push(p);
    }
    store::save_json(&arquivo_catalogo(), &cat)?;
    *estado.catalogo.lock().unwrap() = cat;
    Ok(())
}

/// Provedor próprio com API compatível com a da OpenAI (vLLM, LM Studio, Together, um servidor da empresa…).
#[tauri::command]
async fn adicionar_provedor_custom(estado: State<'_, Estado>, nome: String, url: String, chave: String) -> Result<usize, String> {
    let nome = nome.trim().to_string();
    let url = url.trim().trim_end_matches('/').to_string();
    if nome.is_empty() || !(url.starts_with("http://") || url.starts_with("https://")) {
        return Err("Dê um nome e um endereço que comece com http:// ou https://.".into());
    }
    let slug: String = nome.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    let id = format!("custom-{}", slug.trim_matches('-'));
    let p = Provedor {
        id: id.clone(),
        nome: nome.clone(),
        tipo: TipoProvedor::Openai,
        url_base: url,
        env_chave: String::new(),
        precisa_chave: !chave.trim().is_empty(),
        local: false,
        cli: None,
        site_chave: String::new(),
        acp: None,
    };
    if p.precisa_chave {
        secrets::salvar(&id, chave.trim())?;
    }
    let lista = llm::listar_modelos(&p).await.unwrap_or_default();
    let mut cat = estado.catalogo.lock().unwrap().clone();
    cat.provedores.retain(|x| x.id != id);
    cat.modelos.retain(|m| m.provedor != id);
    for m in &lista {
        cat.modelos.push(Modelo {
            provedor: id.clone(),
            nivel: presets::nivel_pelo_nome(m),
            modelo: m.clone(),
            nome: String::new(),
            preco_entrada: 0.0,
            preco_saida: 0.0,
            preco_cache: 0.0,
            ativo: true,
        });
    }
    cat.provedores.push(p);
    store::save_json(&arquivo_catalogo(), &cat)?;
    *estado.catalogo.lock().unwrap() = cat;
    Ok(lista.len())
}

fn removivel(id: &str) -> bool {
    id.starts_with("custom-") || (id.starts_with("acp-") && !presets::AGENTES_ACP.iter().any(|(r, _)| format!("acp-{r}") == id))
}

/// Tira do Hub um agente do registro ou um provedor próprio (os de fábrica ficam).
#[tauri::command]
fn remover_provedor(estado: State<Estado>, id: String) -> Result<(), String> {
    if !removivel(&id) {
        return Err("Só dá para remover provedores próprios e agentes adicionados do registro.".into());
    }
    let mut cat = estado.catalogo.lock().unwrap().clone();
    cat.provedores.retain(|p| p.id != id);
    cat.modelos.retain(|m| m.provedor != id);
    let _ = secrets::apagar(&id);
    store::save_json(&arquivo_catalogo(), &cat)?;
    *estado.catalogo.lock().unwrap() = cat;
    Ok(())
}

#[tauri::command]
async fn login_cli(estado: State<'_, Estado>, provedor: String) -> Result<String, String> {
    let p = provedor_de(&estado, &provedor)?;
    if p.tipo == TipoProvedor::Acp {
        return acp::entrar(&p).await;
    }
    llm::abrir_login(&p).map(|_| "Abri uma janela para você entrar na conta.".into())
}

/// Sai da conta da IA: o cartão volta para "Outros agentes".
#[tauri::command]
async fn sair_conta(estado: State<'_, Estado>, provedor: String) -> Result<(), String> {
    let p = provedor_de(&estado, &provedor)?;
    match p.tipo {
        TipoProvedor::Acp => acp::sair(&p),
        TipoProvedor::Cli => llm::sair_cli(&p).await,
        _ => Err("Este provedor usa chave de API: apague a chave para desconectar.".into()),
    }
}

#[tauri::command]
async fn listar_modelos_provedor(estado: State<'_, Estado>, provedor: String) -> Result<Vec<String>, String> {
    let p = {
        let cat = estado.catalogo.lock().unwrap();
        cat.provedores.iter().find(|p| p.id == provedor).cloned().ok_or("Provedor não encontrado.")?
    };
    llm::listar_modelos(&p).await
}

/// Consumo do plano de cada conta pronta (Claude, Antigravity, OpenCode), em paralelo.
#[tauri::command]
async fn consumo_contas(estado: State<'_, Estado>) -> Result<Vec<contas::ConsumoConta>, String> {
    let ajustes = estado.config.lock().unwrap().ajustes.clone();
    let cat = estado.catalogo.lock().unwrap().clone();
    let pronto = |id: &str| cat.provedores.iter().find(|p| p.id == id).is_some_and(|p| router::disponivel(p, &ajustes).is_ok());
    let (claude, agy) = tokio::join!(
        async { if pronto("claude-cli") { Some(contas::consumo_claude().await) } else { None } },
        async { if pronto("agy") { Some(contas::consumo_agy().await) } else { None } },
    );
    let opencode = pronto("opencode").then(contas::consumo_opencode);
    Ok([claude, agy, opencode].into_iter().flatten().collect())
}

/// Pergunta a cada conta quais modelos ela oferece e acrescenta os novos ao catálogo.
#[tauri::command]
async fn atualizar_modelos_contas(estado: State<'_, Estado>) -> Result<Catalogo, String> {
    // Agentes ACP instalados e com login: cada um diz os modelos que tem.
    let agentes: Vec<Provedor> = estado
        .catalogo
        .lock()
        .unwrap()
        .provedores
        .iter()
        .filter(|p| p.tipo == TipoProvedor::Acp && acp::instalado(p).is_some() && acp::verificado(p))
        .cloned()
        .collect();
    let sondas = async {
        let mut v = Vec::new();
        for p in &agentes {
            if let Ok(s) = acp::sondar(p).await {
                v.push((p.id.clone(), s.modelos));
            }
        }
        v
    };
    let (claude, agy, acps) = tokio::join!(contas::modelos_claude(), contas::modelos_agy(), sondas);
    let mut cat = estado.catalogo.lock().unwrap().clone();
    for (prov, lista) in acps {
        mesclar_modelos(&mut cat, &prov, &lista);
    }
    for (prov, lista) in [("claude-cli", claude), ("agy", agy)] {
        for m in lista.unwrap_or_default() {
            match cat.modelos.iter_mut().find(|x| x.provedor == prov && x.modelo == m.id) {
                Some(x) => x.nome = m.nome,
                None => cat.modelos.push(Modelo {
                    provedor: prov.into(),
                    nivel: presets::nivel_pelo_nome(&m.id),
                    modelo: m.id,
                    nome: m.nome,
                    preco_entrada: 0.0,
                    preco_saida: 0.0,
                    preco_cache: 0.0,
                    ativo: true,
                }),
            }
        }
    }
    store::save_json(&arquivo_catalogo(), &cat)?;
    *estado.catalogo.lock().unwrap() = cat.clone();
    Ok(cat)
}

#[tauri::command]
fn obter_catalogo(estado: State<Estado>) -> Catalogo {
    estado.catalogo.lock().unwrap().clone()
}

#[tauri::command]
fn salvar_catalogo(estado: State<Estado>, catalogo: Catalogo) -> Result<(), String> {
    store::save_json(&arquivo_catalogo(), &catalogo)?;
    *estado.catalogo.lock().unwrap() = catalogo;
    Ok(())
}

#[tauri::command]
fn restaurar_catalogo(estado: State<Estado>) -> Result<Catalogo, String> {
    let c = presets::catalogo_padrao();
    store::save_json(&arquivo_catalogo(), &c)?;
    *estado.catalogo.lock().unwrap() = c.clone();
    Ok(c)
}

// ---------------- Tarefas e entregas ----------------

#[tauri::command]
fn previa_rota(estado: State<Estado>, pedido: tarefa::PedidoTarefa) -> Result<router::Plano, String> {
    let config = estado.config.lock().unwrap().clone();
    let cat = estado.catalogo.lock().unwrap().clone();
    let p = projeto_por_id(&config, &pedido.projeto_id)?;
    tarefa::planejar(&config, &cat, &p, &pedido).map(|(_, plano)| plano)
}

#[tauri::command]
async fn executar_tarefa(
    app: tauri::AppHandle,
    estado: State<'_, Estado>,
    pedido: tarefa::PedidoTarefa,
) -> Result<tarefa::ResultadoTarefa, String> {
    let config = estado.config.lock().unwrap().clone();
    let cat = estado.catalogo.lock().unwrap().clone();
    tarefa::executar(Some(app), config, cat, pedido).await
}

/// Procura uma versão nova nas Releases do GitHub.
#[tauri::command]
async fn verificar_atualizacao() -> Result<atualizar::Verificacao, String> {
    atualizar::verificar().await
}

/// Baixa o instalador da versão nova, abre e fecha o Hub para ele poder substituir os arquivos.
#[tauri::command]
async fn instalar_atualizacao(app: tauri::AppHandle, url: String) -> Result<(), String> {
    atualizar::baixar_e_abrir(&url).await?;
    tokio::time::sleep(std::time::Duration::from_millis(800)).await;
    app.exit(0);
    Ok(())
}

/// Para o plano do orquestrador depois da etapa em andamento.
#[tauri::command]
fn parar_plano() {
    tarefa::parar_etapas();
}

#[tauri::command]
fn listar_entregas(estado: State<Estado>, projeto_id: Option<String>) -> Vec<serde_json::Value> {
    let c = estado.config.lock().unwrap();
    let mut v = Vec::new();
    for p in c.projetos.iter().filter(|p| projeto_id.as_ref().map_or(true, |id| &p.id == id)) {
        for e in entregas::listar(p) {
            let mut j = serde_json::to_value(&e).unwrap_or_default();
            j["projetoId"] = json!(p.id);
            j["projetoNome"] = json!(p.nome);
            j["caminhoRelatorio"] = json!(project::pasta_relatorios(p).join(&e.relatorio));
            v.push(j);
        }
    }
    v.sort_by(|a, b| b["data"].as_str().cmp(&a["data"].as_str()));
    v
}

#[tauri::command]
fn ler_relatorio(estado: State<Estado>, caminho: String) -> Result<String, String> {
    // Só lê relatórios de projetos cadastrados.
    let c = estado.config.lock().unwrap();
    let alvo = PathBuf::from(&caminho);
    let permitido = c.projetos.iter().any(|p| alvo.starts_with(project::pasta_relatorios(p)));
    if !permitido {
        return Err("Relatório fora dos projetos cadastrados.".into());
    }
    std::fs::read_to_string(alvo).map_err(|e| e.to_string())
}

/// Abre uma pasta ou arquivo com o programa padrão do Windows (Explorer, editor…).
#[tauri::command]
fn abrir_caminho(caminho: String) -> Result<(), String> {
    if !Path::new(&caminho).exists() {
        return Err(format!("Não encontrei {caminho}."));
    }
    tauri_plugin_opener::open_path(&caminho, None::<&str>).map_err(|e| format!("Não consegui abrir {caminho}: {e}"))
}

fn mostrar_janela(app: &tauri::AppHandle) {
    use tauri::Manager;
    if let Some(j) = app.get_webview_window("main") {
        let _ = j.show();
        let _ = j.unminimize();
        let _ = j.set_focus();
    }
}

/// Ícone perto do relógio: clique abre a janela; o menu tem Abrir e Sair.
fn criar_bandeja(app: &tauri::AppHandle) -> tauri::Result<()> {
    use tauri::menu::{Menu, MenuItem};
    use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
    let abrir = MenuItem::with_id(app, "abrir", "Abrir Agentes Hub", true, None::<&str>)?;
    let sair = MenuItem::with_id(app, "sair", "Sair do Agentes Hub", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&abrir, &sair])?;
    let mut b = TrayIconBuilder::with_id("principal")
        .tooltip("Agentes Hub: continua rodando aqui")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, ev| match ev.id.as_ref() {
            "abrir" => mostrar_janela(app),
            "sair" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, ev| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = ev {
                mostrar_janela(tray.app_handle());
            }
        });
    if let Some(icone) = app.default_window_icon() {
        b = b.icon(icone.clone());
    }
    b.build(app)?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let estado = Estado {
        config: Mutex::new(carregar_config()),
        catalogo: Mutex::new(carregar_catalogo()),
    };
    tauri::Builder::default()
        // Abrir o Hub de novo (atalho, menu Iniciar) só traz a janela que já existe.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| mostrar_janela(app)))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(estado)
        .setup(|app| {
            criar_bandeja(app.handle())?;
            Ok(())
        })
        .on_window_event(|janela, evento| {
            // Fechar a janela só esconde: o Hub continua na bandeja e as tarefas seguem rodando.
            if let tauri::WindowEvent::CloseRequested { api, .. } = evento {
                api.prevent_close();
                let _ = janela.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            estado_geral,
            instalar_cli,
            verificar_acp,
            registro_acp,
            adicionar_acp,
            adicionar_provedor_custom,
            remover_provedor,
            salvar_ajustes,
            criar_projeto,
            remover_projeto,
            salvar_orcamento_projeto,
            abrir_projeto,
            salvar_contexto,
            listar_arquivos_projeto,
            salvar_agente,
            remover_agente,
            adicionar_preset,
            restaurar_agente,
            status_provedores,
            salvar_chave,
            apagar_chave,
            login_cli,
            parar_plano,
            verificar_atualizacao,
            instalar_atualizacao,
            sair_conta,
            listar_modelos_provedor,
            obter_catalogo,
            consumo_contas,
            atualizar_modelos_contas,
            salvar_catalogo,
            restaurar_catalogo,
            previa_rota,
            executar_tarefa,
            listar_entregas,
            ler_relatorio,
            abrir_caminho,
            salvar_comando_teste,
        ])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o Agentes Hub");
}

#[cfg(test)]
mod teste_tarefa_real {
    /// O orquestrador planeja e o Hub executa as etapas chamando cada agente.
    #[tokio::test]
    #[ignore]
    async fn e2e_plano_orquestrador() {
        let config = super::carregar_config();
        let cat = super::carregar_catalogo();
        let projeto = config.projetos.iter().find(|p| p.nome == "Teste Hub").expect("projeto Teste Hub").clone();
        let pedido = super::tarefa::PedidoTarefa {
            projeto_id: projeto.id.clone(),
            agente_id: "orquestrador".into(),
            tarefa: "Plano curto, no máximo 2 etapas: crie a página precos.html com 3 planos (Básico, Pro, Empresa) no mesmo estilo das outras páginas, e depois o documentador acrescenta a página ao docs/README.md.".into(),
            anexos: vec![],
            incluir_arvore: true,
            modelo_forcado: None,
            esforco: Some("low".into()),
            executar_etapas: true,
            testar: true,
                etapa_de: None,
        };
        match super::tarefa::executar(None, config, cat, pedido).await {
            Ok(r) => {
                println!("orquestrador: {}/{} avisos={:?}", r.entrega.provedor, r.entrega.modelo, r.avisos);
                for e in &r.etapas {
                    println!("etapa {} {} [{}] {}/{} arquivos={:?} erro={:?}\n   pedido: {}", e.indice, e.agente_nome, e.status, e.provedor, e.modelo, e.arquivos, e.erro, e.pedido.replace('\n', " "));
                }
            }
            Err(e) => println!("ERRO: {e}"),
        }
    }

    /// O agente entrega, o teste do projeto falha, o Hub devolve o erro e o agente corrige.
    /// Projeto temporário com um teste que pede um detalhe que o pedido não menciona.
    #[tokio::test]
    #[ignore]
    async fn e2e_teste_e_correcao() {
        let pasta = std::env::temp_dir().join(format!("hub-teste-{}", crate::store::random_id()));
        std::fs::create_dir_all(&pasta).unwrap();
        std::fs::write(pasta.join("calc.py"), "def soma(a, b):\n    return a + b\n").unwrap();
        std::fs::write(
            pasta.join("test_calc.py"),
            "from calc import soma, multiplica\n\nassert soma(2, 3) == 5\nassert multiplica(2, 3) == 6\n\
             # Regra do projeto: números podem chegar como texto.\nassert multiplica('2', 3) == 6, \"multiplica('2', 3) deveria dar 6\"\nprint('TESTES OK')\n",
        )
        .unwrap();
        let mut config = super::carregar_config();
        let cat = super::carregar_catalogo();
        let projeto = super::ProjetoRef {
            id: crate::store::random_id(),
            nome: "Teste correção".into(),
            caminho: pasta.to_string_lossy().into_owned(),
            modelo_projeto: "web".into(),
            criado_em: crate::store::now_iso(),
            orcamento_mensal_usd: None,
            comando_teste: Some("python test_calc.py".into()),
        };
        crate::project::inicializar(&projeto, "Biblioteca Python pequena.").unwrap();
        config.projetos.push(projeto.clone());
        let agentes = crate::project::carregar_agentes(&projeto).unwrap();
        let agente = agentes.iter().find(|a| a.pode_escrever_arquivos && a.id != "documentador" && a.id != "orquestrador").unwrap();
        println!("pasta={} agente={}", pasta.display(), agente.id);
        let pedido = super::tarefa::PedidoTarefa {
            projeto_id: projeto.id.clone(),
            agente_id: agente.id.clone(),
            tarefa: "Adicione em calc.py a função multiplica(a, b), que devolve o produto. Grave o calc.py completo.".into(),
            anexos: vec!["calc.py".into()],
            incluir_arvore: false,
            modelo_forcado: None,
            esforco: Some("low".into()),
            executar_etapas: false,
            testar: true,
            etapa_de: None,
        };
        match super::tarefa::executar(None, config, cat, pedido).await {
            Ok(r) => println!("entrega {} arquivos={:?} avisos={:?}", r.entrega.modelo, r.entrega.arquivos, r.avisos),
            Err(e) => println!("ERRO: {e}"),
        }
        for e in crate::entregas::listar(&projeto).iter().rev() {
            let t = e.teste.as_ref().map(|t| format!("passou={} codigo={:?} saida={}", t.passou, t.codigo, t.saida.lines().last().unwrap_or("")));
            println!("- [{}] etapa={:?} {} arquivos={:?} teste={:?}", e.agente_nome, e.indice_etapa, e.status, e.arquivos, t);
        }
        println!("calc.py final:\n{}", std::fs::read_to_string(pasta.join("calc.py")).unwrap());
    }

    /// Roda uma tarefa de verdade no projeto "Teste Hub" forçando Gemini (agy) e OpenCode.
    #[tokio::test]
    #[ignore]
    async fn e2e_tarefa_gemini_opencode() {
        let config = super::carregar_config();
        let cat = super::carregar_catalogo();
        let projeto = config.projetos.iter().find(|p| p.nome == "Teste Hub").expect("projeto Teste Hub").clone();
        let casos = [
            ("agy", "gemini-4-neon-high", "Crie o arquivo docs/faq.md com 3 perguntas frequentes sobre o site Teste Hub, cada uma com resposta curta."),
            ("opencode", "big-pickle", "Crie o arquivo robots.txt permitindo todos os robôs e apontando o sitemap para /sitemap.xml."),
        ];
        for (prov, modelo, texto) in casos {
            let existe = cat.modelos.iter().any(|m| m.provedor == prov && m.modelo == modelo);
            println!("== {prov}/{modelo} (no catálogo: {existe})");
            let pedido = super::tarefa::PedidoTarefa {
                projeto_id: projeto.id.clone(),
                agente_id: "auto".into(),
                tarefa: texto.into(),
                anexos: vec![],
                incluir_arvore: false,
                modelo_forcado: Some(format!("{prov}/{modelo}")),
                esforco: None,
                executar_etapas: false,
                testar: true,
                etapa_de: None,
            };
            match super::tarefa::executar(None, config.clone(), cat.clone(), pedido).await {
                Ok(r) => println!("ok agente={} via={} modelo={}/{} tokens={}/{} ms={} arquivos={:?} avisos={:?}",
                    r.entrega.agente_nome, r.entrega.via, r.entrega.provedor, r.entrega.modelo,
                    r.entrega.tokens_entrada, r.entrega.tokens_saida, r.entrega.duracao_ms, r.entrega.arquivos, r.avisos),
                Err(e) => println!("ERRO: {e}"),
            }
        }
    }
}

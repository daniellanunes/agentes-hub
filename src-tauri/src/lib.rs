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
    /// O programa achado é a cópia que o OpenBot baixou (some se o OpenBot for desinstalado).
    cli_do_openbot: bool,
    /// Comando do instalador oficial (vazio quando não dá para instalar pelo app).
    comando_instalacao: Option<String>,
}

#[tauri::command]
fn status_provedores(estado: State<Estado>) -> Vec<StatusProvedor> {
    let ajustes = estado.config.lock().unwrap().ajustes.clone();
    let cat = estado.catalogo.lock().unwrap().clone();
    cat.provedores
        .into_iter()
        .map(|p| {
            let d = router::disponivel(&p, &ajustes);
            let exe = p.cli.as_ref().and_then(|s| llm::localizar_cli(&s.comando));
            StatusProvedor {
                tem_chave_salva: p.precisa_chave && secrets::ler(&p.id, "").is_some(),
                cli_instalado: exe.is_some(),
                cli_do_openbot: exe.as_ref().is_some_and(|e| e.to_string_lossy().contains("OpenBot")),
                comando_instalacao: instalar::comando_instalacao(&p),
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

#[tauri::command]
fn instalar_cli(estado: State<Estado>, provedor: String) -> Result<(), String> {
    let cat = estado.catalogo.lock().unwrap().clone();
    let p = cat.provedores.iter().find(|p| p.id == provedor).ok_or("Provedor não encontrado.")?;
    instalar::abrir_instalacao(p)
}

#[tauri::command]
fn login_cli(estado: State<Estado>, provedor: String) -> Result<(), String> {
    let cat = estado.catalogo.lock().unwrap().clone();
    let p = cat.provedores.iter().find(|p| p.id == provedor).ok_or("Provedor não encontrado.")?;
    llm::abrir_login(p)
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
    let (claude, agy, opencode) = tokio::join!(contas::modelos_claude(), contas::modelos_agy(), contas::modelos_opencode());
    let mut cat = estado.catalogo.lock().unwrap().clone();
    for (prov, lista) in [("claude-cli", claude), ("agy", agy), ("opencode", opencode)] {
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

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let estado = Estado {
        config: Mutex::new(carregar_config()),
        catalogo: Mutex::new(carregar_catalogo()),
    };
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(estado)
        .invoke_handler(tauri::generate_handler![
            estado_geral,
            instalar_cli,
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
        ])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o Agentes Hub");
}

#[cfg(test)]
mod teste_tarefa_real {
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

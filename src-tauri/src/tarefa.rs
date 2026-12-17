//! Execução de uma tarefa: escolhe agente e nível, monta um contexto enxuto, tenta as rotas
//! em ordem de custo e transforma a resposta numa entrega registrada.

use crate::entregas;
use crate::llm;
use crate::presets;
use crate::project;
use crate::router::{self, Gastos, Plano};
use crate::store;
use crate::types::*;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct PedidoTarefa {
    pub projeto_id: String,
    /// Id do agente ou "auto".
    pub agente_id: String,
    pub tarefa: String,
    #[serde(default)]
    pub anexos: Vec<String>,
    #[serde(default)]
    pub incluir_arvore: bool,
    /// Força um modelo ("provedor/modelo") só nesta tarefa.
    #[serde(default)]
    pub modelo_forcado: Option<String>,
    /// Esforço só nesta tarefa (low…max). Vazio = o do agente.
    #[serde(default)]
    pub esforco: Option<String>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ResultadoTarefa {
    pub entrega: Entrega,
    pub resposta: String,
    pub avisos: Vec<String>,
    pub erros: Vec<String>,
    pub caminho_relatorio: String,
}

pub struct Montagem {
    pub agente: Agente,
    pub nivel: Nivel,
    pub sistema: String,
    pub usuario: String,
    pub avisos: Vec<String>,
}

fn progresso(app: &Option<AppHandle>, projeto_id: &str, texto: &str) {
    let Some(app) = app else { return };
    let _ = app.emit(
        "tarefa-progresso",
        serde_json::json!({ "projetoId": projeto_id, "texto": texto }),
    );
}

/// Monta agente, nível e prompts (usado também na prévia de rota, sem chamar IA).
pub fn montar(projeto: &ProjetoRef, ajustes: &Ajustes, pedido: &PedidoTarefa) -> Result<Montagem, String> {
    let tarefa = pedido.tarefa.trim();
    if tarefa.is_empty() {
        return Err("Escreva a tarefa.".into());
    }
    let agentes = project::carregar_agentes(projeto)?;
    let agente = if pedido.agente_id == "auto" {
        router::escolher_agente(&agentes, tarefa).cloned().ok_or("Este projeto não tem agentes ativos.")?
    } else {
        agentes
            .iter()
            .find(|a| a.id == pedido.agente_id)
            .cloned()
            .ok_or("Agente não encontrado.")?
    };
    let mut avisos = Vec::new();

    // Anexos com teto de caracteres: o maior gasto de tokens costuma estar aqui.
    let mut orcamento = ajustes.max_contexto_chars;
    let mut anexos = String::new();
    for rel in &pedido.anexos {
        let caminho = match project::caminho_seguro(projeto, rel) {
            Ok(c) => c,
            Err(e) => {
                avisos.push(e);
                continue;
            }
        };
        let Ok(conteudo) = std::fs::read_to_string(&caminho) else {
            avisos.push(format!("Não deu para ler {rel} (binário ou ausente)."));
            continue;
        };
        if orcamento == 0 {
            avisos.push(format!("{rel} ficou de fora: limite de contexto atingido."));
            continue;
        }
        let corte: String = conteudo.chars().take(orcamento).collect();
        if corte.len() < conteudo.len() {
            avisos.push(format!("{rel} foi cortado para caber no limite de contexto."));
        }
        orcamento = orcamento.saturating_sub(corte.len());
        anexos.push_str(&format!("\n--- {rel} ---\n{corte}\n"));
    }
    let arvore = if pedido.incluir_arvore && orcamento > 0 {
        project::arvore_compacta(projeto, orcamento.min(8_000))
    } else {
        String::new()
    };
    let nivel = router::nivel_da_tarefa(&agente, tarefa, anexos.len());

    // Sistema = parte estável (cacheável). Tarefa e anexos ficam na mensagem do usuário.
    let mut sistema = agente.prompt_sistema.trim().to_string();
    if agente.id == "orquestrador" {
        sistema.push_str("\n\nTime disponível neste projeto:\n");
        for a in agentes.iter().filter(|a| a.ativo && a.id != agente.id) {
            sistema.push_str(&format!("- {} ({}): {}\n", a.nome, a.papel, a.descricao));
        }
    }
    if agente.pode_escrever_arquivos {
        sistema.push_str(presets::instrucoes_entrega());
        if !agente.pasta_saida.trim().is_empty() {
            sistema.push_str(&format!("\n- Seus arquivos ficam em '{}/'.", agente.pasta_saida.trim()));
        }
    } else {
        sistema.push_str("\n\nResponda em texto (não crie arquivos). Termine com a seção '## Resumo' (até 5 linhas).");
    }
    let contexto = project::ler_contexto(projeto);
    if !contexto.trim().is_empty() {
        sistema.push_str("\n\n# Contexto do projeto\n");
        sistema.push_str(contexto.trim());
    }
    let memoria = project::ler_memoria(projeto, &agente.id);
    if !memoria.trim().is_empty() {
        sistema.push_str("\n\n# Suas entregas anteriores neste projeto (resumo)\n");
        sistema.push_str(memoria.trim());
    }

    let mut usuario = tarefa.to_string();
    if !anexos.is_empty() {
        usuario.push_str("\n\n# Arquivos anexados\n");
        usuario.push_str(&anexos);
    }
    if !arvore.is_empty() {
        usuario.push_str("\n\n# Arquivos do projeto\n");
        usuario.push_str(&arvore);
    }
    Ok(Montagem { agente, nivel, sistema, usuario, avisos })
}

pub fn gastos(config: &ConfigApp, projeto: &ProjetoRef, agente_id: &str) -> Gastos {
    Gastos {
        global: config.projetos.iter().map(|p| entregas::gasto_mes(p, None)).sum(),
        projeto: entregas::gasto_mes(projeto, None),
        agente: entregas::gasto_mes(projeto, Some(agente_id)),
    }
}

pub fn planejar(config: &ConfigApp, catalogo: &Catalogo, projeto: &ProjetoRef, pedido: &PedidoTarefa) -> Result<(Montagem, Plano), String> {
    let mut m = montar(projeto, &config.ajustes, pedido)?;
    let tokens = ((m.sistema.len() + m.usuario.len()) / 4) as u64;
    let g = gastos(config, projeto, &m.agente.id);
    let mut agente_plano = m.agente.clone();
    if let Some(forcado) = &pedido.modelo_forcado {
        if !forcado.is_empty() {
            agente_plano.modelos_preferidos = vec![forcado.clone()];
        }
    }
    let mut plano = router::planejar(catalogo, &config.ajustes, projeto, &agente_plano, m.nivel, tokens, &g);
    if pedido.modelo_forcado.as_deref().is_some_and(|f| !f.is_empty()) {
        // A IA foi escolhida à mão: o nível do agente não vale como aviso.
        plano.avisos.retain(|a| !a.starts_with("Nenhum modelo do nível pedido"));
    }
    plano.avisos.splice(0..0, m.avisos.drain(..));
    Ok((m, plano))
}

pub async fn executar(
    app: Option<AppHandle>,
    config: ConfigApp,
    catalogo: Catalogo,
    pedido: PedidoTarefa,
) -> Result<ResultadoTarefa, String> {
    let projeto = config
        .projetos
        .iter()
        .find(|p| p.id == pedido.projeto_id)
        .cloned()
        .ok_or("Projeto não encontrado.")?;
    let (m, plano) = planejar(&config, &catalogo, &projeto, &pedido)?;
    if plano.rotas.is_empty() {
        return Err(plano.avisos.join(" "));
    }
    progresso(&app, &projeto.id, &format!("{} vai cuidar da tarefa (nível {:?}).", m.agente.nome, m.nivel));

    let esforco = pedido.esforco.clone().filter(|e| !e.is_empty()).or_else(|| m.agente.esforco.clone());
    let llm_pedido = llm::Pedido {
        sistema: &m.sistema,
        usuario: &m.usuario,
        max_saida: m.agente.max_tokens_saida,
        pasta_trabalho: &projeto.caminho,
        esforco: esforco.as_deref(),
    };
    let inicio = std::time::Instant::now();
    let mut tentativas = Vec::new();
    let mut falhas = Vec::new();
    let mut sucesso = None;
    for rota in &plano.rotas {
        let Some(provedor) = catalogo.provedores.iter().find(|p| p.id == rota.provedor_id) else { continue };
        let rotulo = format!("{}/{}", rota.provedor_id, rota.modelo);
        progresso(&app, &projeto.id, &format!("Chamando {} ({})…", rotulo, rota.via));
        tentativas.push(rotulo.clone());
        match llm::chamar(provedor, &rota.modelo, &llm_pedido).await {
            Ok(r) => {
                sucesso = Some((rota.clone(), r));
                break;
            }
            Err(e) => {
                progresso(&app, &projeto.id, &format!("Falhou: {e}"));
                falhas.push(e);
            }
        }
    }

    let agora = store::now_iso();
    let mut entrega = Entrega {
        id: store::random_id(),
        data: agora,
        mes: store::current_month(),
        agente_id: m.agente.id.clone(),
        agente_nome: m.agente.nome.clone(),
        tarefa: pedido.tarefa.trim().chars().take(2000).collect(),
        provedor: String::new(),
        modelo: String::new(),
        via: String::new(),
        tokens_entrada: 0,
        tokens_saida: 0,
        tokens_cache: 0,
        custo_usd: 0.0,
        arquivos: Vec::new(),
        relatorio: String::new(),
        resumo: String::new(),
        status: "falhou".into(),
        tentativas,
        duracao_ms: inicio.elapsed().as_millis() as u64,
        nivel: Some(m.nivel),
    };

    let Some((rota, resposta)) = sucesso else {
        entrega.resumo = falhas.last().cloned().unwrap_or_default();
        let caminho = entregas::escrever_relatorio(&projeto, &entrega, "", &falhas)?;
        entrega.relatorio = nome_arquivo(&caminho);
        entregas::registrar(&projeto, &entrega)?;
        return Err(format!("Nenhuma IA concluiu a tarefa. {}", falhas.join(" | ")));
    };

    progresso(&app, &projeto.id, "Gravando a entrega…");
    let modelo = catalogo
        .modelos
        .iter()
        .find(|x| x.provedor == rota.provedor_id && x.modelo == rota.modelo)
        .cloned()
        .ok_or("Modelo sumiu do catálogo.")?;
    let (arquivos, texto_sem_arquivos) = entregas::extrair_arquivos(&resposta.texto);
    let mut erros = falhas.clone();
    let gravados = if m.agente.pode_escrever_arquivos {
        let (g, e) = entregas::gravar_arquivos(&projeto, &m.agente, &arquivos);
        erros.extend(e);
        g
    } else {
        if !arquivos.is_empty() {
            erros.push("O agente não pode gravar arquivos; os blocos foram ignorados.".into());
        }
        Vec::new()
    };

    entrega.provedor = rota.provedor_id.clone();
    entrega.nivel = Some(rota.nivel);
    entrega.modelo = rota.modelo.clone();
    entrega.via = rota.via.clone();
    entrega.tokens_entrada = resposta.tokens_entrada;
    entrega.tokens_saida = resposta.tokens_saida;
    entrega.tokens_cache = resposta.tokens_cache;
    entrega.custo_usd = router::custo_real(&modelo, &resposta);
    entrega.arquivos = gravados;
    entrega.resumo = entregas::extrair_resumo(&texto_sem_arquivos);
    entrega.status = if erros.iter().any(|e| !falhas.contains(e)) { "parcial".into() } else { "ok".into() };

    let caminho = entregas::escrever_relatorio(&projeto, &entrega, &texto_sem_arquivos, &erros)?;
    entrega.relatorio = nome_arquivo(&caminho);
    entregas::registrar(&projeto, &entrega)?;
    let _ = project::anotar_memoria(
        &projeto,
        &m.agente.id,
        &format!("- {}: {}", &entrega.data[..10.min(entrega.data.len())], entrega.resumo),
    );
    let mut avisos = plano.avisos.clone();
    if config.ajustes.obsidian_ativo && !config.ajustes.obsidian_pasta.trim().is_empty() {
        if let Err(e) = entregas::anotar_obsidian(&config.ajustes.obsidian_pasta, &projeto, &entrega) {
            avisos.push(e);
        }
    }
    progresso(&app, &projeto.id, "Pronto.");
    Ok(ResultadoTarefa {
        entrega,
        resposta: texto_sem_arquivos,
        avisos,
        erros,
        caminho_relatorio: caminho.to_string_lossy().to_string(),
    })
}

fn nome_arquivo(p: &std::path::Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()
}

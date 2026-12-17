//! Execução de uma tarefa: escolhe agente e nível, monta um contexto enxuto, tenta as rotas
//! em ordem de custo e transforma a resposta numa entrega registrada.

use crate::entregas;
use crate::llm;
use crate::presets;
use crate::project;
use crate::router::{self, Gastos, Plano};
use crate::store;
use crate::teste;
use crate::types::*;
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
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
    /// Quando o orquestrador atende: executar as etapas do plano chamando cada agente.
    #[serde(default = "sim")]
    pub executar_etapas: bool,
    /// Rodar o comando de teste do projeto depois que arquivos forem gravados.
    #[serde(default = "sim")]
    pub testar: bool,
    /// Preenchidos pelo Hub quando a tarefa é uma etapa de plano.
    #[serde(skip)]
    pub etapa_de: Option<(String, usize, String)>,
}

fn sim() -> bool {
    true
}

/// Quantas vezes o Hub devolve um teste que falhou para o agente corrigir.
const MAX_CORRECOES: usize = 3;

/// Teto de etapas por plano: cada uma é uma chamada inteira a uma IA.
const MAX_ETAPAS: usize = 8;

/// Pedido para parar o plano depois da etapa em andamento.
static PARAR: AtomicBool = AtomicBool::new(false);

pub fn parar_etapas() {
    PARAR.store(true, Ordering::SeqCst);
}

#[derive(Clone, Debug, PartialEq)]
pub struct Etapa {
    pub agente_id: String,
    pub pedido: String,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ResultadoEtapa {
    pub indice: usize,
    pub agente_id: String,
    pub agente_nome: String,
    pub pedido: String,
    /// "ok", "parcial", "falhou" ou "nao-rodou".
    pub status: String,
    pub arquivos: Vec<String>,
    pub resumo: String,
    pub provedor: String,
    pub modelo: String,
    pub via: String,
    pub custo_usd: f64,
    pub erro: Option<String>,
    pub caminho_relatorio: String,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ResultadoTarefa {
    pub entrega: Entrega,
    pub resposta: String,
    pub avisos: Vec<String>,
    pub erros: Vec<String>,
    pub caminho_relatorio: String,
    /// Etapas do plano do orquestrador executadas em seguida (vazio nas outras tarefas).
    pub etapas: Vec<ResultadoEtapa>,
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
        sistema.push_str("\n\nTime disponível neste projeto (id: nome, papel: descrição):\n");
        for a in agentes.iter().filter(|a| a.ativo && a.id != agente.id) {
            sistema.push_str(&format!("- {}: {}, {}: {}\n", a.id, a.nome, a.papel, a.descricao));
        }
        if pedido.executar_etapas {
            sistema.push_str(&format!(
                "\n# Execução do plano\nO Hub vai executar o seu plano chamando cada agente na ordem. \
                 Cada um recebe o pedido original, a descrição da etapa dele e os arquivos que as etapas anteriores gravaram. \
                 No fim da resposta, depois do resumo, liste as etapas exatamente neste formato \
                 (no máximo {MAX_ETAPAS}, só ids da lista acima, uma etapa por linha):\n\
                 <<<ETAPAS\n\
                 id-do-agente: o que ele deve fazer e entregar, com detalhes suficientes para trabalhar sozinho\n\
                 >>>ETAPAS\n\
                 Os agentes não abrem arquivos sozinhos: cite em cada etapa o caminho dos arquivos do projeto que ela precisa ler ou alterar, \
                 e o Hub anexa o conteúdo deles. \
                 Só inclua etapas que produzem algo útil (arquivos ou decisões). Não inclua uma etapa para você mesmo."
            ));
        }
    }
    if agente.pode_escrever_arquivos {
        sistema.push_str(presets::instrucoes_entrega());
        if !agente.pasta_saida.trim().is_empty() {
            sistema.push_str(&format!("\n- Seus arquivos ficam em '{}/'.", agente.pasta_saida.trim()));
        }
        if let Some(cmd) = projeto.comando_teste.as_deref().map(str::trim).filter(|c| !c.is_empty()) {
            sistema.push_str(&format!(
                "\n- Depois das mudanças, o Hub roda o comando de teste do projeto na pasta dele: `{cmd}`. \
                 Se falhar, a saída volta para você corrigir. Entregue código que passe nele e só use arquivos e dependências que existem."
            ));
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

/// Executa a tarefa e, se o orquestrador atendeu, as etapas do plano dele em sequência.
pub async fn executar(
    app: Option<AppHandle>,
    config: ConfigApp,
    catalogo: Catalogo,
    pedido: PedidoTarefa,
) -> Result<ResultadoTarefa, String> {
    let mut r = executar_uma(&app, &config, &catalogo, &pedido).await?;
    let projeto = config.projetos.iter().find(|p| p.id == pedido.projeto_id).cloned().ok_or("Projeto não encontrado.")?;
    if r.entrega.agente_id != "orquestrador" || !pedido.executar_etapas {
        if pedido.testar && !r.entrega.arquivos.is_empty() && r.entrega.status != "falhou" {
            let quem = vec![(r.entrega.agente_id.clone(), r.entrega.arquivos.clone())];
            let alvo = r.entrega.id.clone();
            testar_e_corrigir(&app, &config, &catalogo, &projeto, &pedido, &mut r, quem, alvo, 0).await;
        }
        return Ok(r);
    }
    let agentes = project::carregar_agentes(&projeto)?;
    let ids: Vec<&str> = agentes.iter().filter(|a| a.ativo && a.id != "orquestrador").map(|a| a.id.as_str()).collect();
    let (mut etapas, texto) = extrair_etapas(&r.resposta, &ids);
    r.resposta = texto;
    if etapas.is_empty() {
        r.avisos.push("O orquestrador não listou etapas para executar: veja o plano abaixo.".into());
        return Ok(r);
    }
    if etapas.len() > MAX_ETAPAS {
        r.avisos.push(format!("O plano tinha {} etapas; o Hub executou só as {MAX_ETAPAS} primeiras.", etapas.len()));
        etapas.truncate(MAX_ETAPAS);
    }
    PARAR.store(false, Ordering::SeqCst);
    let total = etapas.len();
    let arquivos_projeto = project::listar_arquivos(&projeto, 3000);
    let mut feitas: Vec<ResultadoEtapa> = Vec::new();
    let mut arquivos_anteriores: Vec<String> = Vec::new();
    let mut interrompido: Option<String> = None;
    for (i, etapa) in etapas.iter().enumerate() {
        let agente = agentes.iter().find(|a| a.id == etapa.agente_id);
        let nome = agente.map_or(etapa.agente_id.clone(), |a| a.nome.clone());
        let mut res = ResultadoEtapa {
            indice: i + 1,
            agente_id: etapa.agente_id.clone(),
            agente_nome: nome.clone(),
            pedido: etapa.pedido.clone(),
            status: "nao-rodou".into(),
            arquivos: Vec::new(),
            resumo: String::new(),
            provedor: String::new(),
            modelo: String::new(),
            via: String::new(),
            custo_usd: 0.0,
            erro: None,
            caminho_relatorio: String::new(),
        };
        if let Some(motivo) = &interrompido {
            res.erro = Some(motivo.clone());
            feitas.push(res);
            continue;
        }
        if PARAR.load(Ordering::SeqCst) {
            interrompido = Some("Você parou o plano antes desta etapa.".into());
            res.erro = interrompido.clone();
            feitas.push(res);
            continue;
        }
        progresso(&app, &projeto.id, &format!("Etapa {} de {total} · {nome}: {}", i + 1, curto(&etapa.pedido, 90)));
        let mut texto_etapa = format!(
            "# Pedido original\n{}\n\n# Sua etapa ({} de {total})\n{}\n",
            pedido.tarefa.trim(),
            i + 1,
            etapa.pedido.trim()
        );
        if !feitas.is_empty() {
            texto_etapa.push_str("\n# O que as etapas anteriores entregaram\n");
            for f in &feitas {
                let arqs = if f.arquivos.is_empty() { String::new() } else { format!(" (arquivos: {})", f.arquivos.join(", ")) };
                texto_etapa.push_str(&format!("- Etapa {} · {}: {}{arqs}\n", f.indice, f.agente_nome, f.resumo));
            }
        }
        let sub = PedidoTarefa {
            projeto_id: pedido.projeto_id.clone(),
            agente_id: etapa.agente_id.clone(),
            tarefa: texto_etapa,
            // Vão junto os arquivos das etapas anteriores e os citados no pedido da etapa
            // (com o teto de contexto dos ajustes).
            anexos: {
                let mut a = arquivos_anteriores.clone();
                for c in citados(&etapa.pedido, &arquivos_projeto) {
                    if !a.contains(&c) {
                        a.push(c);
                    }
                }
                a
            },
            incluir_arvore: true,
            modelo_forcado: None,
            esforco: pedido.esforco.clone(),
            executar_etapas: false,
            // O plano é testado inteiro no fim: no meio dele o código ainda está pela metade.
            testar: false,
            etapa_de: Some((r.entrega.id.clone(), i + 1, etapa.pedido.clone())),
        };
        match executar_uma(&app, &config, &catalogo, &sub).await {
            Ok(e) => {
                res.status = e.entrega.status.clone();
                res.arquivos = e.entrega.arquivos.clone();
                res.resumo = e.entrega.resumo.clone();
                res.provedor = e.entrega.provedor.clone();
                res.modelo = e.entrega.modelo.clone();
                res.via = e.entrega.via.clone();
                res.custo_usd = e.entrega.custo_usd;
                res.caminho_relatorio = e.caminho_relatorio.clone();
                if !e.erros.is_empty() {
                    res.erro = Some(e.erros.join(" | "));
                }
                for a in &e.entrega.arquivos {
                    if !arquivos_anteriores.contains(a) {
                        arquivos_anteriores.push(a.clone());
                    }
                }
            }
            Err(e) => {
                res.status = "falhou".into();
                res.erro = Some(e);
                // As próximas dependem desta: para aqui.
                interrompido = Some(format!("Não rodou porque a etapa {} falhou.", i + 1));
            }
        }
        feitas.push(res);
    }
    let ok = feitas.iter().filter(|f| f.status == "ok" || f.status == "parcial").count();
    progresso(&app, &projeto.id, &format!("Plano concluído: {ok} de {total} etapas entregues."));
    // Quem pode corrigir: as etapas que gravaram arquivos (a documentação fica de fora).
    let quem: Vec<(String, Vec<String>)> = feitas
        .iter()
        .filter(|f| !f.arquivos.is_empty() && f.agente_id != "documentador")
        .map(|f| (f.agente_id.clone(), f.arquivos.clone()))
        .collect();
    let alvo = feitas.iter().rev().find(|f| !f.arquivos.is_empty()).and_then(|f| {
        entregas::listar(&projeto).into_iter().find(|e| e.etapa_de.as_deref() == Some(r.entrega.id.as_str()) && e.indice_etapa == Some(f.indice)).map(|e| e.id)
    });
    r.etapas = feitas;
    if pedido.testar && interrompido.is_none() && !quem.is_empty() {
        let alvo = alvo.unwrap_or_else(|| r.entrega.id.clone());
        testar_e_corrigir(&app, &config, &catalogo, &projeto, &pedido, &mut r, quem, alvo, total).await;
    }
    Ok(r)
}

/// Roda o comando de teste do projeto. Se falhar, devolve a saída a quem escreveu
/// o código para corrigir, e testa de novo (até MAX_CORRECOES vezes).
/// `quem`: agentes candidatos e os arquivos de cada um; `alvo`: entrega que recebe o 1º resultado.
#[allow(clippy::too_many_arguments)]
async fn testar_e_corrigir(
    app: &Option<AppHandle>,
    config: &ConfigApp,
    catalogo: &Catalogo,
    projeto: &ProjetoRef,
    pedido: &PedidoTarefa,
    r: &mut ResultadoTarefa,
    quem: Vec<(String, Vec<String>)>,
    mut alvo: String,
    indice_base: usize,
) {
    let Some(cmd) = projeto.comando_teste.as_deref().map(str::trim).filter(|c| !c.is_empty()) else {
        r.avisos.push(
            "Nenhum teste rodou: este projeto não tem comando de teste. Defina em Configurar › Sobre o projeto \
             (ex.: python -m pytest, npm test, cargo test)."
                .into(),
        );
        return;
    };
    let agentes = project::carregar_agentes(projeto).unwrap_or_default();
    let nome_de = |id: &str| agentes.iter().find(|a| a.id == id).map_or(id.to_string(), |a| a.nome.clone());
    let mut arquivos: Vec<String> = Vec::new();
    for (_, a) in &quem {
        for f in a {
            if !arquivos.contains(f) {
                arquivos.push(f.clone());
            }
        }
    }
    for tentativa in 0..=MAX_CORRECOES {
        progresso(app, &projeto.id, &format!("Rodando o teste: {cmd}"));
        let t = teste::rodar(&projeto.caminho, cmd).await;
        let _ = entregas::anotar_teste(projeto, &alvo, &t);
        let tempo = format!("{} s", (t.duracao_ms + 500) / 1000);
        if t.passou {
            progresso(app, &projeto.id, &format!("Teste passou ({tempo})."));
            return;
        }
        let motivo = if t.estourou_tempo {
            "passou do tempo".to_string()
        } else {
            t.codigo.map_or("sem código de saída".into(), |c| format!("código {c}"))
        };
        if tentativa == MAX_CORRECOES {
            progresso(app, &projeto.id, &format!("O teste ainda falha depois de {MAX_CORRECOES} correções ({motivo})."));
            r.avisos.push(format!("O teste `{cmd}` ainda falha depois de {MAX_CORRECOES} correções. Veja a saída e peça um ajuste."));
            return;
        }
        if PARAR.load(Ordering::SeqCst) {
            r.avisos.push(format!("O teste `{cmd}` falhou ({motivo}) e você parou antes da correção."));
            return;
        }
        // Corrige quem escreveu os arquivos que aparecem no erro; senão, o último que escreveu código.
        let saida_norm = t.saida.replace('\\', "/");
        let corretor = quem
            .iter()
            .rev()
            .find(|(_, arqs)| arqs.iter().any(|f| {
                let nome = f.rsplit('/').next().unwrap_or(f);
                saida_norm.contains(f.as_str()) || (nome.len() > 3 && saida_norm.contains(nome))
            }))
            .or(quem.last())
            .map(|(id, _)| id.clone())
            .unwrap_or_else(|| r.entrega.agente_id.clone());
        progresso(
            app,
            &projeto.id,
            &format!("Teste falhou ({motivo}). {} vai corrigir (tentativa {} de {MAX_CORRECOES}).", nome_de(&corretor), tentativa + 1),
        );
        let arquivos_projeto = project::listar_arquivos(projeto, 3000);
        let mut anexos = arquivos.clone();
        for c in citados(&t.saida, &arquivos_projeto) {
            if !anexos.contains(&c) {
                anexos.push(c);
            }
        }
        let texto = format!(
            "# Pedido original\n{}\n\n# Correção pedida pelo Hub\n\
             Depois das últimas mudanças, o Hub rodou o comando de teste do projeto e ele falhou ({motivo}).\n\
             Comando: `{cmd}`\n\
             Encontre a causa e corrija o código para o teste passar. Só altere um teste se ele estiver errado, e diga por quê. \
             Se faltar algo que só a pessoa pode fazer (instalar um programa, uma dependência), diga isso claramente no resumo.\n\n\
             ## Final da saída do teste\n```\n{}\n```\n",
            pedido.tarefa.trim(),
            t.saida
        );
        let sub = PedidoTarefa {
            projeto_id: pedido.projeto_id.clone(),
            agente_id: corretor,
            tarefa: texto,
            anexos,
            incluir_arvore: true,
            modelo_forcado: None,
            esforco: pedido.esforco.clone(),
            executar_etapas: false,
            testar: false,
            etapa_de: Some((r.entrega.id.clone(), indice_base + tentativa + 1, format!("Corrigir o teste que falhou ({motivo})"))),
        };
        match executar_uma(app, config, catalogo, &sub).await {
            Ok(c) if !c.entrega.arquivos.is_empty() => {
                alvo = c.entrega.id.clone();
                for f in c.entrega.arquivos {
                    if !arquivos.contains(&f) {
                        arquivos.push(f);
                    }
                }
            }
            Ok(_) => {
                r.avisos.push("O teste falhou e o agente não gravou nenhuma correção: veja a resposta dele no histórico.".into());
                return;
            }
            Err(e) => {
                r.avisos.push(format!("O teste falhou e a correção não rodou: {e}"));
                return;
            }
        }
    }
}

/// Arquivos do projeto citados no texto: pelo caminho, ou pelo nome quando só um arquivo tem esse nome.
fn citados(texto: &str, arquivos: &[String]) -> Vec<String> {
    let t = texto.replace('\\', "/");
    let tem_palavra = |nome: &str| {
        t.match_indices(nome).any(|(i, _)| {
            let antes = t[..i].chars().last();
            let depois = t[i + nome.len()..].chars().next();
            let borda = |c: Option<char>| c.map_or(true, |c| !(c.is_alphanumeric() || c == '_' || c == '-' || c == '/'));
            borda(antes) && borda(depois)
        })
    };
    let mut saida = Vec::new();
    for a in arquivos {
        let rel = a.replace('\\', "/");
        let nome = rel.rsplit('/').next().unwrap_or(&rel);
        let unico = arquivos.iter().filter(|x| x.replace('\\', "/").rsplit('/').next() == Some(nome)).count() == 1;
        let citado = (rel.contains('/') && t.contains(&rel)) || (nome.contains('.') && unico && tem_palavra(nome));
        if citado {
            saida.push(a.clone());
        }
    }
    saida
}

fn curto(s: &str, n: usize) -> String {
    let s = s.trim().replace('\n', " ");
    if s.chars().count() > n { format!("{}…", s.chars().take(n).collect::<String>()) } else { s }
}

/// Lê o bloco <<<ETAPAS … >>>ETAPAS. Uma linha "id: pedido" abre uma etapa; linhas seguintes
/// sem id continuam o pedido dela. Devolve as etapas e o texto sem o bloco.
pub fn extrair_etapas(texto: &str, ids: &[&str]) -> (Vec<Etapa>, String) {
    let Some(ini) = texto.find("<<<ETAPAS") else { return (Vec::new(), texto.to_string()) };
    let corpo_ini = ini + "<<<ETAPAS".len();
    let fim_rel = texto[corpo_ini..].find(">>>ETAPAS");
    let corpo = match fim_rel {
        Some(f) => &texto[corpo_ini..corpo_ini + f],
        None => &texto[corpo_ini..],
    };
    let resto = match fim_rel {
        Some(f) => &texto[corpo_ini + f + ">>>ETAPAS".len()..],
        None => "",
    };
    let mut etapas: Vec<Etapa> = Vec::new();
    for linha in corpo.lines() {
        let l = linha.trim().trim_start_matches(|c: char| c == '-' || c == '*' || c == '•' || c.is_ascii_digit() || c == '.' || c == ')').trim();
        if l.is_empty() {
            continue;
        }
        let novo = l.split_once(':').and_then(|(id, p)| {
            let id = id.trim().trim_matches(|c| c == '`' || c == '*').to_lowercase();
            ids.iter().find(|x| x.eq_ignore_ascii_case(&id)).map(|x| Etapa { agente_id: x.to_string(), pedido: p.trim().to_string() })
        });
        match (novo, etapas.last_mut()) {
            (Some(e), _) => etapas.push(e),
            (None, Some(atual)) => {
                atual.pedido.push('\n');
                atual.pedido.push_str(l);
            }
            (None, None) => {}
        }
    }
    etapas.retain(|e| !e.pedido.trim().is_empty());
    let limpo = format!("{}{}", texto[..ini].trim_end(), resto).trim().to_string();
    (etapas, limpo)
}

async fn executar_uma(
    app: &Option<AppHandle>,
    config: &ConfigApp,
    catalogo: &Catalogo,
    pedido: &PedidoTarefa,
) -> Result<ResultadoTarefa, String> {
    let projeto = config
        .projetos
        .iter()
        .find(|p| p.id == pedido.projeto_id)
        .cloned()
        .ok_or("Projeto não encontrado.")?;
    let (m, plano) = planejar(config, catalogo, &projeto, pedido)?;
    if plano.rotas.is_empty() {
        return Err(plano.avisos.join(" "));
    }
    progresso(app, &projeto.id, &format!("{} vai cuidar da tarefa (nível {:?}).", m.agente.nome, m.nivel));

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
        progresso(app, &projeto.id, &format!("Chamando {} ({})…", rotulo, rota.via));
        tentativas.push(rotulo.clone());
        match llm::chamar(provedor, &rota.modelo, &llm_pedido).await {
            Ok(r) => {
                sucesso = Some((rota.clone(), r));
                break;
            }
            Err(e) => {
                progresso(app, &projeto.id, &format!("Falhou: {e}"));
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
        // Numa etapa de plano, guarda o pedido da etapa (o texto montado vai só para a IA).
        tarefa: pedido.etapa_de.as_ref().map_or(pedido.tarefa.as_str(), |(_, _, t)| t.as_str()).trim().chars().take(2000).collect(),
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
        etapa_de: pedido.etapa_de.as_ref().map(|(id, _, _)| id.clone()),
        indice_etapa: pedido.etapa_de.as_ref().map(|(_, i, _)| *i),
        teste: None,
    };

    let Some((rota, resposta)) = sucesso else {
        entrega.resumo = falhas.last().cloned().unwrap_or_default();
        let caminho = entregas::escrever_relatorio(&projeto, &entrega, "", &falhas)?;
        entrega.relatorio = nome_arquivo(&caminho);
        entregas::registrar(&projeto, &entrega)?;
        return Err(format!("Nenhuma IA concluiu a tarefa. {}", falhas.join(" | ")));
    };

    progresso(app, &projeto.id, "Gravando a entrega…");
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
    progresso(app, &projeto.id, "Pronto.");
    Ok(ResultadoTarefa {
        entrega,
        resposta: texto_sem_arquivos,
        avisos,
        erros,
        caminho_relatorio: caminho.to_string_lossy().to_string(),
        etapas: Vec::new(),
    })
}

fn nome_arquivo(p: &std::path::Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_etapas_do_plano() {
        let texto = "# Plano\nFazer o gato.\n\n## Resumo\nTrês etapas.\n\n<<<ETAPAS\n1. arquiteto: escolha a stack\ne monte as pastas\n- **backend**: integração com o Windows\nninguem: etapa inválida\nfrontend: animações\n>>>ETAPAS\n";
        let (etapas, limpo) = extrair_etapas(texto, &["arquiteto", "backend", "frontend"]);
        assert_eq!(etapas.len(), 3);
        assert_eq!(etapas[0], Etapa { agente_id: "arquiteto".into(), pedido: "escolha a stack\ne monte as pastas".into() });
        // Linha com id desconhecido continua a etapa anterior.
        assert_eq!(etapas[1], Etapa { agente_id: "backend".into(), pedido: "integração com o Windows\nninguem: etapa inválida".into() });
        assert_eq!(etapas[2].pedido, "animações");
        assert!(!limpo.contains("ETAPAS"));
        assert!(limpo.ends_with("Três etapas."));
    }

    #[test]
    fn acha_arquivos_citados() {
        let arqs: Vec<String> = ["index.html", "docs/README.md", "README.md", "css/estilo.css", "sobre.html"].iter().map(|s| s.to_string()).collect();
        let c = citados("Leia index.html e atualize docs/README.md seguindo estilo.css; não mexa em sobre.htmlx.", &arqs);
        assert_eq!(c, vec!["index.html", "docs/README.md", "css/estilo.css"]);
    }

    #[test]
    fn sem_bloco_nao_ha_etapas() {
        let (etapas, limpo) = extrair_etapas("só um plano", &["arquiteto"]);
        assert!(etapas.is_empty());
        assert_eq!(limpo, "só um plano");
    }
}

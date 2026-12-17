//! Roteamento econômico: escolhe agente e modelo sem gastar tokens (heurísticas locais),
//! prefere assinatura/local, ordena por custo estimado e respeita os orçamentos.

use crate::llm;
use crate::secrets;
use crate::types::*;
use serde::Serialize;

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Rota {
    pub provedor_id: String,
    pub provedor_nome: String,
    pub modelo: String,
    pub nivel: Nivel,
    pub via: String,
    pub estimativa_usd: f64,
}

#[derive(Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Plano {
    pub agente_id: String,
    pub agente_nome: String,
    pub nivel: Option<Nivel>,
    pub rotas: Vec<Rota>,
    pub avisos: Vec<String>,
    pub tokens_entrada_estimados: u64,
}

pub struct Gastos {
    pub global: f64,
    pub projeto: f64,
    pub agente: f64,
}

pub fn normalizar(texto: &str) -> String {
    texto
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' => 'a',
            'é' | 'ê' => 'e',
            'í' => 'i',
            'ó' | 'ô' | 'õ' => 'o',
            'ú' | 'ü' => 'u',
            'ç' => 'c',
            o => o,
        })
        .collect()
}

/// Escolhe o agente de uma tarefa "Automática" por palavras-chave. Sem acerto → orquestrador (ou o primeiro ativo).
pub fn escolher_agente<'a>(agentes: &'a [Agente], tarefa: &str) -> Option<&'a Agente> {
    let t = normalizar(tarefa);
    let mut melhor: Option<(&Agente, usize)> = None;
    for a in agentes.iter().filter(|a| a.ativo) {
        let pontos = a
            .palavras_chave
            .iter()
            .map(|p| normalizar(p))
            .filter(|p| !p.trim().is_empty() && t.contains(p.as_str()))
            // Palavra mais longa = mais específica ("readme" pesa mais que "site").
            .map(|p| p.chars().count())
            .sum::<usize>();
        if pontos > 0 && melhor.map_or(true, |(_, m)| pontos > m) {
            melhor = Some((a, pontos));
        }
    }
    melhor
        .map(|(a, _)| a)
        .or_else(|| agentes.iter().find(|a| a.ativo && a.id == "orquestrador"))
        .or_else(|| agentes.iter().find(|a| a.ativo))
}

const SINAIS_PREMIUM: &[&str] = &[
    "arquitetura", "refator", "seguranca", "vulnerab", "complex", "otimiz", "performance", "migrar",
    "concorrencia", "race condition", "do zero", "sistema inteiro", "debug", "investig",
];
const SINAIS_ECONOMICO: &[&str] = &[
    "resum", "tradu", "renomear", "corrigir texto", "ortografia", "lista", "comentario", "readme",
    "formatar", "explicar", "titulo", "legenda",
];

/// Nível da tarefa quando o agente está em "Auto": heurística local, custo zero.
pub fn nivel_da_tarefa(agente: &Agente, tarefa: &str, anexos_chars: usize) -> Nivel {
    if agente.nivel != Nivel::Auto {
        return agente.nivel;
    }
    let t = normalizar(tarefa);
    if SINAIS_PREMIUM.iter().any(|s| t.contains(s)) || anexos_chars > 40_000 {
        Nivel::Premium
    } else if SINAIS_ECONOMICO.iter().any(|s| t.contains(s)) || (tarefa.len() < 160 && anexos_chars < 4_000) {
        Nivel::Economico
    } else {
        Nivel::Padrao
    }
}

pub fn disponivel(p: &Provedor, ajustes: &Ajustes) -> Result<String, String> {
    match p.tipo {
        TipoProvedor::Acp => {
            if crate::acp::instalado(p).is_none() {
                return Err("não instalado".into());
            }
            if !crate::acp::verificado(p) {
                return Err("falta entrar na conta".into());
            }
            Ok("assinatura".into())
        }
        TipoProvedor::Cli => {
            let spec = p.cli.as_ref().ok_or("sem configuração")?;
            if llm::localizar_cli(&spec.comando).is_none() {
                return Err("CLI não instalado".into());
            }
            if !llm::cli_logado(spec) {
                return Err("CLI sem login".into());
            }
            Ok("assinatura".into())
        }
        _ if p.local => {
            if ajustes.usar_local {
                Ok("local".into())
            } else {
                Err("modelos locais desligados".into())
            }
        }
        _ => {
            if !p.precisa_chave || secrets::ler(&p.id, &p.env_chave).is_some() {
                Ok("api".into())
            } else {
                Err("sem chave".into())
            }
        }
    }
}

pub fn estimar(m: &Modelo, tokens_entrada: u64, tokens_saida: u64) -> f64 {
    (tokens_entrada as f64 * m.preco_entrada + tokens_saida as f64 * m.preco_saida) / 1_000_000.0
}

pub fn custo_real(m: &Modelo, r: &llm::Resposta) -> f64 {
    if let Some(c) = r.custo_informado {
        return c;
    }
    (r.tokens_entrada as f64 * m.preco_entrada
        + r.tokens_cache as f64 * m.preco_cache
        + r.tokens_saida as f64 * m.preco_saida)
        / 1_000_000.0
}

fn restante(limite: Option<f64>, gasto: f64) -> f64 {
    match limite {
        Some(l) if l > 0.0 => (l - gasto).max(0.0),
        _ => f64::INFINITY,
    }
}

#[allow(clippy::too_many_arguments)]
pub fn planejar(
    catalogo: &Catalogo,
    ajustes: &Ajustes,
    projeto: &ProjetoRef,
    agente: &Agente,
    nivel: Nivel,
    tokens_entrada: u64,
    gastos: &Gastos,
) -> Plano {
    let mut plano = Plano {
        agente_id: agente.id.clone(),
        agente_nome: agente.nome.clone(),
        nivel: Some(nivel),
        tokens_entrada_estimados: tokens_entrada,
        ..Default::default()
    };
    let saldo = restante(Some(ajustes.orcamento_mensal_usd), gastos.global)
        .min(restante(projeto.orcamento_mensal_usd, gastos.projeto))
        .min(restante(agente.orcamento_mensal_usd, gastos.agente));

    struct Cand {
        rota: Rota,
        ordem: (u8, u8, u64),
    }
    let mut cands: Vec<Cand> = Vec::new();
    let mut sem_saldo = 0;
    for m in catalogo.modelos.iter().filter(|m| m.ativo) {
        let Some(p) = catalogo.provedores.iter().find(|p| p.id == m.provedor) else { continue };
        let preferido = agente.modelos_preferidos.iter().position(|k| *k == m.chave());
        let Ok(via) = disponivel(p, ajustes) else { continue };
        // Modelo local só entra no nível econômico, a não ser que o agente o tenha escolhido.
        if p.local && nivel != Nivel::Economico && preferido.is_none() {
            continue;
        }
        // Sem limite (0): estima como uma resposta longa.
        let teto = if agente.max_tokens_saida == 0 { 16_000 } else { agente.max_tokens_saida };
        let est = estimar(m, tokens_entrada, teto as u64 / 2);
        if est > 0.0 && est > saldo {
            sem_saldo += 1;
            continue;
        }
        let distancia = if m.nivel == nivel {
            0
        } else if m.nivel.rank() > nivel.rank() {
            1 + (m.nivel.rank() - nivel.rank())
        } else {
            3 + (nivel.rank() - m.nivel.rank())
        };
        let gratis = match via.as_str() {
            "assinatura" if ajustes.preferir_assinatura => 0,
            "local" => 1,
            _ => 2,
        };
        let ordem = match preferido {
            Some(i) => (0, i as u8, 0),
            None => (1 + distancia, gratis, (est * 1_000_000.0) as u64),
        };
        cands.push(Cand {
            rota: Rota {
                provedor_id: p.id.clone(),
                provedor_nome: p.nome.clone(),
                modelo: m.modelo.clone(),
                nivel: m.nivel,
                via,
                estimativa_usd: est,
            },
            ordem,
        });
    }
    cands.sort_by_key(|c| c.ordem);
    // A primeira rota é uma IA que o próprio agente escolheu: o nível dela não é surpresa.
    let primeira_preferida = cands.first().is_some_and(|c| c.ordem.0 == 0);
    plano.rotas = cands.into_iter().take(6).map(|c| c.rota).collect();
    if sem_saldo > 0 {
        plano.avisos.push(format!(
            "{sem_saldo} modelo(s) pago(s) fora por orçamento (saldo do mês: US$ {:.2}).",
            if saldo.is_finite() { saldo } else { 0.0 }
        ));
    }
    if plano.rotas.is_empty() {
        plano.avisos.push(
            "Nenhuma IA disponível: entre numa conta (Claude Code, Codex, Gemini CLI), salve uma chave de API ou abra o Ollama.".into(),
        );
    } else if plano.rotas[0].nivel != nivel && !primeira_preferida {
        plano.avisos.push("Nenhum modelo do nível pedido está disponível; usando o mais próximo.".into());
    }
    plano
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::presets;

    #[test]
    fn escolhe_agente_por_palavra_chave() {
        let agentes = presets::agentes_do_modelo("web");
        assert_eq!(escolher_agente(&agentes, "Crie a tela de login com botão").unwrap().id, "frontend");
        assert_eq!(escolher_agente(&agentes, "nova rota de API para pedidos").unwrap().id, "backend");
        assert_eq!(escolher_agente(&agentes, "bom dia").unwrap().id, "orquestrador");
        assert_eq!(escolher_agente(&agentes, "Escreva um README.md curto para este site").unwrap().id, "documentador");
    }

    #[test]
    fn nivel_auto_por_heuristica() {
        let mut a = presets::agente_preset("backend").unwrap();
        a.nivel = Nivel::Auto;
        assert_eq!(nivel_da_tarefa(&a, "resuma o README", 0), Nivel::Economico);
        assert_eq!(nivel_da_tarefa(&a, "refatorar a arquitetura de autenticação inteira do sistema e revisar segurança", 0), Nivel::Premium);
    }

    #[test]
    fn orcamento_tira_modelos_pagos() {
        let mut cat = presets::catalogo_padrao();
        // Só Ollama (grátis) e OpenAI (pago, sem chave → indisponível): sobra o local.
        cat.modelos.retain(|m| m.provedor == "ollama");
        let ajustes = Ajustes::default();
        let proj = ProjetoRef { id: "p".into(), nome: "p".into(), caminho: ".".into(), modelo_projeto: "web".into(), criado_em: String::new(), orcamento_mensal_usd: None, comando_teste: None };
        let a = presets::agente_preset("revisor").unwrap();
        let g = Gastos { global: 999.0, projeto: 0.0, agente: 0.0 };
        let plano = planejar(&cat, &ajustes, &proj, &a, Nivel::Economico, 1000, &g);
        assert!(!plano.rotas.is_empty());
        assert!(plano.rotas.iter().all(|r| r.via == "local"));
    }
}

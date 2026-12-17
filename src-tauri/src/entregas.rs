//! Entregas: grava os arquivos produzidos no projeto (com backup), escreve o relatório da tarefa,
//! registra custo/tokens em `entregas.jsonl` e, se ligado, atualiza a nota do projeto no Obsidian.

use crate::project::{self, PASTA_INTERNA};
use crate::store;
use crate::types::*;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

pub struct ArquivoGerado {
    pub caminho: String,
    pub conteudo: String,
}

const ABRE: &str = "<<<ARQUIVO";
const FECHA: &str = ">>>ARQUIVO";

/// Extrai os blocos `<<<ARQUIVO caminho … >>>ARQUIVO`. Devolve os arquivos e o texto sem eles.
pub fn extrair_arquivos(texto: &str) -> (Vec<ArquivoGerado>, String) {
    let mut arquivos = Vec::new();
    let mut resto = String::new();
    let mut linhas = texto.lines();
    while let Some(linha) = linhas.next() {
        let l = linha.trim_start();
        if let Some(caminho) = l.strip_prefix(ABRE) {
            let caminho = caminho.trim().trim_matches('`').to_string();
            let mut conteudo = Vec::new();
            let mut fechou = false;
            for l2 in linhas.by_ref() {
                if l2.trim() == FECHA {
                    fechou = true;
                    break;
                }
                conteudo.push(l2);
            }
            let mut c = conteudo.join("\n");
            // Alguns modelos embrulham o conteúdo numa cerca de código: remove só ela.
            if c.trim_start().starts_with("```") && c.trim_end().ends_with("```") {
                let sem = c.trim();
                let primeira = sem.find('\n').map(|i| i + 1).unwrap_or(sem.len());
                c = sem[primeira..sem.len() - 3].trim_end_matches('\n').to_string();
            }
            if !c.ends_with('\n') {
                c.push('\n');
            }
            if fechou && !caminho.is_empty() {
                arquivos.push(ArquivoGerado { caminho, conteudo: c });
                resto.push_str(&format!("[arquivo entregue: {}]\n", arquivos.last().unwrap().caminho));
            } else {
                resto.push_str(&format!("[bloco de arquivo incompleto ignorado: {caminho}]\n"));
            }
        } else {
            resto.push_str(linha);
            resto.push('\n');
        }
    }
    (arquivos, resto)
}

pub fn extrair_resumo(texto: &str) -> String {
    let idx = texto.rfind("## Resumo").or_else(|| texto.rfind("## resumo"));
    let bruto = match idx {
        Some(i) => texto[i + 9..].trim(),
        None => texto.trim(),
    };
    bruto.lines().filter(|l| !l.trim().is_empty()).take(5).collect::<Vec<_>>().join(" ").chars().take(600).collect()
}

/// Grava os arquivos dentro do projeto. Um arquivo existente vai antes para `.agentes-hub/backup/<ts>/`.
pub fn gravar_arquivos(
    projeto: &ProjetoRef,
    agente: &Agente,
    arquivos: &[ArquivoGerado],
) -> (Vec<String>, Vec<String>) {
    let mut gravados = Vec::new();
    let mut erros = Vec::new();
    let ts = store::timestamp_compact();
    for a in arquivos {
        let rel = if agente.pasta_saida.trim().is_empty() || a.caminho.starts_with(agente.pasta_saida.trim()) {
            a.caminho.clone()
        } else {
            format!("{}/{}", agente.pasta_saida.trim().trim_end_matches('/'), a.caminho)
        };
        let destino = match project::caminho_seguro(projeto, &rel) {
            Ok(d) => d,
            Err(e) => {
                erros.push(e);
                continue;
            }
        };
        if destino.exists() {
            let bak = project::interna(projeto).join("backup").join(&ts).join(&rel);
            if let Some(dir) = bak.parent() {
                let _ = fs::create_dir_all(dir);
            }
            let _ = fs::copy(&destino, &bak);
        }
        match store::write_atomic(&destino, a.conteudo.as_bytes()) {
            Ok(()) => gravados.push(rel.replace('\\', "/")),
            Err(e) => erros.push(e),
        }
    }
    (gravados, erros)
}

#[allow(clippy::too_many_arguments)]
pub fn escrever_relatorio(
    projeto: &ProjetoRef,
    e: &Entrega,
    resposta_sem_arquivos: &str,
    erros: &[String],
) -> Result<PathBuf, String> {
    let nome = format!("{}_{}.md", store::timestamp_compact(), store::slug(&e.agente_id));
    let caminho = project::pasta_relatorios(projeto).join(nome);
    let mut t = String::new();
    t.push_str(&format!("# Entrega — {}\n\n", e.agente_nome));
    t.push_str(&format!("- **Data:** {}\n- **Projeto:** {}\n", e.data, projeto.nome));
    t.push_str(&format!("- **IA:** {} / {} ({})\n", e.provedor, e.modelo, e.via));
    t.push_str(&format!(
        "- **Tokens:** entrada {} · cache {} · saída {}\n- **Custo:** US$ {:.4}\n- **Status:** {}\n",
        e.tokens_entrada, e.tokens_cache, e.tokens_saida, e.custo_usd, e.status
    ));
    if e.tentativas.len() > 1 {
        t.push_str(&format!("- **Tentativas:** {}\n", e.tentativas.join(" → ")));
    }
    t.push_str("\n## Tarefa\n\n");
    t.push_str(&e.tarefa);
    t.push_str("\n\n## Arquivos entregues\n\n");
    if e.arquivos.is_empty() {
        t.push_str("Nenhum.\n");
    } else {
        for a in &e.arquivos {
            t.push_str(&format!("- `{a}`\n"));
        }
    }
    if !erros.is_empty() {
        t.push_str("\n## Problemas\n\n");
        for er in erros {
            t.push_str(&format!("- {er}\n"));
        }
    }
    t.push_str("\n## Resposta\n\n");
    t.push_str(resposta_sem_arquivos.trim());
    t.push('\n');
    store::write_atomic(&caminho, t.as_bytes())?;
    Ok(caminho)
}

pub fn registrar(projeto: &ProjetoRef, e: &Entrega) -> Result<(), String> {
    let caminho = project::arquivo_entregas(projeto);
    if let Some(dir) = caminho.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let mut f = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&caminho)
        .map_err(|e| format!("Não foi possível abrir o registro de entregas: {e}"))?;
    let linha = serde_json::to_string(e).map_err(|e| e.to_string())?;
    writeln!(f, "{linha}").map_err(|e| e.to_string())
}

/// Grava o resultado do teste na linha da entrega (reescreve o registro).
pub fn anotar_teste(projeto: &ProjetoRef, entrega_id: &str, teste: &crate::teste::ResultadoTeste) -> Result<(), String> {
    let caminho = project::arquivo_entregas(projeto);
    let texto = fs::read_to_string(&caminho).map_err(|e| e.to_string())?;
    let mut saida = String::with_capacity(texto.len() + 512);
    for l in texto.lines() {
        match serde_json::from_str::<Entrega>(l) {
            Ok(mut e) if e.id == entrega_id => {
                e.teste = Some(teste.clone());
                saida.push_str(&serde_json::to_string(&e).map_err(|e| e.to_string())?);
            }
            _ => saida.push_str(l),
        }
        saida.push('\n');
    }
    store::write_atomic(&caminho, saida.as_bytes())
}

pub fn listar(projeto: &ProjetoRef) -> Vec<Entrega> {
    let Ok(texto) = fs::read_to_string(project::arquivo_entregas(projeto)) else { return Vec::new() };
    let mut v: Vec<Entrega> = texto.lines().filter_map(|l| serde_json::from_str(l).ok()).collect();
    v.reverse();
    v
}

pub fn gasto_mes(projeto: &ProjetoRef, agente: Option<&str>) -> f64 {
    let mes = store::current_month();
    listar(projeto)
        .iter()
        .filter(|e| e.mes == mes && agente.map_or(true, |a| e.agente_id == a))
        .map(|e| e.custo_usd)
        .sum()
}

/// Acrescenta a entrega à nota do projeto na pasta do Obsidian (cria a nota se faltar).
pub fn anotar_obsidian(pasta: &str, projeto: &ProjetoRef, e: &Entrega) -> Result<(), String> {
    let dir = Path::new(pasta);
    if !dir.is_dir() {
        return Err(format!("Pasta do Obsidian não encontrada: {pasta}"));
    }
    let nota = dir.join(format!("{}.md", store::slug(&projeto.nome)));
    let mut texto = fs::read_to_string(&nota).unwrap_or_else(|_| {
        format!("# {}\n\n- **Caminho:** `{}`\n\n## Entregas (Agentes Hub)\n", projeto.nome, projeto.caminho)
    });
    if !texto.contains("## Entregas (Agentes Hub)") {
        texto.push_str("\n## Entregas (Agentes Hub)\n");
    }
    let arquivos = if e.arquivos.is_empty() { "—".to_string() } else { e.arquivos.join(", ") };
    texto.push_str(&format!(
        "\n### {} — {}\n- IA: {}/{} · US$ {:.4}\n- Arquivos: {}\n- {}\n- Relatório: `{}`\n",
        &e.data[..16.min(e.data.len())].replace('T', " "),
        e.agente_nome,
        e.provedor,
        e.modelo,
        e.custo_usd,
        arquivos,
        e.resumo,
        Path::new(&projeto.caminho).join(PASTA_INTERNA).join("relatorios").join(&e.relatorio).display()
    ));
    store::write_atomic(&nota, texto.as_bytes())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn extrai_blocos_e_tira_cerca_de_codigo() {
        let t = "Oi\n<<<ARQUIVO src/a.ts\n```ts\nconst a = 1;\n```\n>>>ARQUIVO\n## Resumo\nFeito.";
        let (arqs, resto) = extrair_arquivos(t);
        assert_eq!(arqs.len(), 1);
        assert_eq!(arqs[0].caminho, "src/a.ts");
        assert_eq!(arqs[0].conteudo, "const a = 1;\n");
        assert!(resto.contains("[arquivo entregue: src/a.ts]"));
        assert_eq!(extrair_resumo(&resto), "Feito.");
    }

    #[test]
    fn bloco_sem_fechamento_e_ignorado() {
        let (arqs, resto) = extrair_arquivos("<<<ARQUIVO x.txt\nmeio");
        assert!(arqs.is_empty());
        assert!(resto.contains("incompleto"));
    }
}

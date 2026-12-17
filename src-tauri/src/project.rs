//! Projetos: cada projeto é uma pasta com `.agentes-hub/` contendo os agentes (editáveis),
//! o contexto do projeto, a memória curta de cada agente, os relatórios e o registro de entregas.

use crate::presets;
use crate::store::{self, load_json, save_json};
use crate::types::*;
use std::fs;
use std::path::{Component, Path, PathBuf};

pub const PASTA_INTERNA: &str = ".agentes-hub";
const LIMITE_MEMORIA: usize = 4000;

pub fn interna(projeto: &ProjetoRef) -> PathBuf {
    Path::new(&projeto.caminho).join(PASTA_INTERNA)
}

fn arquivo_agentes(projeto: &ProjetoRef) -> PathBuf {
    interna(projeto).join("agentes.json")
}

pub fn arquivo_contexto(projeto: &ProjetoRef) -> PathBuf {
    interna(projeto).join("contexto.md")
}

pub fn arquivo_entregas(projeto: &ProjetoRef) -> PathBuf {
    interna(projeto).join("entregas.jsonl")
}

pub fn pasta_relatorios(projeto: &ProjetoRef) -> PathBuf {
    interna(projeto).join("relatorios")
}

fn arquivo_memoria(projeto: &ProjetoRef, agente_id: &str) -> PathBuf {
    interna(projeto).join("memoria").join(format!("{}.md", store::slug(agente_id)))
}

/// Inicializa a pasta do projeto. Se já houver `.agentes-hub/agentes.json`, mantém os agentes existentes.
pub fn inicializar(projeto: &ProjetoRef, contexto_inicial: &str) -> Result<(), String> {
    let raiz = Path::new(&projeto.caminho);
    fs::create_dir_all(raiz).map_err(|e| format!("Não foi possível criar a pasta do projeto: {e}"))?;
    fs::create_dir_all(pasta_relatorios(projeto)).map_err(|e| e.to_string())?;
    if !arquivo_agentes(projeto).exists() {
        save_json(&arquivo_agentes(projeto), &presets::agentes_do_modelo(&projeto.modelo_projeto))?;
    }
    if !arquivo_contexto(projeto).exists() {
        let texto = if contexto_inicial.trim().is_empty() {
            format!(
                "# {}\n\nDescreva aqui o objetivo do projeto, a stack e as regras que todos os agentes devem seguir.\nEste arquivo é enviado em toda tarefa: mantenha-o curto.\n",
                projeto.nome
            )
        } else {
            format!("# {}\n\n{}\n", projeto.nome, contexto_inicial.trim())
        };
        store::write_atomic(&arquivo_contexto(projeto), texto.as_bytes())?;
    }
    let ignore = interna(projeto).join(".gitignore");
    if !ignore.exists() {
        let _ = store::write_atomic(&ignore, b"backup/\nmemoria/\n");
    }
    Ok(())
}

pub fn carregar_agentes(projeto: &ProjetoRef) -> Result<Vec<Agente>, String> {
    match load_json::<Vec<Agente>>(&arquivo_agentes(projeto))? {
        Some(lista) => Ok(lista),
        None => {
            let lista = presets::agentes_do_modelo(&projeto.modelo_projeto);
            save_json(&arquivo_agentes(projeto), &lista)?;
            Ok(lista)
        }
    }
}

pub fn salvar_agentes(projeto: &ProjetoRef, agentes: &[Agente]) -> Result<(), String> {
    save_json(&arquivo_agentes(projeto), &agentes)
}

pub fn ler_contexto(projeto: &ProjetoRef) -> String {
    fs::read_to_string(arquivo_contexto(projeto)).unwrap_or_default()
}

pub fn ler_memoria(projeto: &ProjetoRef, agente_id: &str) -> String {
    fs::read_to_string(arquivo_memoria(projeto, agente_id)).unwrap_or_default()
}

/// Acrescenta o resumo de uma entrega à memória curta do agente, mantendo só o final.
pub fn anotar_memoria(projeto: &ProjetoRef, agente_id: &str, linha: &str) -> Result<(), String> {
    let mut texto = ler_memoria(projeto, agente_id);
    texto.push_str(linha.trim());
    texto.push('\n');
    if texto.len() > LIMITE_MEMORIA {
        let corte = texto.len() - LIMITE_MEMORIA;
        let inicio = texto[corte..].find('\n').map(|i| corte + i + 1).unwrap_or(corte);
        texto = texto[inicio..].to_string();
    }
    store::write_atomic(&arquivo_memoria(projeto, agente_id), texto.as_bytes())
}

/// Resolve um caminho relativo garantindo que ele fique dentro do projeto.
pub fn caminho_seguro(projeto: &ProjetoRef, relativo: &str) -> Result<PathBuf, String> {
    let rel = relativo.trim().replace('\\', "/");
    let rel = rel.trim_start_matches("./");
    if rel.is_empty() {
        return Err("Caminho vazio.".into());
    }
    let p = Path::new(rel);
    if p.is_absolute() || rel.contains(':') {
        return Err(format!("Caminho absoluto recusado: {relativo}"));
    }
    for c in p.components() {
        match c {
            Component::Normal(_) => {}
            _ => return Err(format!("Caminho fora do projeto recusado: {relativo}")),
        }
    }
    if rel.starts_with(PASTA_INTERNA) || rel.starts_with(".git/") || rel == ".git" {
        return Err(format!("Pasta protegida: {relativo}"));
    }
    Ok(Path::new(&projeto.caminho).join(p))
}

const IGNORADAS: &[&str] = &[
    ".git", "node_modules", "target", "dist", "build", ".next", ".venv", "venv", "__pycache__",
    PASTA_INTERNA, ".idea", ".vscode", "coverage", ".gradle", "Pods",
];

/// Lista arquivos do projeto (relativos), ignorando pastas pesadas. Usado para anexar contexto.
pub fn listar_arquivos(projeto: &ProjetoRef, limite: usize) -> Vec<String> {
    let raiz = PathBuf::from(&projeto.caminho);
    let mut saida = Vec::new();
    let mut pilha = vec![raiz.clone()];
    while let Some(dir) = pilha.pop() {
        let Ok(entradas) = fs::read_dir(&dir) else { continue };
        let mut entradas: Vec<_> = entradas.flatten().collect();
        entradas.sort_by_key(|e| e.file_name());
        for e in entradas {
            let nome = e.file_name().to_string_lossy().to_string();
            let caminho = e.path();
            if caminho.is_dir() {
                if !IGNORADAS.contains(&nome.as_str()) {
                    pilha.push(caminho);
                }
            } else if let Ok(rel) = caminho.strip_prefix(&raiz) {
                saida.push(rel.to_string_lossy().replace('\\', "/"));
                if saida.len() >= limite {
                    return saida;
                }
            }
        }
    }
    saida.sort();
    saida
}

/// Árvore compacta para dar noção do projeto ao modelo sem mandar conteúdo.
pub fn arvore_compacta(projeto: &ProjetoRef, max_chars: usize) -> String {
    let mut texto = String::new();
    for f in listar_arquivos(projeto, 400) {
        if texto.len() + f.len() + 1 > max_chars {
            texto.push_str("…\n");
            break;
        }
        texto.push_str(&f);
        texto.push('\n');
    }
    texto
}

#[cfg(test)]
mod testes {
    use super::*;

    fn p() -> ProjetoRef {
        ProjetoRef {
            id: "x".into(),
            nome: "x".into(),
            caminho: "C:/proj".into(),
            modelo_projeto: "web".into(),
            criado_em: String::new(),
            orcamento_mensal_usd: None,
            comando_teste: None,
        }
    }

    #[test]
    fn recusa_caminhos_fora_do_projeto() {
        for ruim in ["../fora.txt", "C:/Windows/x.txt", "/etc/passwd", "a/../../b", ".agentes-hub/agentes.json", ".git/config", ""] {
            assert!(caminho_seguro(&p(), ruim).is_err(), "{ruim} deveria ser recusado");
        }
        assert!(caminho_seguro(&p(), "src/main.rs").is_ok());
        assert!(caminho_seguro(&p(), "./docs\\guia.md").is_ok());
    }
}

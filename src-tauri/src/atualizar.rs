//! Atualizações pelas Releases do GitHub: compara a versão do app com a última Release
//! e baixa o instalador oficial dela.

use serde::Serialize;
use serde_json::Value;
use std::time::Duration;

const REPO: &str = "daniellanunes/agentes-hub";

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct NovaVersao {
    pub versao: String,
    pub notas: String,
    pub pagina: String,
    pub instalador: Option<String>,
    pub tamanho: u64,
    pub publicada: String,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Verificacao {
    pub atual: String,
    pub nova: Option<NovaVersao>,
}

pub fn versao_atual() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

fn cliente(tempo: u64) -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(tempo))
        // O GitHub recusa pedidos sem User-Agent.
        .user_agent(concat!("agentes-hub/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|e| e.to_string())
}

/// "v0.0.10" -> [0, 0, 10]; partes que não são número viram 0.
fn numeros(v: &str) -> Vec<u64> {
    v.trim().trim_start_matches(['v', 'V']).split(['.', '-', '+']).take(3).map(|p| p.parse().unwrap_or(0)).collect()
}

pub fn mais_nova(remota: &str, local: &str) -> bool {
    let (mut a, mut b) = (numeros(remota), numeros(local));
    a.resize(3, 0);
    b.resize(3, 0);
    a > b
}

pub async fn verificar() -> Result<Verificacao, String> {
    verificar_desde(versao_atual()).await
}

async fn verificar_desde(atual: &str) -> Result<Verificacao, String> {
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let resp = cliente(20)?
        .get(&url)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|_| "Sem conexão com o GitHub. Tente de novo mais tarde.".to_string())?;
    if !resp.status().is_success() {
        // Sem login, a API do GitHub aceita 60 consultas por hora por IP: usa a página pública.
        return verificar_pela_pagina(atual).await;
    }
    let v: Value = resp.json().await.map_err(|e| e.to_string())?;
    let tag = v["tag_name"].as_str().unwrap_or_default().to_string();
    let atual = atual.to_string();
    if tag.is_empty() || !mais_nova(&tag, &atual) {
        return Ok(Verificacao { atual, nova: None });
    }
    let instalador = v["assets"].as_array().into_iter().flatten().find(|a| {
        a["name"].as_str().is_some_and(|n| n.ends_with("-setup.exe") && n.contains("x64"))
    });
    Ok(Verificacao {
        atual,
        nova: Some(NovaVersao {
            versao: tag.trim_start_matches(['v', 'V']).to_string(),
            notas: v["body"].as_str().unwrap_or_default().to_string(),
            pagina: v["html_url"].as_str().unwrap_or_default().to_string(),
            instalador: instalador.and_then(|a| a["browser_download_url"].as_str()).map(String::from),
            tamanho: instalador.and_then(|a| a["size"].as_u64()).unwrap_or(0),
            publicada: v["published_at"].as_str().unwrap_or_default().to_string(),
        }),
    })
}

/// Plano B: "releases/latest" redireciona para a página da última versão; o instalador
/// segue o nome padrão dos arquivos publicados.
async fn verificar_pela_pagina(atual: &str) -> Result<Verificacao, String> {
    let resp = cliente(20)?
        .get(format!("https://github.com/{REPO}/releases/latest"))
        .send()
        .await
        .map_err(|_| "Sem conexão com o GitHub. Tente de novo mais tarde.".to_string())?;
    let pagina = resp.url().to_string();
    let tag = pagina.rsplit_once("/releases/tag/").map(|(_, t)| t.trim_end_matches('/').to_string()).unwrap_or_default();
    let atual = atual.to_string();
    if tag.is_empty() {
        return Err("Não consegui ver a última versão no GitHub. Tente de novo mais tarde.".into());
    }
    if !mais_nova(&tag, &atual) {
        return Ok(Verificacao { atual, nova: None });
    }
    let versao = tag.trim_start_matches(['v', 'V']).to_string();
    Ok(Verificacao {
        atual,
        nova: Some(NovaVersao {
            instalador: Some(format!("https://github.com/{REPO}/releases/download/{tag}/Agentes-Hub_{versao}_x64-setup.exe")),
            versao,
            notas: String::new(),
            pagina,
            tamanho: 0,
            publicada: String::new(),
        }),
    })
}

/// Baixa o instalador da Release e o abre. Só aceita arquivos das Releases deste repositório.
pub async fn baixar_e_abrir(url: &str) -> Result<(), String> {
    let arquivo = baixar(url).await?;
    std::process::Command::new(&arquivo)
        .spawn()
        .map_err(|e| format!("Não consegui abrir o instalador: {e}"))?;
    Ok(())
}

async fn baixar(url: &str) -> Result<std::path::PathBuf, String> {
    let prefixo = format!("https://github.com/{REPO}/releases/download/");
    if !url.starts_with(&prefixo) || !url.ends_with("-setup.exe") {
        return Err("Endereço de atualização inválido.".into());
    }
    let resp = cliente(600)?.get(url).send().await.map_err(|e| format!("Não consegui baixar a atualização: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("O download da atualização falhou ({}).", resp.status()));
    }
    let bytes = resp.bytes().await.map_err(|e| format!("O download da atualização foi interrompido: {e}"))?;
    if bytes.len() < 1_000_000 || !bytes.starts_with(b"MZ") {
        return Err("O arquivo baixado não parece um instalador. Baixe pela página da versão.".into());
    }
    let nome = url.rsplit('/').next().unwrap_or("Agentes-Hub-setup.exe");
    let pasta = std::env::temp_dir().join("agentes-hub-atualizacao");
    std::fs::create_dir_all(&pasta).map_err(|e| e.to_string())?;
    let arquivo = pasta.join(nome);
    std::fs::write(&arquivo, &bytes).map_err(|e| format!("Não consegui salvar o instalador: {e}"))?;
    Ok(arquivo)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn compara_versoes() {
        assert!(mais_nova("v0.0.3", "0.0.2"));
        assert!(mais_nova("0.1.0", "0.0.9"));
        assert!(mais_nova("v0.0.10", "0.0.9"));
        assert!(!mais_nova("v0.0.2", "0.0.2"));
        assert!(!mais_nova("v0.0.1", "0.0.2"));
    }

    #[tokio::test]
    #[ignore]
    async fn e2e_verificar() {
        let v = verificar().await.unwrap();
        println!("atual={} nova={:?}", v.atual, v.nova.map(|n| (n.versao, n.instalador, n.tamanho)));
        // Como se fosse a 0.0.1: deve achar a última versão e um instalador que existe.
        for v in [verificar_desde("0.0.1").await.unwrap(), verificar_pela_pagina("0.0.1").await.unwrap()] {
            let n = v.nova.expect("deveria achar versão nova");
            let url = n.instalador.clone().expect("instalador");
            let st = cliente(30).unwrap().head(&url).send().await.unwrap().status();
            println!("desde 0.0.1: nova={} instalador={url} -> HTTP {st}", n.versao);
        }
        // Download de verdade (sem abrir) e recusa de endereços de fora.
        let url = format!("https://github.com/{REPO}/releases/download/v0.0.2/Agentes-Hub_0.0.2_x64-setup.exe");
        let arq = baixar(&url).await.unwrap();
        println!("baixado: {} ({} bytes)", arq.display(), std::fs::metadata(&arq).unwrap().len());
        let _ = std::fs::remove_file(&arq);
        println!("fora do repositório: {:?}", baixar("https://example.com/x-setup.exe").await.err());
    }
}

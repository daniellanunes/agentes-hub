//! Armazenamento em disco: escrita atômica (arquivo .tmp + rename) e cópia .bak.
//! Um JSON corrompido nunca é sobrescrito pelo padrão: vai para `*.corrompido-<ts>.json`.

use serde::{de::DeserializeOwned, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub fn data_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("agentes-hub")
}

pub fn home_dir() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("Não foi possível criar {}: {e}", dir.display()))?;
    }
    if path.exists() {
        let bak = path.with_extension(format!(
            "{}.bak",
            path.extension().and_then(|e| e.to_str()).unwrap_or("dat")
        ));
        let _ = fs::copy(path, bak);
    }
    let tmp = path.with_extension(format!("tmp-{}", random_id()));
    fs::write(&tmp, bytes).map_err(|e| format!("Não foi possível gravar {}: {e}", tmp.display()))?;
    fs::rename(&tmp, path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        format!("Não foi possível gravar {}: {e}", path.display())
    })
}

pub fn save_json<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    let text = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    write_atomic(path, text.as_bytes())
}

/// Lê um JSON. Arquivo ausente → `Ok(None)`. Arquivo ilegível → é renomeado e o erro volta,
/// para o chamador decidir (nunca perde dados em silêncio).
pub fn load_json<T: DeserializeOwned>(path: &Path) -> Result<Option<T>, String> {
    let text = match fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("Não foi possível ler {}: {e}", path.display())),
    };
    match serde_json::from_str(&text) {
        Ok(v) => Ok(Some(v)),
        Err(e) => {
            let moved = path.with_extension(format!("corrompido-{}.json", timestamp_compact()));
            let _ = fs::rename(path, &moved);
            Err(format!(
                "{} estava inválido ({e}) e foi guardado em {}",
                path.display(),
                moved.display()
            ))
        }
    }
}

pub fn random_id() -> String {
    let mut buf = [0u8; 8];
    getrandom::getrandom(&mut buf).expect("RNG do sistema indisponível");
    buf.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn timestamp_compact() -> String {
    chrono::Local::now().format("%Y%m%d-%H%M%S").to_string()
}

pub fn now_iso() -> String {
    chrono::Local::now().to_rfc3339()
}

pub fn current_month() -> String {
    chrono::Local::now().format("%Y-%m").to_string()
}

/// Nome seguro para arquivo (sem separadores nem caracteres especiais).
pub fn slug(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        let c = match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'ê' | 'è' => 'e',
            'í' | 'ì' => 'i',
            'ó' | 'ô' | 'õ' | 'ò' => 'o',
            'ú' | 'ü' | 'ù' => 'u',
            'ç' => 'c',
            other => other,
        };
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    let trimmed = out.trim_matches('-').to_string();
    if trimmed.is_empty() { "item".into() } else { trimmed.chars().take(48).collect() }
}

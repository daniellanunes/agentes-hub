//! Chaves de API no cofre do sistema (Gerenciador de Credenciais do Windows).
//! Nunca são gravadas em JSON nem devolvidas para a interface.

const SERVICO: &str = "agentes-hub";

fn entrada(provedor: &str) -> Result<keyring::Entry, String> {
    keyring::Entry::new(SERVICO, provedor).map_err(|e| format!("Cofre indisponível: {e}"))
}

pub fn salvar(provedor: &str, chave: &str) -> Result<(), String> {
    let chave = chave.trim();
    if chave.is_empty() {
        return Err("A chave está vazia.".into());
    }
    entrada(provedor)?
        .set_password(chave)
        .map_err(|e| format!("Não foi possível salvar a chave: {e}"))
}

pub fn apagar(provedor: &str) -> Result<(), String> {
    match entrada(provedor)?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(format!("Não foi possível apagar a chave: {e}")),
    }
}

/// Chave salva no cofre; se não houver, a variável de ambiente indicada.
pub fn ler(provedor: &str, env: &str) -> Option<String> {
    if let Ok(e) = entrada(provedor) {
        if let Ok(k) = e.get_password() {
            if !k.trim().is_empty() {
                return Some(k);
            }
        }
    }
    if !env.is_empty() {
        if let Ok(k) = std::env::var(env) {
            if !k.trim().is_empty() {
                return Some(k);
            }
        }
    }
    None
}

/// Esconde a chave numa mensagem de erro, caso um provedor a ecoe.
pub fn mascarar(texto: &str, chave: &str) -> String {
    if chave.len() < 8 {
        return texto.to_string();
    }
    texto.replace(chave, "••••")
}

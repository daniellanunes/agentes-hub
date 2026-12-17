//! Instala os CLIs das IAs com os instaladores oficiais, numa janela do PowerShell que o usuário vê.

use crate::llm;
use crate::types::Provedor;

/// Como instalar cada CLI: (script do PowerShell, precisa do npm).
fn receita(comando: &str) -> Option<(&'static str, bool)> {
    Some(match comando {
        "claude" => ("irm https://claude.ai/install.ps1 | iex", false),
        "agy" => ("irm https://antigravity.google/cli/install.ps1 | iex", false),
        "opencode" => ("npm install -g opencode-ai", true),
        "codex" => ("npm install -g @openai/codex", true),
        _ => return None,
    })
}

/// O comando que o botão "Instalar" roda, para mostrar ao usuário antes.
pub fn comando_instalacao(p: &Provedor) -> Option<String> {
    let spec = p.cli.as_ref()?;
    receita(&spec.comando).map(|(s, _)| s.to_string())
}

/// Abre o PowerShell rodando o instalador oficial. A janela fica aberta para o usuário ver o resultado.
pub fn abrir_instalacao(p: &Provedor) -> Result<(), String> {
    let spec = p.cli.as_ref().ok_or("Esta IA não usa programa: conecte com a chave de API.")?;
    let (script, precisa_npm) = receita(&spec.comando).ok_or("Não sei instalar este programa automaticamente.")?;
    if precisa_npm && llm::localizar_cli("npm").is_none() {
        return Err("Para instalar este programa é preciso o Node.js. Baixe em nodejs.org, instale e tente de novo.".into());
    }
    let completo = format!(
        "Write-Host '> {}'; {}; Write-Host ''; Write-Host 'Terminou. Volte ao Agentes Hub e clique em Entrar na conta. Pode fechar esta janela.' -ForegroundColor Green",
        script.replace('\'', "''"),
        script
    );
    abrir_powershell(&p.nome, &completo)
}

/// Abre o PowerShell numa janela própria rodando o script; a janela fica aberta no fim.
pub fn abrir_powershell(nome: &str, script: &str) -> Result<(), String> {
    let completo = format!(
        "$Host.UI.RawUI.WindowTitle = 'Instalando {n}'; Write-Host 'Instalando {n} com o instalador oficial...' -ForegroundColor Cyan; {script}",
        n = nome.replace('\'', "''")
    );
    let mut cmd = std::process::Command::new("powershell");
    crate::llm::limpar_ambiente(&mut cmd);
    cmd.args(["-NoLogo", "-NoExit", "-ExecutionPolicy", "Bypass", "-Command", &completo]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;
        cmd.creation_flags(CREATE_NEW_CONSOLE);
    }
    cmd.spawn().map_err(|e| format!("Não consegui abrir o PowerShell: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn toda_conta_tem_instalador() {
        for c in ["claude", "agy", "opencode", "codex"] {
            assert!(receita(c).is_some(), "{c}");
        }
        assert!(receita("gemini").is_none());
    }
}

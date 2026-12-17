//! Tipos compartilhados entre back-end e interface (serializados em camelCase).

use serde::{Deserialize, Serialize};

/// Nível de custo/capacidade de um modelo ou de um agente.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum Nivel {
    Economico,
    Padrao,
    Premium,
    /// Só para agentes: o nível é escolhido por tarefa (heurística local, sem custo).
    Auto,
}

impl Nivel {
    pub fn rank(self) -> u8 {
        match self {
            Nivel::Economico => 0,
            Nivel::Padrao | Nivel::Auto => 1,
            Nivel::Premium => 2,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Agente {
    pub id: String,
    pub nome: String,
    pub papel: String,
    #[serde(default)]
    pub descricao: String,
    pub prompt_sistema: String,
    pub nivel: Nivel,
    /// Chaves "provedor/modelo" na ordem de preferência. Vazio = roteamento automático.
    #[serde(default)]
    pub modelos_preferidos: Vec<String>,
    /// Usadas para escolher o agente quando a tarefa vai para "Automático".
    #[serde(default)]
    pub palavras_chave: Vec<String>,
    #[serde(default = "sim")]
    pub pode_escrever_arquivos: bool,
    /// Pasta (relativa ao projeto) onde as entregas deste agente são gravadas. Vazio = raiz.
    #[serde(default)]
    pub pasta_saida: String,
    #[serde(default)]
    pub orcamento_mensal_usd: Option<f64>,
    #[serde(default = "max_saida_padrao")]
    pub max_tokens_saida: u32,
    #[serde(default = "sim")]
    pub ativo: bool,
    /// Id do agente pré-configurado de origem (para "restaurar padrão").
    #[serde(default)]
    pub preset: Option<String>,
    /// Esforço de raciocínio (low, medium, high, xhigh, max). Vazio = padrão da IA.
    #[serde(default)]
    pub esforco: Option<String>,
}

fn sim() -> bool {
    true
}
fn max_saida_padrao() -> u32 {
    4096
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ProjetoRef {
    pub id: String,
    pub nome: String,
    pub caminho: String,
    pub modelo_projeto: String,
    pub criado_em: String,
    #[serde(default)]
    pub orcamento_mensal_usd: Option<f64>,
    /// Comando que o Hub roda na pasta do projeto depois que um agente grava arquivos.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comando_teste: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Ajustes {
    /// Usar primeiro contas já pagas (CLI logado: Claude Code, Codex, Gemini CLI).
    #[serde(default = "sim")]
    pub preferir_assinatura: bool,
    /// Permitir modelos locais (Ollama) para tarefas econômicas.
    #[serde(default = "sim")]
    pub usar_local: bool,
    /// Limite de gasto global por mês (USD). 0 = sem limite.
    #[serde(default = "orcamento_padrao")]
    pub orcamento_mensal_usd: f64,
    /// Teto de caracteres de contexto (arquivos anexados + árvore) por tarefa.
    #[serde(default = "contexto_padrao")]
    pub max_contexto_chars: usize,
    #[serde(default)]
    pub obsidian_ativo: bool,
    /// Pasta onde a nota de cada projeto é atualizada (ex.: …\Memoria-Unificada\projetos).
    #[serde(default)]
    pub obsidian_pasta: String,
}

fn orcamento_padrao() -> f64 {
    20.0
}
fn contexto_padrao() -> usize {
    60_000
}

impl Default for Ajustes {
    fn default() -> Self {
        Ajustes {
            preferir_assinatura: true,
            usar_local: true,
            orcamento_mensal_usd: orcamento_padrao(),
            max_contexto_chars: contexto_padrao(),
            obsidian_ativo: false,
            obsidian_pasta: String::new(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct ConfigApp {
    #[serde(default)]
    pub ajustes: Ajustes,
    #[serde(default)]
    pub projetos: Vec<ProjetoRef>,
}

/// Como falar com um provedor.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum TipoProvedor {
    Anthropic,
    /// API compatível com OpenAI (OpenAI, Groq, DeepSeek, OpenRouter, xAI, Mistral, Ollama…).
    Openai,
    Gemini,
    /// CLI com login por conta/assinatura.
    Cli,
    /// Agente do registro ACP (Agent Client Protocol), instalado pelo próprio Hub.
    Acp,
}

/// Agente do registro ACP: o Hub baixa a versão atual do registro oficial ao instalar.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct AcpSpec {
    /// Id do agente no registro (ex.: "codex-acp", "cursor").
    pub registro: String,
    /// Prefixo que o agente põe nos ids dos modelos (ex.: "opencode/"); o catálogo guarda sem ele.
    #[serde(default)]
    pub prefixo_modelo: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CliSpec {
    pub comando: String,
    /// Argumentos. Marcadores: {modelo}, {saida_arquivo}. O prompt (com as instruções) vai pelo stdin.
    pub args: Vec<String>,
    /// claude-json | gemini-json | arquivo | texto
    pub formato_saida: String,
    pub args_login: Vec<String>,
    /// Argumentos para sair da conta (ex.: ["auth", "logout"]).
    #[serde(default)]
    pub args_logout: Vec<String>,
    /// Arquivos que indicam login feito (~ = pasta do usuário).
    pub arquivos_credencial: Vec<String>,
    /// Como a tarefa vai pelo stdin: "texto" (padrão) ou "antigravity-json".
    #[serde(default)]
    pub formato_entrada: String,
    /// Argumentos acrescentados só quando há esforço escolhido. Marcador: {esforco}.
    #[serde(default)]
    pub args_esforco: Vec<String>,
    /// Roda numa pasta temporária vazia (CLIs com ferramentas próprias não mexem no projeto).
    #[serde(default)]
    pub pasta_isolada: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Provedor {
    pub id: String,
    pub nome: String,
    pub tipo: TipoProvedor,
    #[serde(default)]
    pub url_base: String,
    /// Variável de ambiente aceita como alternativa à chave salva.
    #[serde(default)]
    pub env_chave: String,
    #[serde(default)]
    pub precisa_chave: bool,
    #[serde(default)]
    pub local: bool,
    #[serde(default)]
    pub cli: Option<CliSpec>,
    #[serde(default)]
    pub site_chave: String,
    #[serde(default)]
    pub acp: Option<AcpSpec>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Modelo {
    pub provedor: String,
    pub modelo: String,
    /// Nome para exibir (ex.: "Opus 5.5"). Vazio = usa o id.
    #[serde(default)]
    pub nome: String,
    pub nivel: Nivel,
    /// Preços estimados em USD por milhão de tokens (editáveis no catálogo).
    pub preco_entrada: f64,
    pub preco_saida: f64,
    #[serde(default)]
    pub preco_cache: f64,
    #[serde(default = "sim")]
    pub ativo: bool,
}

impl Modelo {
    pub fn chave(&self) -> String {
        format!("{}/{}", self.provedor, self.modelo)
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Catalogo {
    pub versao: u32,
    pub provedores: Vec<Provedor>,
    pub modelos: Vec<Modelo>,
}

/// Uma linha do registro de entregas (`.agentes-hub/entregas.jsonl`).
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Entrega {
    pub id: String,
    pub data: String,
    pub mes: String,
    pub agente_id: String,
    pub agente_nome: String,
    pub tarefa: String,
    pub provedor: String,
    pub modelo: String,
    pub via: String,
    pub tokens_entrada: u64,
    pub tokens_saida: u64,
    pub tokens_cache: u64,
    pub custo_usd: f64,
    pub arquivos: Vec<String>,
    pub relatorio: String,
    pub resumo: String,
    pub status: String,
    #[serde(default)]
    pub tentativas: Vec<String>,
    /// Tempo real de execução da tarefa, em milissegundos.
    #[serde(default)]
    pub duracao_ms: u64,
    /// Nível do modelo que fez a entrega.
    #[serde(default)]
    pub nivel: Option<Nivel>,
    /// Etapa de um plano: id da entrega do orquestrador que planejou.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub etapa_de: Option<String>,
    /// Número da etapa no plano (1, 2…).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub indice_etapa: Option<usize>,
    /// Resultado do comando de teste rodado depois desta entrega.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub teste: Option<crate::teste::ResultadoTeste>,
}

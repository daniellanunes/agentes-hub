//! Agentes pré-configurados, modelos de projeto e o catálogo inicial de provedores/modelos.
//! Os preços do catálogo são estimativas editáveis na tela "Provedores".

use crate::types::*;

pub struct ModeloProjeto {
    pub id: &'static str,
    pub nome: &'static str,
    pub descricao: &'static str,
    pub agentes: &'static [&'static str],
}

pub const MODELOS_PROJETO: &[ModeloProjeto] = &[
    ModeloProjeto {
        id: "web",
        nome: "Site / aplicação web",
        descricao: "Front-end, back-end, revisão e documentação.",
        agentes: &["orquestrador", "arquiteto", "frontend", "backend", "revisor", "documentador"],
    },
    ModeloProjeto {
        id: "mobile",
        nome: "App mobile",
        descricao: "App mobile com API, revisão e publicação.",
        agentes: &["orquestrador", "arquiteto", "mobile", "backend", "revisor", "devops"],
    },
    ModeloProjeto {
        id: "api",
        nome: "API / back-end",
        descricao: "Serviços, banco de dados, testes e deploy.",
        agentes: &["orquestrador", "arquiteto", "backend", "dados", "revisor", "devops"],
    },
    ModeloProjeto {
        id: "conteudo",
        nome: "Conteúdo / marketing",
        descricao: "Textos, roteiros, SEO e revisão.",
        agentes: &["orquestrador", "redator", "seo", "revisor"],
    },
    ModeloProjeto {
        id: "completo",
        nome: "Completo",
        descricao: "Todos os agentes disponíveis.",
        agentes: &[
            "orquestrador", "arquiteto", "frontend", "backend", "mobile", "dados", "devops", "revisor",
            "documentador", "redator", "seo",
        ],
    },
];

const FORMATO_ENTREGA: &str = "\n\nREGRAS DE ENTREGA:\n\
- Para criar ou alterar arquivos, escreva o conteúdo COMPLETO de cada arquivo neste formato:\n\
<<<ARQUIVO caminho/relativo/ao/projeto.ext\n\
(conteúdo completo)\n\
>>>ARQUIVO\n\
- Use apenas caminhos relativos dentro do projeto.\n\
- Seja direto: não repita o enunciado nem explique o óbvio.\n\
- Termine SEMPRE com a seção '## Resumo' (no máximo 5 linhas) dizendo o que foi entregue e o próximo passo.";

pub fn instrucoes_entrega() -> &'static str {
    FORMATO_ENTREGA
}

struct Preset {
    id: &'static str,
    nome: &'static str,
    papel: &'static str,
    descricao: &'static str,
    prompt: &'static str,
    #[allow(dead_code)]
    nivel: Nivel,
    palavras: &'static [&'static str],
    escreve: bool,
    pasta: &'static str,
    max_saida: u32,
}

const PRESETS: &[Preset] = &[
    Preset {
        id: "orquestrador",
        nome: "Orquestrador",
        papel: "Coordenação",
        descricao: "Quebra pedidos grandes em etapas e diz qual agente faz cada uma.",
        prompt: "Você é o orquestrador do projeto. Entenda o pedido, divida em etapas curtas e indique, para cada etapa, qual agente do time deve executá-la e o que ele deve entregar. Não escreva código.",
        nivel: Nivel::Economico,
        palavras: &["planejar", "plano", "etapas", "dividir", "organizar", "prioridade"],
        escreve: false,
        pasta: "",
        max_saida: 1500,
    },
    Preset {
        id: "arquiteto",
        nome: "Arquiteto",
        papel: "Arquitetura",
        descricao: "Decide estrutura, tecnologias e padrões; escreve documentos de decisão.",
        prompt: "Você é o arquiteto de software do projeto. Proponha estruturas simples, justifique escolhas em poucas linhas e registre decisões em docs/decisoes/. Prefira soluções econômicas e fáceis de manter.",
        nivel: Nivel::Premium,
        palavras: &["arquitetura", "estrutura", "stack", "padrão", "escalar", "decisão", "design"],
        escreve: true,
        pasta: "",
        max_saida: 6000,
    },
    Preset {
        id: "frontend",
        nome: "Front-end",
        papel: "Interface",
        descricao: "Telas, componentes, estilos e acessibilidade.",
        prompt: "Você é um desenvolvedor front-end sênior. Escreva componentes limpos, acessíveis e responsivos, seguindo o padrão já existente no projeto.",
        nivel: Nivel::Padrao,
        palavras: &["tela", "página", "componente", "css", "layout", "botão", "interface", "ui", "react", "html"],
        escreve: true,
        pasta: "",
        max_saida: 8000,
    },
    Preset {
        id: "backend",
        nome: "Back-end",
        papel: "Servidor",
        descricao: "APIs, regras de negócio, integrações e banco.",
        prompt: "Você é um desenvolvedor back-end sênior. Escreva código seguro, com validação de entrada e tratamento de erros, seguindo o padrão do projeto.",
        nivel: Nivel::Padrao,
        palavras: &["api", "endpoint", "servidor", "rota", "banco", "autenticação", "integração", "backend"],
        escreve: true,
        pasta: "",
        max_saida: 8000,
    },
    Preset {
        id: "mobile",
        nome: "Mobile",
        papel: "App mobile",
        descricao: "Telas e recursos do app (React Native/Expo, Flutter ou nativo).",
        prompt: "Você é um desenvolvedor mobile sênior. Cuide de desempenho, navegação e diferenças entre Android e iOS, seguindo o padrão do projeto.",
        nivel: Nivel::Padrao,
        palavras: &["app", "mobile", "android", "ios", "expo", "flutter", "react native"],
        escreve: true,
        pasta: "",
        max_saida: 8000,
    },
    Preset {
        id: "dados",
        nome: "Dados",
        papel: "Banco de dados",
        descricao: "Modelagem, migrações, consultas e relatórios.",
        prompt: "Você é especialista em dados. Modele tabelas, escreva migrações reversíveis e consultas eficientes.",
        nivel: Nivel::Padrao,
        palavras: &["sql", "tabela", "migração", "consulta", "modelagem", "dados", "relatório"],
        escreve: true,
        pasta: "",
        max_saida: 6000,
    },
    Preset {
        id: "devops",
        nome: "DevOps",
        papel: "Automação e deploy",
        descricao: "Build, CI/CD, Docker, scripts e publicação.",
        prompt: "Você é engenheiro DevOps. Escreva scripts e pipelines simples, seguros e reproduzíveis. Nunca coloque segredos em arquivos.",
        nivel: Nivel::Padrao,
        palavras: &["deploy", "docker", "ci", "pipeline", "build", "publicar", "script", "github actions"],
        escreve: true,
        pasta: "",
        max_saida: 5000,
    },
    Preset {
        id: "revisor",
        nome: "Revisor / QA",
        papel: "Qualidade",
        descricao: "Revisa código e textos, aponta bugs e escreve testes.",
        prompt: "Você é revisor de qualidade. Liste problemas reais em ordem de gravidade (arquivo:linha, o que falha, correção). Escreva testes quando pedido. Não invente problemas.",
        nivel: Nivel::Economico,
        palavras: &["revisar", "revisão", "bug", "erro", "teste", "testes", "qa", "corrigir"],
        escreve: true,
        pasta: "",
        max_saida: 4000,
    },
    Preset {
        id: "documentador",
        nome: "Documentador",
        papel: "Documentação",
        descricao: "README, guias e documentação técnica.",
        prompt: "Você escreve documentação clara e curta em português: README, guias de uso e de instalação.",
        nivel: Nivel::Economico,
        palavras: &["documentar", "documentação", "readme", "guia", "manual", "docs"],
        escreve: true,
        pasta: "docs",
        max_saida: 4000,
    },
    Preset {
        id: "redator",
        nome: "Redator",
        papel: "Conteúdo",
        descricao: "Textos, posts, roteiros e e-mails.",
        prompt: "Você é redator. Escreva textos claros, com o tom pedido, em português do Brasil.",
        nivel: Nivel::Economico,
        palavras: &["texto", "post", "roteiro", "artigo", "email", "legenda", "copy"],
        escreve: true,
        pasta: "conteudo",
        max_saida: 4000,
    },
    Preset {
        id: "seo",
        nome: "SEO",
        papel: "Busca orgânica",
        descricao: "Palavras-chave, títulos, metadados e estrutura de páginas.",
        prompt: "Você é especialista em SEO. Proponha títulos, descrições, palavras-chave e melhorias de estrutura com justificativa curta.",
        nivel: Nivel::Economico,
        palavras: &["seo", "palavra-chave", "google", "ranking", "meta", "busca"],
        escreve: true,
        pasta: "conteudo",
        max_saida: 3000,
    },
];

/// IAs fortes por agente, em ordem (a primeira que estiver pronta atende), nível e esforço.
fn ias_do_preset(id: &str) -> (&'static [&'static str], Nivel, &'static str) {
    const CODIGO: &[&str] = &["claude-cli/opus", "agy/gemini-4-neon-high", "claude-cli/sonnet", "opencode/deepseek-v4.1-flash-free"];
    const TEXTO: &[&str] = &["claude-cli/sonnet", "agy/gemini-4-neon-medium", "opencode/big-pickle"];
    match id {
        "arquiteto" => (&["claude-cli/fable", "claude-cli/opus", "agy/gemini-pro-orchestrator-neon"], Nivel::Premium, "high"),
        "orquestrador" => (&["claude-cli/sonnet", "agy/gemini-4-neon-medium", "opencode/big-pickle"], Nivel::Padrao, "medium"),
        "revisor" => (&["claude-cli/opus", "agy/gemini-4-neon-high", "claude-cli/sonnet"], Nivel::Premium, "high"),
        "documentador" | "redator" | "seo" => (TEXTO, Nivel::Padrao, "medium"),
        _ => (CODIGO, Nivel::Premium, "high"),
    }
}

fn agente_de(p: &Preset) -> Agente {
    let (ias, nivel, esforco) = ias_do_preset(p.id);
    Agente {
        id: p.id.to_string(),
        nome: p.nome.to_string(),
        papel: p.papel.to_string(),
        descricao: p.descricao.to_string(),
        prompt_sistema: p.prompt.to_string(),
        nivel,
        modelos_preferidos: ias.iter().map(|s| s.to_string()).collect(),
        palavras_chave: p.palavras.iter().map(|s| s.to_string()).collect(),
        pode_escrever_arquivos: p.escreve,
        pasta_saida: p.pasta.to_string(),
        orcamento_mensal_usd: None,
        max_tokens_saida: p.max_saida,
        ativo: true,
        preset: Some(p.id.to_string()),
        esforco: Some(esforco.to_string()),
    }
}

pub fn agente_preset(id: &str) -> Option<Agente> {
    PRESETS.iter().find(|p| p.id == id).map(agente_de)
}

pub fn todos_presets() -> Vec<Agente> {
    PRESETS.iter().map(agente_de).collect()
}

pub fn agentes_do_modelo(modelo: &str) -> Vec<Agente> {
    let ids = MODELOS_PROJETO
        .iter()
        .find(|m| m.id == modelo)
        .map(|m| m.agentes)
        .unwrap_or(MODELOS_PROJETO[0].agentes);
    ids.iter().filter_map(|id| agente_preset(id)).collect()
}

fn api(id: &str, nome: &str, tipo: TipoProvedor, url: &str, env: &str, site: &str) -> Provedor {
    Provedor {
        id: id.into(),
        nome: nome.into(),
        tipo,
        url_base: url.into(),
        env_chave: env.into(),
        precisa_chave: true,
        local: false,
        cli: None,
        site_chave: site.into(),
        acp: None,
    }
}

/// Agente do registro ACP; o id no Hub é "acp-<id do registro>".
pub fn agente_acp(registro: &str, nome: &str) -> Provedor {
    Provedor {
        id: format!("acp-{registro}"),
        nome: nome.into(),
        tipo: TipoProvedor::Acp,
        url_base: String::new(),
        env_chave: String::new(),
        precisa_chave: false,
        local: false,
        cli: None,
        site_chave: String::new(),
        acp: Some(AcpSpec { registro: registro.into(), prefixo_modelo: String::new() }),
    }
}

/// Agentes do registro ACP que já vêm na lista (os outros dá para adicionar pelo registro).
pub const AGENTES_ACP: &[(&str, &str)] = &[
    ("codex-acp", "ChatGPT (conta ChatGPT · Codex)"),
    ("github-copilot-cli", "GitHub Copilot"),
    ("cursor", "Cursor"),
    ("grok-build", "Grok (conta xAI)"),
    ("kimi-code", "Kimi Code"),
    ("devin", "Devin"),
    ("cline", "Cline"),
    ("mistral-vibe", "Mistral Vibe"),
    ("qwen-code", "Qwen Code"),
    ("pi-acp", "Pi"),
    ("muse-code", "Muse"),
];

fn cli(id: &str, nome: &str, spec: CliSpec) -> Provedor {
    Provedor {
        id: id.into(),
        nome: nome.into(),
        tipo: TipoProvedor::Cli,
        url_base: String::new(),
        env_chave: String::new(),
        precisa_chave: false,
        local: false,
        cli: Some(spec),
        site_chave: String::new(),
        acp: None,
    }
}

fn m(provedor: &str, modelo: &str, nivel: Nivel, entrada: f64, saida: f64, cache: f64) -> Modelo {
    Modelo {
        provedor: provedor.into(),
        modelo: modelo.into(),
        nome: String::new(),
        nivel,
        preco_entrada: entrada,
        preco_saida: saida,
        preco_cache: cache,
        ativo: true,
    }
}

/// Modelo de conta/grátis (custo por token zero), com nome para exibir.
fn g(provedor: &str, modelo: &str, nome: &str, nivel: Nivel) -> Modelo {
    Modelo { nome: nome.into(), ..m(provedor, modelo, nivel, 0.0, 0.0, 0.0) }
}

fn strs(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

fn spec(comando: &str, args: &[&str], saida: &str, login: &[&str], cred: &[&str]) -> CliSpec {
    CliSpec {
        comando: comando.into(),
        args: strs(args),
        formato_saida: saida.into(),
        args_login: strs(login),
        args_logout: Vec::new(),
        arquivos_credencial: strs(cred),
        formato_entrada: String::new(),
        args_esforco: Vec::new(),
        pasta_isolada: false,
    }
}

pub const VERSAO_CATALOGO: u32 = 8;

/// Nível estimado pelo nome do modelo (para modelos descobertos nas contas).
pub fn nivel_pelo_nome(id: &str) -> Nivel {
    let t = id.to_lowercase();
    if ["opus", "fable", "orchestrator", "-xhigh", "-high", "pro"].iter().any(|s| t.contains(s)) {
        Nivel::Premium
    } else if ["haiku", "flash", "lite", "mini", "-low", "free", "pickle", "small"].iter().any(|s| t.contains(s)) {
        Nivel::Economico
    } else {
        Nivel::Padrao
    }
}

pub fn catalogo_padrao() -> Catalogo {
    use Nivel::*;
    use TipoProvedor::*;
    let mut claude = spec(
        "claude",
        // Sem ferramentas, sem MCP e com o prompt de sistema do agente no lugar do padrão:
        // corta ~40 mil tokens de instruções do Claude Code por chamada.
        &["-p", "--output-format", "json", "--model", "{modelo}", "--tools", "", "--strict-mcp-config", "--system-prompt-file", "{sistema_arquivo}"],
        "claude-json",
        &["/login"],
        &["~/.claude/.credentials.json"],
    );
    claude.args_esforco = strs(&["--effort", "{esforco}"]);
    claude.args_logout = strs(&["auth", "logout"]);
    let mut agy = spec(
        "agy",
        &["--input-format", "stream-json", "--output-format", "stream-json", "--model", "{modelo}"],
        "antigravity-stream",
        &["login"],
        &["~/.gemini/google_accounts.json"],
    );
    agy.formato_entrada = "antigravity-json".into();
    agy.args_esforco = strs(&["--effort", "{esforco}"]);
    agy.pasta_isolada = true;
    agy.args_logout = strs(&["logout"]);
    // OpenCode pelo registro ACP: binário oficial conferido por sha256, sem precisar do Node.js.
    let mut opencode = agente_acp("opencode", "OpenCode (modelos grátis)");
    opencode.id = "opencode".into();
    if let Some(a) = opencode.acp.as_mut() {
        a.prefixo_modelo = "opencode/".into();
    }

    let mut provedores = vec![
        // Contas/assinaturas (CLI). Custo por token = 0: já pago na assinatura.
        cli("claude-cli", "Claude (conta Claude)", claude),
        cli("agy", "Gemini (conta Google · Antigravity)", agy),
        opencode,
        // Chaves de API.
        api("anthropic", "Anthropic (API)", Anthropic, "https://api.anthropic.com", "ANTHROPIC_API_KEY", "https://console.anthropic.com/settings/keys"),
        api("openai", "OpenAI (API)", Openai, "https://api.openai.com/v1", "OPENAI_API_KEY", "https://platform.openai.com/api-keys"),
        api("gemini", "Google Gemini (API)", Gemini, "https://generativelanguage.googleapis.com/v1beta", "GEMINI_API_KEY", "https://aistudio.google.com/apikey"),
        api("groq", "Groq", Openai, "https://api.groq.com/openai/v1", "GROQ_API_KEY", "https://console.groq.com/keys"),
        api("deepseek", "DeepSeek", Openai, "https://api.deepseek.com/v1", "DEEPSEEK_API_KEY", "https://platform.deepseek.com/api_keys"),
        api("openrouter", "OpenRouter", Openai, "https://openrouter.ai/api/v1", "OPENROUTER_API_KEY", "https://openrouter.ai/keys"),
        api("xai", "xAI (Grok)", Openai, "https://api.x.ai/v1", "XAI_API_KEY", "https://console.x.ai"),
        api("mistral", "Mistral", Openai, "https://api.mistral.ai/v1", "MISTRAL_API_KEY", "https://console.mistral.ai/api-keys"),
        api("inception", "Inception (Mercury)", Openai, "https://api.inceptionlabs.ai/v1", "INCEPTION_API_KEY", "https://platform.inceptionlabs.ai/dashboard/api-keys"),
        Provedor {
            id: "ollama".into(),
            nome: "Ollama (local, grátis)".into(),
            tipo: Openai,
            url_base: "http://localhost:11434/v1".into(),
            env_chave: String::new(),
            precisa_chave: false,
            local: true,
            cli: None,
            site_chave: "https://ollama.com/download".into(),
            acp: None,
        },
    ];
    let modelos = vec![
        // Claude Code: a lista completa é atualizada da própria conta ao abrir o app.
        g("claude-cli", "opus", "Opus 5.5", Premium),
        g("claude-cli", "fable", "Fable 5.2", Premium),
        g("claude-cli", "sonnet", "Sonnet 5.5", Padrao),
        g("claude-cli", "haiku", "Haiku 5.5", Economico),
        g("claude-cli", "claude-fable-5-1", "Fable 5.1", Premium),
        g("claude-cli", "claude-opus-5", "Opus 5", Premium),
        g("claude-cli", "claude-sonnet-5", "Sonnet 5", Padrao),
        g("claude-cli", "claude-opus-4-8", "Opus 4.8", Premium),
        g("claude-cli", "claude-sonnet-4-6", "Sonnet 4.6", Padrao),
        // Antigravity (conta Google).
        g("agy", "gemini-4-neon-high", "Gemini 4 Neon (alto)", Premium),
        g("agy", "gemini-4-neon-xhigh", "Gemini 4 Neon (muito alto)", Premium),
        g("agy", "gemini-4-neon-medium", "Gemini 4 Neon (médio)", Padrao),
        g("agy", "gemini-4-neon-low", "Gemini 4 Neon (baixo)", Economico),
        g("agy", "gemini-4-carbon-high", "Gemini 4 Carbon (alto)", Premium),
        g("agy", "gemini-4-carbon-medium", "Gemini 4 Carbon (médio)", Padrao),
        g("agy", "gemini-4-hydrogen-high", "Gemini 4 Hydrogen (alto)", Premium),
        g("agy", "gemini-4-hydrogen-medium", "Gemini 4 Hydrogen (médio)", Padrao),
        g("agy", "gemini-pro-orchestrator-neon", "Orchestrator (Neon)", Premium),
        g("agy", "gemini-pro-orchestrator", "Orchestrator (Carbon)", Premium),
        g("agy", "gemini-pro-orchestrator-argon", "Orchestrator (Argon)", Premium),
        g("agy", "claude-opus-5-5-high", "Claude Opus 5.5 (alto)", Premium),
        g("agy", "claude-sonnet-5-5-medium", "Claude Sonnet 5.5 (médio)", Padrao),
        // OpenCode: modelos gratuitos.
        g("opencode", "big-pickle", "Big Pickle", Economico),
        g("opencode", "deepseek-v4.1-flash-free", "DeepSeek V4.1 Flash", Padrao),
        g("opencode", "hy4-flash-free", "Hy4 Flash", Economico),
        g("opencode", "nemotron-3.5-lightning-free", "Nemotron 3.5 Lightning", Economico),
        g("opencode", "nemotron-3.5-super-vl-free", "Nemotron 3.5 Super VL", Padrao),
        g("opencode", "mimo-v2.6-flash-free", "MiMo V2.6 Flash", Economico),
        g("opencode", "subq-savant-1.4-free", "SubQ Savant 1.4", Padrao),
        g("opencode", "flint-v1.1-free", "Flint 1.1", Economico),
        g("opencode", "muse-ember-1.1-free", "Muse Ember 1.1", Economico),
        g("opencode", "iceman-free", "Iceman", Economico),
        g("opencode", "tidepool-alpha-free", "Tidepool Alpha", Economico),
        m("anthropic", "claude-haiku-5-5", Economico, 1.0, 5.0, 0.1),
        m("anthropic", "claude-sonnet-5-5", Padrao, 3.0, 15.0, 0.3),
        m("anthropic", "claude-opus-5-5", Premium, 5.0, 25.0, 0.5),
        m("openai", "gpt-5-mini", Economico, 0.25, 2.0, 0.025),
        m("openai", "gpt-5", Padrao, 1.25, 10.0, 0.125),
        m("gemini", "gemini-flash-latest", Economico, 0.3, 2.5, 0.075),
        m("gemini", "gemini-pro-latest", Premium, 1.25, 10.0, 0.31),
        m("groq", "llama-3.3-70b-versatile", Economico, 0.59, 0.79, 0.0),
        m("deepseek", "deepseek-chat", Economico, 0.28, 0.42, 0.028),
        m("deepseek", "deepseek-reasoner", Padrao, 0.28, 0.42, 0.028),
        m("openrouter", "openrouter/auto", Padrao, 1.0, 4.0, 0.0),
        m("xai", "grok-4", Premium, 3.0, 15.0, 0.75),
        m("mistral", "mistral-small-latest", Economico, 0.1, 0.3, 0.0),
        m("mistral", "mistral-large-latest", Padrao, 2.0, 6.0, 0.0),
        g("ollama", "qwen2.5:1.5b", "Qwen 2.5 1.5B", Economico),
    ];
    provedores.extend(AGENTES_ACP.iter().map(|(id, nome)| agente_acp(id, nome)));
    Catalogo { versao: VERSAO_CATALOGO, provedores, modelos }
}

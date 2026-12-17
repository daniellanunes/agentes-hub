// SYNTHETIC sample data, used only when the interface is opened in a plain browser
// (design review without the desktop app). Never loaded inside Tauri.
import type { Entrega } from "./main";

const hoje = new Date();
const em = (h: number, m: number, diasAtras = 0) => {
  const d = new Date(hoje);
  d.setDate(d.getDate() - diasAtras);
  d.setHours(h, m, 0, 0);
  return d.toISOString();
};

const projetos = [
  { id: "p1", nome: "site-portfolio", caminho: "D:\\Projetos\\site-portfolio", modeloProjeto: "web", criadoEm: em(9, 0, 6), orcamentoMensalUsd: null },
  { id: "p2", nome: "api-pedidos", caminho: "D:\\Projetos\\api-pedidos", modeloProjeto: "api", criadoEm: em(9, 0, 9), orcamentoMensalUsd: 5 },
  { id: "p3", nome: "app-mobile", caminho: "D:\\Projetos\\app-mobile", modeloProjeto: "mobile", criadoEm: em(9, 0, 4), orcamentoMensalUsd: null },
  { id: "p4", nome: "blog-conteudo", caminho: "D:\\Projetos\\blog-conteudo", modeloProjeto: "conteudo", criadoEm: em(9, 0, 2), orcamentoMensalUsd: 2 },
];
const nomeP = (id: string) => projetos.find((p) => p.id === id)!.nome;

type Linha = [string, string, string, string, string, string, string, number, number, number, number, string[], string, number, string];
// projeto, agenteId, agente, resumo, provedor, modelo, via, entrada, cache, saida, custo, arquivos, status, duracaoMs, nivel
const linhas: Linha[] = [
  ["p1", "frontend", "Front-end", "index.html com título e parágrafo de boas-vindas", "claude-cli", "sonnet", "assinatura", 1881, 0, 555, 0, ["index.html"], "ok", 41000, "padrao"],
  ["p1", "documentador", "Documentador", "docs/README.md com título e como abrir o index.html", "claude-cli", "haiku", "assinatura", 1640, 0, 697, 0, ["docs/README.md"], "ok", 19000, "economico"],
  ["p2", "revisor", "Revisor / QA", "Revisão de auth.rs: 3 bugs apontados, 1 corrigido", "deepseek", "deepseek-chat", "api", 11240, 1168, 2210, 0.0214, ["src/auth.rs"], "ok", 64000, "economico"],
  ["p3", "arquiteto", "Arquiteto", "ADR de navegação e estado offline (parte 1 de 2)", "anthropic", "claude-opus-5-5", "api", 30120, 8782, 6420, 1.1182, ["docs/adr/0003-offline.md"], "parcial", 132000, "premium"],
  ["p2", "backend", "Back-end", "Migração da tabela pedidos", "ollama", "qwen2.5:1.5b", "local", 2210, 0, 0, 0, [], "falhou", 9000, "economico"],
  ["p4", "redator", "Redator", "Guia de publicação com checklist de revisão", "gemini", "gemini-flash-latest", "api", 5310, 721, 1840, 0.0094, ["conteudo/guia-publicacao.md", "conteudo/checklist.md"], "ok", 28000, "economico"],
  ["p3", "frontend", "Front-end", "Tela de login com validação e estados de erro", "claude-cli", "sonnet", "assinatura", 3420, 0, 2980, 0, ["src/screens/Login.tsx", "src/screens/login.css"], "ok", 77000, "padrao"],
  ["p2", "backend", "Back-end", "Endpoint de estoque com testes de integração", "anthropic", "claude-sonnet-5-5", "api", 17310, 4466, 5120, 0.4087, ["src/estoque.rs", "tests/estoque.rs"], "ok", 98000, "padrao"],
  ["p4", "seo", "SEO", "Títulos e descrições de 12 posts", "ollama", "qwen2.5:1.5b", "local", 4800, 0, 1320, 0, ["conteudo/seo.md"], "ok", 16000, "economico"],
  ["p1", "revisor", "Revisor / QA", "Acessibilidade da home: contraste e foco", "claude-cli", "haiku", "assinatura", 2950, 0, 1410, 0, ["docs/a11y.md"], "ok", 23000, "economico"],
  ["p2", "arquiteto", "Arquiteto", "Plano de filas para pedidos assíncronos", "anthropic", "claude-opus-5-5", "api", 24800, 0, 5900, 0.2715, ["docs/filas.md"], "ok", 119000, "premium"],
  ["p3", "mobile", "Mobile", "Configuração de build e ícones do app", "openrouter", "openrouter/auto", "api", 8100, 0, 2200, 0.0412, ["app.json"], "ok", 35000, "padrao"],
];
const horas: [number, number, number][] = [[14, 21, 0], [14, 2, 0], [13, 47, 0], [13, 10, 0], [12, 55, 0], [11, 30, 0], [10, 48, 0], [9, 15, 0], [17, 40, 1], [16, 5, 1], [11, 20, 1], [10, 2, 2]];

const entregas: Entrega[] = linhas.map((l, i) => ({
  id: `e${i}`, data: em(...horas[i]), agenteId: l[1], agenteNome: l[2], tarefa: l[3], resumo: l[3],
  provedor: l[4], modelo: l[5], via: l[6], tokensEntrada: l[7], tokensCache: l[8], tokensSaida: l[9], custoUsd: l[10],
  arquivos: l[11], status: l[12], duracaoMs: l[13], nivel: l[14] as Entrega["nivel"], relatorio: `r${i}.md`,
  projetoId: l[0], projetoNome: nomeP(l[0]), caminhoRelatorio: `D:\\Projetos\\${nomeP(l[0])}\\.agentes-hub\\relatorios\\r${i}.md`,
}));
// Exemplos de teste rodado depois da entrega.
entregas[0].teste = { comando: "npm test", passou: true, codigo: 0, saida: "> site@1.0.0 test\n> vitest run\n\n ✓ tests/home.test.ts (4)\n\n Test Files  1 passed (1)\n      Tests  4 passed (4)", duracaoMs: 8200 };
entregas[2].teste = { comando: "npm test", passou: false, codigo: 1, saida: " FAIL  tests/readme.test.ts > link do index\nAssertionError: expected 'docs/index.html' to be 'index.html'\n Test Files  1 failed (1)", duracaoMs: 6100 };

const agente = (id: string, nome: string, papel: string, descricao: string, nivel: string, pasta = "", escreve = true, modelos: string[] = [], orc: number | null = null, esforco = "high") =>
  ({ id, nome, papel, descricao, promptSistema: "", nivel, modelosPreferidos: modelos, palavrasChave: [], podeEscreverArquivos: escreve, pastaSaida: pasta, orcamentoMensalUsd: orc, maxTokensSaida: 4096, ativo: true, preset: id, esforco });
const CODIGO = ["claude-cli/opus", "agy/gemini-4-neon-high", "claude-cli/sonnet", "opencode/deepseek-v4.1-flash-free"];
const presets = [
  agente("orquestrador", "Orquestrador", "Coordenação", "Quebra pedidos grandes em etapas e diz qual agente faz cada uma.", "padrao", "", false, ["claude-cli/sonnet", "agy/gemini-4-neon-medium", "opencode/big-pickle"], null, "medium"),
  agente("arquiteto", "Arquiteto", "Arquitetura", "Decide estrutura, tecnologias e padrões; escreve documentos de decisão.", "premium", "docs", true, ["claude-cli/fable", "claude-cli/opus", "agy/gemini-pro-orchestrator-neon"]),
  agente("frontend", "Front-end", "Interface", "Telas, componentes, estilos e acessibilidade.", "premium", "", true, CODIGO),
  agente("backend", "Back-end", "Servidor", "APIs, regras de negócio, integrações e banco.", "premium", "", true, CODIGO, 3),
  agente("revisor", "Revisor / QA", "Qualidade", "Revisa código e textos, aponta bugs e escreve testes.", "premium", "", true, ["claude-cli/opus", "agy/gemini-4-neon-high", "claude-cli/sonnet"]),
  agente("documentador", "Documentador", "Documentação", "README, guias e documentação técnica.", "padrao", "docs", true, ["claude-cli/sonnet", "agy/gemini-4-neon-medium", "opencode/big-pickle"], null, "medium"),
];

const geral = {
  ajustes: { preferirAssinatura: true, usarLocal: true, orcamentoMensalUsd: 20, maxContextoChars: 60000, obsidianAtivo: true, obsidianPasta: "C:\\Users\\voce\\Documents\\Obsidian Vault\\projetos" },
  projetos, gastoMes: entregas.filter((e) => e.data.startsWith(hoje.toISOString().slice(0, 7))).reduce((s, e) => s + e.custoUsd, 0),
  modelosProjeto: [
    { id: "web", nome: "Site / aplicação web", descricao: "Front-end, back-end, revisão e documentação.", agentes: ["orquestrador", "arquiteto", "frontend", "backend", "revisor", "documentador"] },
    { id: "api", nome: "API / serviço", descricao: "Back-end, arquitetura e QA.", agentes: ["orquestrador", "arquiteto", "backend", "revisor"] },
  ],
  presets, pastaDados: "C:\\Users\\voce\\AppData\\Roaming\\agentes-hub",
};

const provedor = (id: string, nome: string, tipo: string, extra: object = {}) => ({ id, nome, tipo, urlBase: "", envChave: "", precisaChave: tipo !== "cli" && tipo !== "acp", local: false, siteChave: "", cli: null, ...extra });
const status = [
  { provedor: provedor("claude-cli", "Claude (conta Claude)", "cli", { cli: { comando: "claude" } }), disponivel: true, motivo: "assinatura", temChaveSalva: false, cliInstalado: true },
  { provedor: provedor("agy", "Gemini (conta Google · Antigravity)", "cli", { cli: { comando: "agy" } }), disponivel: true, motivo: "assinatura", temChaveSalva: false, cliInstalado: true },
  { provedor: provedor("opencode", "OpenCode (modelos grátis)", "cli", { cli: { comando: "opencode" } }), disponivel: true, motivo: "grátis", temChaveSalva: false, cliInstalado: true },
  { provedor: provedor("acp-codex-acp", "ChatGPT (conta ChatGPT · Codex)", "acp"), disponivel: false, motivo: "não instalado", temChaveSalva: false, cliInstalado: false, comandoInstalacao: "baixa a versão oficial do registro ACP" },
  { provedor: provedor("acp-github-copilot-cli", "GitHub Copilot", "acp"), disponivel: true, motivo: "assinatura", temChaveSalva: false, cliInstalado: true, comandoInstalacao: "baixa a versão oficial do registro ACP" },
  { provedor: provedor("acp-cursor", "Cursor", "acp"), disponivel: false, motivo: "falta entrar na conta", temChaveSalva: false, cliInstalado: true, comandoInstalacao: "baixa a versão oficial do registro ACP" },
  { provedor: provedor("anthropic", "Anthropic (API)", "anthropic", { envChave: "ANTHROPIC_API_KEY", siteChave: "https://console.anthropic.com/settings/keys" }), disponivel: true, motivo: "api", temChaveSalva: true, cliInstalado: false },
  { provedor: provedor("deepseek", "DeepSeek", "openai", { envChave: "DEEPSEEK_API_KEY", siteChave: "https://platform.deepseek.com/api_keys" }), disponivel: true, motivo: "api", temChaveSalva: true, cliInstalado: false },
  { provedor: provedor("groq", "Groq", "openai", { envChave: "GROQ_API_KEY", siteChave: "https://console.groq.com/keys" }), disponivel: false, motivo: "sem chave", temChaveSalva: false, cliInstalado: false },
  { provedor: provedor("ollama", "Ollama (local, grátis)", "openai", { precisaChave: false, local: true }), disponivel: true, motivo: "local", temChaveSalva: false, cliInstalado: false },
];
const modelo = (p: string, m: string, nivel: string, e: number, s: number, c: number, nome = "") => ({ provedor: p, modelo: m, nome, nivel, precoEntrada: e, precoSaida: s, precoCache: c, ativo: true });
const g = (p: string, m: string, nome: string, nivel: string) => modelo(p, m, nivel, 0, 0, 0, nome);
const catalogo = {
  versao: 3, provedores: status.map((s) => s.provedor),
  modelos: [
    g("claude-cli", "opus", "Opus 5.5", "premium"), g("claude-cli", "fable", "Fable 5.2", "premium"), g("claude-cli", "sonnet", "Sonnet 5.5", "padrao"), g("claude-cli", "haiku", "Haiku 5.5", "economico"),
    g("claude-cli", "claude-fable-5-1", "Fable 5.1", "premium"), g("claude-cli", "claude-opus-5", "Opus 5", "premium"), g("claude-cli", "claude-sonnet-5", "Sonnet 5", "padrao"), g("claude-cli", "claude-opus-4-8", "Opus 4.8", "premium"),
    g("agy", "gemini-4-neon-high", "Gemini 4 Neon (alto)", "premium"), g("agy", "gemini-4-neon-medium", "Gemini 4 Neon (médio)", "padrao"), g("agy", "gemini-4-neon-low", "Gemini 4 Neon (baixo)", "economico"),
    g("agy", "gemini-4-carbon-high", "Gemini 4 Carbon (alto)", "premium"), g("agy", "gemini-pro-orchestrator-neon", "Orchestrator (Neon)", "premium"), g("agy", "claude-opus-5-5-high", "Claude Opus 5.5 (alto)", "premium"),
    g("opencode", "big-pickle", "Big Pickle", "economico"), g("opencode", "deepseek-v4.1-flash-free", "DeepSeek V4.1 Flash", "padrao"), g("opencode", "nemotron-3.5-super-vl-free", "Nemotron 3.5 Super VL", "padrao"), g("opencode", "hy4-flash-free", "Hy4 Flash", "economico"),
    modelo("anthropic", "claude-haiku-5-5", "economico", 1, 5, 0.1), modelo("anthropic", "claude-sonnet-5-5", "padrao", 3, 15, 0.3), modelo("anthropic", "claude-opus-5-5", "premium", 5, 25, 0.5),
    modelo("deepseek", "deepseek-chat", "economico", 0.27, 1.1, 0.07), g("ollama", "qwen2.5:1.5b", "Qwen 2.5 1.5B", "economico"),
  ],
};
const daqui = (h: number) => new Date(Date.now() + h * 3600e3).toISOString();
const consumo = [
  { provedor: "claude-cli", conta: "voce@exemplo.com", plano: "pro", janelas: [{ nome: "Sessão (5 h)", restante: 79, reiniciaEm: daqui(3.2) }, { nome: "Semana", restante: 35, reiniciaEm: daqui(46) }] },
  { provedor: "agy", conta: "voce@gmail.com", plano: null, janelas: [{ nome: "Gemini · 5 h", restante: 100, reiniciaEm: daqui(5) }, { nome: "Gemini · semana", restante: 98, reiniciaEm: daqui(120) }, { nome: "Claude e GPT · 5 h", restante: 100, reiniciaEm: daqui(5) }, { nome: "Claude e GPT · semana", restante: 100, reiniciaEm: daqui(120) }] },
  { provedor: "opencode", janelas: [], nota: "Modelos gratuitos: sem limite informado." },
];

const relatorio = (e: Entrega) => `# Entrega — ${e.agenteNome}\n\n- **Projeto:** ${e.projetoNome}\n- **IA:** ${e.provedor} / ${e.modelo} (${e.via})\n- **Tokens:** entrada ${e.tokensEntrada} · cache ${e.tokensCache} · saída ${e.tokensSaida}\n- **Status:** ${e.status}\n\n## Tarefa\n\n${e.tarefa}\n\n## Arquivos entregues\n\n${e.arquivos.map((a) => `- \`${a}\``).join("\n") || "(nenhum)"}\n\n## Resumo\n- ${e.resumo}\n\n(dados de exemplo para revisão de design)`;

export async function invoke<T>(cmd: string, args: Record<string, any> = {}): Promise<T> {
  await new Promise((r) => setTimeout(r, 60));
  const vazio = new URLSearchParams(location.search).get("vazio") !== null;
  const r: Record<string, () => unknown> = {
    estado_geral: () => (vazio ? { ...geral, projetos: [], gastoMes: 0 } : geral),
    listar_entregas: () => (vazio ? [] : args.projetoId ? entregas.filter((e) => e.projetoId === args.projetoId) : entregas),
    abrir_projeto: () => {
      const p = projetos.find((x) => x.id === args.id)!;
      return { projeto: p, agentes: presets, contexto: "Site estático em HTML/CSS.\nPúblico: recrutadores.\nTom: direto, sem jargão.", gastoMes: entregas.filter((e) => e.projetoId === p.id).reduce((s, e) => s + e.custoUsd, 0) };
    },
    listar_arquivos_projeto: () => ["index.html", "docs/README.md", "docs/a11y.md", "css/site.css", "img/logo.svg"],
    status_provedores: () => status,
    // Simula o instalador e o login terminando alguns segundos depois.
    instalar_cli: () => { const s = status.find((x) => x.provedor.id === args.provedor)!; setTimeout(() => { s.cliInstalado = true; s.motivo = "CLI sem login"; }, 4000); },
    verificar_acp: () => { const s = status.find((x) => x.provedor.id === args.provedor)!; return s.disponivel ? { pronto: true, modelos: 6, esforcos: ["low", "medium", "high"] } : { pronto: false, login: true }; },
    registro_acp: () => [
      { id: "amp-acp", nome: "Amp", descricao: "ACP wrapper for Amp - the frontier coding agent", versao: "0.13.0", adicionado: false, precisaNode: false },
      { id: "goose", nome: "goose", descricao: "Local, extensible, open source AI agent", versao: "1.63.0", adicionado: false, precisaNode: false },
      { id: "cursor", nome: "Cursor", descricao: "Cursor agent", versao: "2026.12", adicionado: true, precisaNode: false },
      { id: "qoder", nome: "Qoder CLI", descricao: "Qoder AI coding agent", versao: "1.1.114", adicionado: false, precisaNode: true },
    ],
    sair_conta: () => { const s = status.find((x) => x.provedor.id === args.provedor)!; s.disponivel = false; s.motivo = "CLI sem login"; },
    salvar_comando_teste: () => { const pr = projetos.find((x) => x.id === args.id); if (pr) (pr as { comandoTeste?: string | null }).comandoTeste = (args.comando as string) || null; },
    verificar_atualizacao: () => ({ atual: "0.0.2", nova: { versao: "0.0.3", notas: "## Novidades\n- Exemplo de nota da versão.\n- Outra melhoria.", pagina: "https://github.com/daniellanunes/agentes-hub/releases", instalador: "https://github.com/daniellanunes/agentes-hub/releases/download/v0.0.3/Agentes-Hub_0.0.3_x64-setup.exe", tamanho: 2803817, publicada: "2026-12-18T10:00:00Z" } }),
    instalar_atualizacao: () => { throw new Error("Prévia no navegador: instale pelo app."); },
    login_cli: () => { const s = status.find((x) => x.provedor.id === args.provedor)!; setTimeout(() => { s.disponivel = true; s.motivo = "assinatura"; }, 4000); },
    obter_catalogo: () => structuredClone(catalogo),
    atualizar_modelos_contas: () => structuredClone(catalogo),
    consumo_contas: () => (vazio ? [] : consumo),
    ler_relatorio: () => relatorio(entregas.find((e) => e.caminhoRelatorio === args.caminho) ?? entregas[0]),
    previa_rota: () => ({ agenteId: "frontend", agenteNome: "Front-end", nivel: "padrao", tokensEntradaEstimados: 1820, avisos: ["api-pedidos está em 86% do limite do mês: rotas pagas acima de US$ 0,70 ficaram de fora."], rotas: [
      { provedorId: "claude-cli", provedorNome: "Claude (conta Claude)", modelo: "opus", nivel: "padrao", via: "assinatura", estimativaUsd: 0 },
      { provedorId: "deepseek", provedorNome: "DeepSeek (API)", modelo: "deepseek-chat", nivel: "economico", via: "api", estimativaUsd: 0.0031 },
      { provedorId: "anthropic", provedorNome: "Anthropic (API)", modelo: "claude-sonnet-5-5", nivel: "padrao", via: "api", estimativaUsd: 0.0603 }] }),
  };
  if (r[cmd]) return r[cmd]() as T;
  if (cmd === "executar_tarefa") {
    const p = (args as { pedido: { agenteId: string; executarEtapas: boolean } }).pedido;
    if (p.agenteId !== "orquestrador" || !p.executarEtapas) throw new Error("Prévia no navegador: execute pelo app.");
    await new Promise((r) => setTimeout(r, 6000));
    const base = { ...entregas[0], agenteId: "orquestrador", agenteNome: "Orquestrador", arquivos: [], custoUsd: 0 };
    const etapa = (indice: number, agenteId: string, agenteNome: string, pedido: string, status: string, arquivos: string[], resumo: string, erro: string | null = null) =>
      ({ indice, agenteId, agenteNome, pedido, status, arquivos, resumo, provedor: status === "nao-rodou" ? "" : "claude-cli", modelo: status === "nao-rodou" ? "" : "opus", via: "assinatura", custoUsd: 0, erro, caminhoRelatorio: status === "nao-rodou" ? "" : "C:/relatorio.md" });
    return {
      entrega: base, resposta: "# Plano: pet-desktop (gatinho)\n\n1. Arquiteto decide a stack.\n2. Back-end integra com o Windows.\n3. Front-end faz as animações.", avisos: [], erros: [], caminhoRelatorio: "C:/relatorio.md",
      etapas: [
        etapa(1, "arquiteto", "Arquiteto", "Escolher a stack (Tauri) e montar a estrutura de pastas e módulos.", "ok", ["docs/ADR-001-stack.md", "src-tauri/Cargo.toml"], "Stack Tauri 2 + Rust; janela transparente e click-through."),
        etapa(2, "backend", "Back-end", "Detectar a barra de tarefas e criar a janela transparente sempre no topo.", "ok", ["src-tauri/src/janela.rs", "src-tauri/src/barra.rs"], "Janela sobre a barra de tarefas, reage à mudança de resolução."),
        etapa(3, "frontend", "Front-end", "Desenhar o gato e as animações de andar, sentar e dormir.", "falhou", [], "", "Nenhuma IA concluiu a tarefa. Claude: limite da sessão atingido."),
        etapa(4, "revisor", "Revisor / QA", "Revisar o código e testar em dois monitores.", "nao-rodou", [], "", "Não rodou porque a etapa 3 falhou."),
      ],
    } as T;
  }
  return undefined as T;
}

import { invoke as invokeTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getVersion } from "@tauri-apps/api/app";
import { open as escolherPastaTauri } from "@tauri-apps/plugin-dialog";

// ---------- Types (mirror the back end) ----------
type Nivel = "economico" | "padrao" | "premium" | "auto";
interface Agente {
  id: string; nome: string; papel: string; descricao: string; promptSistema: string; nivel: Nivel;
  modelosPreferidos: string[]; palavrasChave: string[]; podeEscreverArquivos: boolean; pastaSaida: string;
  orcamentoMensalUsd: number | null; maxTokensSaida: number; ativo: boolean; preset: string | null; esforco?: string | null;
}
interface Projeto { id: string; nome: string; caminho: string; modeloProjeto: string; criadoEm: string; orcamentoMensalUsd: number | null; comandoTeste?: string | null; }
interface ResultadoTeste { comando: string; passou: boolean; codigo?: number | null; saida: string; duracaoMs: number; estourouTempo?: boolean; }
interface Ajustes { preferirAssinatura: boolean; usarLocal: boolean; orcamentoMensalUsd: number; maxContextoChars: number; obsidianAtivo: boolean; obsidianPasta: string; }
interface ModeloProjeto { id: string; nome: string; descricao: string; agentes: string[]; }
interface Geral { ajustes: Ajustes; projetos: Projeto[]; gastoMes: number; modelosProjeto: ModeloProjeto[]; presets: Agente[]; pastaDados: string; }
interface Provedor { id: string; nome: string; tipo: string; urlBase: string; envChave: string; precisaChave: boolean; local: boolean; siteChave: string; cli: { comando?: string } | null; }
interface StatusProvedor { provedor: Provedor; disponivel: boolean; motivo: string; temChaveSalva: boolean; cliInstalado: boolean; comandoInstalacao?: string | null; removivel?: boolean; }
interface Modelo { provedor: string; modelo: string; nome?: string; nivel: Nivel; precoEntrada: number; precoSaida: number; precoCache: number; ativo: boolean; }
interface Catalogo { versao: number; provedores: Provedor[]; modelos: Modelo[]; }
interface Rota { provedorId: string; provedorNome: string; modelo: string; nivel: Nivel; via: string; estimativaUsd: number; }
interface Plano { agenteId: string; agenteNome: string; nivel: Nivel | null; rotas: Rota[]; avisos: string[]; tokensEntradaEstimados: number; }
export interface Entrega {
  id: string; data: string; agenteId: string; agenteNome: string; tarefa: string; provedor: string; modelo: string; via: string;
  tokensEntrada: number; tokensSaida: number; tokensCache: number; custoUsd: number; arquivos: string[]; relatorio: string;
  resumo: string; status: string; duracaoMs?: number; nivel?: Nivel | null; etapaDe?: string | null; indiceEtapa?: number | null; teste?: ResultadoTeste | null;
  projetoId?: string; projetoNome?: string; caminhoRelatorio?: string;
}
interface ResultadoEtapa { indice: number; agenteId: string; agenteNome: string; pedido: string; status: string; arquivos: string[]; resumo: string; provedor: string; modelo: string; via: string; custoUsd: number; erro: string | null; caminhoRelatorio: string; }
interface Resultado { entrega: Entrega; resposta: string; avisos: string[]; erros: string[]; caminhoRelatorio: string; etapas?: ResultadoEtapa[]; }
interface Janela { nome: string; restante: number; reiniciaEm: string | null; }
interface ConsumoConta { provedor: string; conta?: string | null; plano?: string | null; janelas: Janela[]; nota?: string | null; erro?: string | null; }
interface Detalhe { projeto: Projeto; agentes: Agente[]; contexto: string; gastoMes: number; }

// ---------- Bridge (Tauri, or sample data when opened in a plain browser) ----------
const naTauri = "__TAURI_INTERNALS__" in window;
let demo: typeof import("./demo") | null = null;
const invoke = async <T,>(cmd: string, args?: Record<string, unknown>): Promise<T> =>
  naTauri ? invokeTauri<T>(cmd, args) : (demo ??= await import("./demo")).invoke<T>(cmd, args);
const openPath = (p: string) => (naTauri ? chamar<void>("abrir_caminho", { caminho: p }) : Promise.resolve(aviso(`Prévia: abriria ${p}`)));
const escolherPasta = (o: { directory: boolean; multiple: boolean }) => (naTauri ? escolherPastaTauri(o) : Promise.resolve("D:\\Projetos\\novo-projeto"));

// ---------- State ----------
let geral!: Geral;
let todas: Entrega[] = [];
let vista: "projeto" | "novo" | "painel" | "provedores" | "ajustes" = "painel";
let aba: "tarefa" | "agentes" | "contexto" | "entregas" = "tarefa";
let detalhe: Detalhe | null = null;
let listaProjeto: Entrega[] = [];
let arquivosProjeto: string[] = [];
let anexos = new Set<string>();
let ultimoResultado: Resultado | null = null;
let progresso: string[] = [];
let executando = false;
let catalogo: Catalogo | null = null;
let aberta: string | null = null;
let plano: Plano | null = null;
let consumo: ConsumoConta[] | null = null;
let lendoConsumo = false;
let esforcoTarefa = "";

// ---------- Theme: system (default), light, dark ----------
type Tema = "sistema" | "claro" | "escuro";
const temaAtual = (): Tema => (localStorage.getItem("tema") as Tema | null) ?? "sistema";
function aplicarTema(t: Tema) {
  localStorage.setItem("tema", t);
  if (t === "sistema") delete document.documentElement.dataset.tema;
  else document.documentElement.dataset.tema = t;
  document.querySelectorAll<HTMLElement>("button[data-tema]").forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.tema === t)));
}
aplicarTema(temaAtual());
const TEMAS: [Tema, string][] = [["sistema", "Sistema"], ["claro", "Claro"], ["escuro", "Escuro"]];
const botoesTema = () => TEMAS.map(([t, n]) => `<button type="button" data-tema="${t}" aria-pressed="${temaAtual() === t}">${n}</button>`).join("");

const ESFORCOS: [string, string][] = [["", "Do agente"], ["low", "Baixo"], ["medium", "Médio"], ["high", "Alto"], ["max", "Máximo"]];
const nomeEsforco = (v?: string | null) => (v === "xhigh" ? "Muito alto" : ESFORCOS.find(([k]) => k === (v ?? ""))?.[1] ?? v ?? "");

// ---------- Helpers ----------
const $ = <T extends HTMLElement>(sel: string) => document.querySelector(sel) as T;
const esc = (s: unknown) => String(s ?? "").replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]!);
const usd = (v: number) => `US$\u00a0${v.toLocaleString("pt-BR", { minimumFractionDigits: 2, maximumFractionDigits: v > 0 && v < 0.01 ? 4 : 2 })}`;
const num = (v: number) => v.toLocaleString("pt-BR");
const compacto = (v: number) => (v >= 1e6 ? `${(v / 1e6).toLocaleString("pt-BR", { maximumFractionDigits: 1 })} M` : v >= 1e4 ? `${Math.round(v / 1e3)} mil` : num(v));
const NIVEIS: Record<Nivel, string> = { economico: "Econômico", padrao: "Padrão", premium: "Premium", auto: "Auto (por tarefa)" };
const mesAtual = () => new Date().toISOString().slice(0, 7);
const nomeMes = () => new Date().toLocaleDateString("pt-BR", { month: "long", year: "numeric" });
const STATUS: Record<string, string> = { ok: "entregue", parcial: "parcial", falhou: "falhou", "nao-rodou": "não rodou" };

function quando(iso: string) {
  const d = new Date(iso);
  if (isNaN(+d)) return esc(iso.slice(0, 16));
  const hoje = new Date().toDateString() === d.toDateString();
  const hora = d.toLocaleTimeString("pt-BR", { hour: "2-digit", minute: "2-digit" });
  return hoje ? hora : `${d.toLocaleDateString("pt-BR", { day: "2-digit", month: "2-digit" })} ${hora}`;
}
function duracao(ms?: number) {
  if (!ms) return "–";
  const s = Math.round(ms / 1000);
  return s < 60 ? `${s} s` : `${Math.floor(s / 60)} min ${String(s % 60).padStart(2, "0")} s`;
}
// ---------- Mascots: every agent gets its own shape and colour, with eyes that blink ----------
type Forma = "circulo" | "quadrado" | "triangulo" | "losango" | "pilula" | "gota";
const VISUAL: Record<string, [Forma, string]> = {
  orquestrador: ["circulo", "#8b5cf6"], arquiteto: ["losango", "#f59e0b"], frontend: ["quadrado", "#ef4444"],
  backend: ["triangulo", "#3b82f6"], mobile: ["pilula", "#22c55e"], dados: ["losango", "#06b6d4"],
  devops: ["triangulo", "#f97316"], revisor: ["pilula", "#ec4899"], documentador: ["gota", "#14b8a6"],
  redator: ["gota", "#e11d48"], seo: ["circulo", "#84cc16"],
};
const FORMAS: Forma[] = ["circulo", "quadrado", "triangulo", "losango", "pilula", "gota"];
const CORES = ["#8b5cf6", "#ef4444", "#3b82f6", "#f59e0b", "#22c55e", "#ec4899", "#14b8a6", "#f97316", "#06b6d4"];
function hash(t: string) { let h = 7; for (const c of t) h = (h * 31 + c.charCodeAt(0)) >>> 0; return h; }
function mascote(a: { id: string; preset?: string | null } | null, tam = 32, extra = "") {
  if (!a || a.id === "auto") return `<span class="mascote auto ${extra}" style="--tam:${tam}px" aria-hidden="true">${icone("brilho")}</span>`;
  const h = hash(a.id);
  const [forma, cor] = VISUAL[a.preset ?? a.id] ?? VISUAL[a.id] ?? [FORMAS[h % FORMAS.length], CORES[h % CORES.length]];
  return `<span class="mascote ${forma} ${extra}" style="--tam:${tam}px;--cor:${cor};--atraso:${(h % 40) / 10}s" aria-hidden="true"><i></i><i></i></span>`;
}
const ICONES: Record<string, string> = {
  inicio: '<path d="M4 11.5 12 5l8 6.5V19a1 1 0 0 1-1 1h-4.5v-5h-5v5H5a1 1 0 0 1-1-1z"/>',
  pasta: '<path d="M3.5 7.5a2 2 0 0 1 2-2h4l2 2h7a2 2 0 0 1 2 2v7.5a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2z"/>',
  mais: '<path d="M12 5v14M5 12h14"/>',
  brilho: '<path d="M12 3.5c.6 3.9 2.6 5.9 6.5 6.5-3.9.6-5.9 2.6-6.5 6.5-.6-3.9-2.6-5.9-6.5-6.5 3.9-.6 5.9-2.6 6.5-6.5zM18.5 15.5c.3 1.6 1 2.3 2.5 2.5-1.5.3-2.2 1-2.5 2.5-.3-1.5-1-2.2-2.5-2.5 1.5-.2 2.2-.9 2.5-2.5z"/>',
  ajustes: '<path d="M4 7h10M18 7h2M4 17h4M12 17h8"/><circle cx="16" cy="7" r="2"/><circle cx="10" cy="17" r="2"/>',
  atualizar: '<path d="M19.5 12a7.5 7.5 0 1 1-2.2-5.3M19.5 4.5v4h-4"/>',
  enviar: '<path d="M12 19V5M6 11l6-6 6 6"/>',
  anexo: '<path d="M15.5 7.5 9 14a2 2 0 0 0 2.8 2.8l7-7a4 4 0 0 0-5.6-5.6l-7.2 7.2a6 6 0 0 0 8.5 8.5L20 14.4"/>',
  voltar: '<path d="M14.5 6 8.5 12l6 6"/>',
};
const icone = (n: string) => `<svg class="ic" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${ICONES[n] ?? ""}</svg>`;
const marca = `<span class="logo" aria-hidden="true">${mascote({ id: "orquestrador" }, 26)}</span>`;
const agentePorId = (id: string) => detalhe?.agentes.find((a) => a.id === id) ?? geral?.presets.find((a) => a.id === id) ?? { id, preset: id };


function aviso(texto: string, tipo: "ok" | "erro" | "" = "") {
  const el = $("#aviso");
  el.textContent = texto;
  el.className = `visivel ${tipo}`;
  clearTimeout((el as any)._t);
  (el as any)._t = setTimeout(() => (el.className = ""), tipo === "erro" ? 9000 : 3500);
}

async function chamar<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(cmd, args);
  } catch (e) {
    aviso(String(e), "erro");
    throw e;
  }
}

const gastoDe = (projetoId: string) => todas.filter((e) => e.projetoId === projetoId && e.data.startsWith(mesAtual())).reduce((s, e) => s + e.custoUsd, 0);

function regua(gasto: number, limite: number, classe: string) {
  if (!(limite > 0)) return "";
  const p = Math.min(100, (gasto / limite) * 100);
  return `<div class="${classe} ${p >= 80 ? "alto" : ""}" role="meter" aria-valuenow="${Math.round(p)}" aria-valuemin="0" aria-valuemax="100" title="${Math.round(p)}% do limite"><i style="width:${p}%"></i></div>`;
}

// ---------- Rail ----------
const PLANOS: Record<string, string> = { pro: "Pro", max: "Max", free: "Free", team: "Team", enterprise: "Enterprise" };
function quandoReinicia(iso?: string | null) {
  if (!iso) return "";
  const ms = +new Date(iso) - Date.now();
  if (isNaN(ms)) return "";
  if (ms <= 0) return "reiniciando agora";
  const min = Math.round(ms / 60000);
  if (min < 60) return `reinicia em ${min} min`;
  const h = Math.floor(min / 60);
  if (h < 48) return `reinicia em ${h} h ${String(min % 60).padStart(2, "0")} min`;
  return `reinicia ${new Date(iso).toLocaleDateString("pt-BR", { weekday: "short", day: "2-digit", month: "2-digit" })}`;
}
const pct = (v: number) => Math.round(Math.max(0, Math.min(100, v)));
function htmlContasTrilho() {
  let corpo: string;
  if (consumo === null) corpo = `<div class="nota-t">Lendo o consumo das contas…</div>`;
  else if (!consumo.length) corpo = `<div class="nota-t">Nenhuma conta conectada. <a href="#" data-vista="provedores">Conectar</a></div>`;
  else corpo = consumo.map((c) => {
    const janelas = c.janelas.slice(0, 2).map((j) => `<div class="janela-t"><span>${esc(j.nome)}</span><span class="pct">${pct(j.restante)}%</span>
      <div class="barra-uso ${j.restante < 20 ? "baixo" : ""}" role="meter" aria-label="${esc(j.nome)}: ${pct(j.restante)}% restante" aria-valuenow="${pct(j.restante)}" aria-valuemin="0" aria-valuemax="100"><i style="width:${pct(j.restante)}%"></i></div>
      ${j.reiniciaEm ? `<span class="quando">${quandoReinicia(j.reiniciaEm)}</span>` : ""}</div>`).join("");
    const nota = c.erro ? `<div class="nota-t">${esc(c.erro)}</div>` : !c.janelas.length && c.nota ? `<div class="nota-t">${esc(c.nota)}</div>` : "";
    return `<div class="conta-t"><div class="quem"><span>${esc(siglaIa(nomeProv(c.provedor)))}</span>${c.plano ? `<small>${esc(PLANOS[c.plano] ?? c.plano)}</small>` : ""}</div>${janelas}${nota}</div>`;
  }).join("");
  return `<div class="contas-trilho"><div class="topo"><span class="rotulo">Restante nas contas</span><button type="button" data-acao="atualizar-consumo" title="Ler o consumo de novo" aria-label="Atualizar consumo">${icone("atualizar")}</button></div>${corpo}</div>`;
}

function renderLateral() {
  const projetos = geral.projetos
    .map((p) => `<button class="item ${vista === "projeto" && detalhe?.projeto.id === p.id ? "ativo" : ""}" data-abrir="${p.id}" title="${esc(p.caminho)}"><span class="nome">${icone("pasta")}${esc(p.nome)}</span><span class="valor">${usd(gastoDe(p.id))}</span></button>`)
    .join("");
  const lim = geral.ajustes.orcamentoMensalUsd;
  const prontas = provedoresIa.filter((x) => x.disponivel).length;
  $("#lateral").innerHTML = `
    <div class="marca">${marca}Agentes Hub</div>
    <button class="item ${vista === "painel" ? "ativo" : ""}" data-vista="painel"><span class="nome">${icone("inicio")}Início</span><span class="valor">${todas.length ? `${todas.length} entregas` : ""}</span></button>
    <div class="secao">Projetos</div>
    ${projetos || '<div class="vazio-lateral">Nenhum projeto ainda.</div>'}
    <button class="item novo ${vista === "novo" ? "ativo" : ""}" data-vista="novo"><span class="nome">${icone("mais")}Novo projeto</span></button>
    <div class="secao">Configurar</div>
    ${atualizacao?.nova ? `<button class="item aviso-atualizacao" data-vista="ajustes" title="Abrir Ajustes para atualizar"><span class="nome">${icone("atualizar")}Nova versão ${esc(atualizacao.nova.versao)}</span><span class="valor">atualizar</span></button>` : ""}
    <button class="item ${vista === "ajustes" || vista === "provedores" ? "ativo" : ""}" data-vista="provedores"><span class="nome">${icone("ajustes")}Ajustes</span><span class="valor">${prontas ? `${prontas} IAs` : "conectar IA"}</span></button>
    ${htmlContasTrilho()}
    <div class="limite"><div class="rotulo">Gasto com API em ${esc(nomeMes())}</div>
      <div class="num">${usd(geral.gastoMes)}${lim > 0 ? ` <small>de ${usd(lim)}</small>` : " <small>sem limite</small>"}</div>
      ${regua(geral.gastoMes, lim, "regua")}</div>`;
}

async function carregarConsumo() {
  if (lendoConsumo) return;
  lendoConsumo = true;
  try {
    consumo = await invoke<ConsumoConta[]>("consumo_contas").catch(() => consumo ?? []);
  } finally {
    lendoConsumo = false;
  }
  renderLateral();
  $("#lateral").classList.add("enchendo");
  setTimeout(() => $("#lateral").classList.remove("enchendo"), 1200);
  for (const c of consumo ?? []) {
    const el = document.getElementById(`uso-${c.provedor}`);
    if (el) el.innerHTML = htmlUsoPapel(c.provedor);
  }
}

function htmlUsoPapel(id: string) {
  if (consumo === null) return `<span class="pequeno suave">Lendo o consumo…</span>`;
  const c = consumo.find((x) => x.provedor === id);
  if (!c) return "";
  if (c.erro) return `<span class="pequeno erro-txt">${esc(c.erro)}</span>`;
  const quem = [c.plano ? `Plano ${esc(PLANOS[c.plano] ?? c.plano)}` : "", c.conta ? esc(c.conta) : ""].filter(Boolean).join(" · ");
  return (quem ? `<div class="pequeno suave" style="grid-column:1/-1">${quem}</div>` : "") +
    (c.janelas.map((j) => `<div class="janela"><span>${esc(j.nome)}</span><b>${pct(j.restante)}% <span class="pequeno suave">restante</span></b>
      <div class="barra-uso ${j.restante < 20 ? "baixo" : ""}"><i style="width:${pct(j.restante)}%"></i></div><span class="quando">${quandoReinicia(j.reiniciaEm)}</span></div>`).join("") ||
      `<span class="pequeno suave">${esc(c.nota ?? "")}</span>`);
}

async function recarregarGeral() {
  geral = await chamar<Geral>("estado_geral");
  todas = await chamar<Entrega[]>("listar_entregas", { projetoId: null }).catch(() => []);
  renderLateral();
}

async function abrirProjeto(id: string) {
  detalhe = await chamar<Detalhe>("abrir_projeto", { id });
  vista = "projeto";
  anexos = new Set();
  ultimoResultado = null;
  plano = null;
  progresso = [];
  aberta = null;
  arquivosProjeto = await chamar<string[]>("listar_arquivos_projeto", { id }).catch(() => []);
  modeloTarefa = "";
  esforcoTarefa = "";
  agenteTarefa = "auto";
  await carregarIas();
  render();
}

// ---------- Views ----------
let telaAnterior = "";
async function render() {
  renderLateral();
  const c = $("#conteudo");
  const tela = `${vista}:${aba}:${detalhe?.projeto.id ?? ""}`;
  if (tela !== telaAnterior) {
    telaAnterior = tela;
    c.classList.remove("troca");
    void c.offsetWidth;
    c.classList.add("troca");
    c.scrollTop = 0;
  }
  if (vista === "novo") c.innerHTML = vistaNovo();
  else if (vista === "ajustes") c.innerHTML = vistaAjustes();
  else if (vista === "provedores") c.innerHTML = await vistaProvedores();
  else if (vista === "painel") c.innerHTML = vistaPainel();
  else if (vista === "projeto" && detalhe) c.innerHTML = await vistaProjeto();
  if (vista === "projeto" && aba === "tarefa") rolarConversa();
  if (aberta) carregarDetalhe(aberta);
}

/** A conversa abre na mensagem mais recente, como num chat. */
function rolarConversa() {
  const c = $("#conteudo");
  requestAnimationFrame(() => (c.scrollTop = c.scrollHeight));
}

function cabeca(titulo: string, sub: string, acoes = "") {
  return `<div class="cabeca"><div class="titulo"><h1>${titulo}</h1>${sub ? `<div class="sub">${sub}</div>` : ""}</div>${acoes ? `<div class="acoes">${acoes}</div>` : ""}</div>`;
}

function medidas(lista: Entrega[], gasto: number, limite: number | null) {
  const doMes = lista.filter((e) => e.data.startsWith(mesAtual()));
  const arquivos = doMes.reduce((s, e) => s + e.arquivos.length, 0);
  const tokens = doMes.reduce((s, e) => s + e.tokensEntrada + e.tokensCache + e.tokensSaida, 0);
  const ok = doMes.filter((e) => e.status === "ok").length;
  return `<div class="medidas">
    <div class="medida"><span class="rotulo">Entregas no mês</span><b>${doMes.length} <small>${ok} entregues</small></b></div>
    <div class="medida"><span class="rotulo">Arquivos</span><b>${arquivos}</b></div>
    <div class="medida"><span class="rotulo">Tokens</span><b>${compacto(tokens)}</b></div>
    <div class="medida"><span class="rotulo">Gasto${limite ? " e limite" : ""}</span><b>${usd(gasto)}${limite ? ` <small>de ${usd(limite)}</small>` : ""}</b>${limite ? regua(gasto, limite, "regua-papel") : ""}</div>
  </div>`;
}


function tabelaEntregas(lista: Entrega[], comProjeto: boolean) {
  const cols = comProjeto ? 10 : 9;
  let diaAnterior = "";
  const linhas = lista.slice(0, 400).map((e, i) => {
    const n = lista.length - i;
    const d = new Date(e.data);
    const dia = isNaN(+d) ? e.data.slice(0, 10) : d.toDateString();
    const hoje = dia === new Date().toDateString();
    const barra = dia !== diaAnterior
      ? `<tr class="barra ${hoje ? "hoje" : ""}"><td colspan="${cols}">${hoje ? "Hoje" : isNaN(+d) ? esc(dia) : d.toLocaleDateString("pt-BR", { weekday: "long", day: "2-digit", month: "long" })}</td></tr>`
      : "";
    diaAnterior = dia;
    const nivel: Nivel = e.nivel && e.nivel !== "auto" ? e.nivel : "padrao";
    const id = esc(e.id);
    return `${barra}<tr class="clicavel ${aberta === e.id ? "aberta" : ""}" data-entrega="${id}" tabindex="0" aria-expanded="${aberta === e.id}">
      <td class="n"><span class="num-entrega">${n}</span>${quando(e.data)}</td>
      ${comProjeto ? `<td class="trunca col-projeto" style="width:11%" title="${esc(e.projetoNome)}">${esc(e.projetoNome)}</td>` : ""}
      <td class="quem">${mascote(agentePorId(e.agenteId), 28)}<span>${esc(e.agenteNome)}</span></td>
      <td class="entrega" title="${esc(e.tarefa)}"><span class="duas-linhas">${esc((e.resumo || e.tarefa).replace(/^[-•\s]*(Entregue:\s*)?/i, ""))}</span>${comProjeto ? `<div class="pequeno suave so-estreito">${esc(e.projetoNome)}</div>` : ""}</td>
      <td class="r col-opcional">${e.arquivos.length || "–"}</td>
      <td class="ia" title="${esc(e.provedor)} · ${esc(e.modelo)} (${esc(e.via)})">${esc(nomeModelo(e.provedor, e.modelo))} <span class="nivel ${nivel}">${NIVEIS[nivel]}</span><div class="pequeno suave">${esc(siglaIa(nomeProv(e.provedor)))} · ${esc(textoVia(e.provedor, e.via))}</div></td>
      <td class="r col-opcional">${duracao(e.duracaoMs)}</td>
      <td class="r col-tokens">${num(e.tokensEntrada + e.tokensCache + e.tokensSaida)}</td>
      <td class="r" style="font-weight:600">${usd(e.custoUsd)}</td>
      <td><span class="status ${esc(e.status)}">${STATUS[e.status] ?? esc(e.status)}</span></td></tr>
      ${aberta === e.id ? `<tr class="detalhe"><td colspan="${cols}" id="detalhe-${id}"><div class="detalhe-corpo"><pre>Carregando relatório…</pre><div class="detalhe-lado"></div></div></td></tr>` : ""}`;
  }).join("");
  return `<table class="tabela"><thead><tr><th>Quando</th>${comProjeto ? '<th class="col-projeto">Projeto</th>' : ""}<th>Agente</th><th>Entrega</th><th class="r col-opcional">Arq.</th><th>IA</th><th class="r col-opcional">Duração</th><th class="r col-tokens">Tokens</th><th class="r">Custo</th><th>Status</th></tr></thead><tbody>${linhas}</tbody></table>`;
}

function vazioEntregas(temProjeto: boolean) {
  return `<div class="vazio"><div class="turma">${["frontend", "backend", "arquiteto"].map((id) => mascote({ id }, 46)).join("")}</div>
    <div><h3>Nenhuma entrega ainda</h3>
      <p class="suave">Cada tarefa que um agente concluir aparece aqui: quem fez, com qual IA, quanto tempo levou e quanto custou.</p>
      ${temProjeto ? `<button data-vista="projeto-recente">Escrever uma tarefa</button>` : ""}</div></div>`;
}

function guiaInicio() {
  const temIa = provedoresIa.some((x) => x.disponivel);
  const temProjeto = geral.projetos.length > 0;
  const temEntrega = todas.length > 0;
  if (temIa && temProjeto && temEntrega) return "";
  const passos: [boolean, string, string, string][] = [
    [temIa, "Conecte uma IA", "Entre com a conta que você já paga (Claude, Gemini) ou use os modelos grátis do OpenCode.", `<button class="sec" data-vista="provedores">Conectar IAs</button>`],
    [temProjeto, "Crie um projeto", "Escolha a pasta do projeto. Ele já vem com um time de agentes pronto.", `<button class="sec" data-vista="novo">Criar projeto</button>`],
    [temEntrega, "Peça a primeira tarefa", "Escreva o que precisa. O agente certo faz e grava os arquivos na pasta do projeto.", `<button data-vista="projeto-recente" ${temProjeto ? "" : "disabled"}>Escrever tarefa</button>`],
  ];
  const atual = passos.findIndex((p) => !p[0]);
  return `<section class="guia" aria-label="Comece aqui">${passos.map(([feito, titulo, texto, botao], i) =>
    `<div class="passo ${feito ? "feito" : ""} ${i === atual ? "atual" : ""}"><div class="num-passo">${i + 1}</div><h3>${titulo}</h3><p>${texto}</p>${botao}</div>`).join("")}</section>`;
}

function vistaPainel() {
  const lim = geral.ajustes.orcamentoMensalUsd;
  const acao = geral.projetos.length ? `<button data-vista="projeto-recente">Nova tarefa</button>` : `<button data-vista="novo">Novo projeto</button>`;
  return `${cabeca("Início", `${esc(nomeMes())} · ${geral.projetos.length} projeto${geral.projetos.length === 1 ? "" : "s"} · tudo o que os agentes entregaram`, acao)}
    ${guiaInicio()}
    ${medidas(todas, geral.gastoMes, lim > 0 ? lim : null)}
    ${todas.length ? tabelaEntregas(todas, true) : vazioEntregas(geral.projetos.length > 0)}`;
}

function vistaNovo() {
  const opcoes = geral.modelosProjeto.map((m) => `<option value="${m.id}">${esc(m.nome)}: ${esc(m.descricao)}</option>`).join("");
  return `${cabeca("Novo projeto", "Escolha uma pasta, nova ou existente. O projeto já nasce com um time de agentes usando as IAs mais fortes que você conectou.")}
    <div class="form">
      <label for="np-nome">Nome</label><input id="np-nome" placeholder="Ex.: Loja online" />
      <label for="np-pasta">Pasta</label>
      <div class="linha"><input id="np-pasta" placeholder="D:\\Projetos\\minha-loja" /><button class="sec fixo" data-acao="escolher-pasta">Escolher pasta…</button></div>
      <label for="np-modelo">Time de agentes</label><select id="np-modelo">${opcoes}</select>
      <div id="np-agentes" class="pequeno suave" style="margin-top:6px"></div>
      <label for="np-contexto">Sobre o projeto (opcional)</label>
      <textarea id="np-contexto" placeholder="Objetivo, tecnologias, regras de estilo. Todo agente lê isto: mantenha curto."></textarea>
      <div class="botoes"><button data-acao="criar-projeto">Criar projeto</button></div>
      <p class="pequeno suave" style="margin-top:14px">Se a pasta já tiver agentes do Agentes Hub, eles são mantidos.</p>
    </div>`;
}

interface NovaVersao { versao: string; notas: string; pagina: string; instalador: string | null; tamanho: number; publicada: string; }
interface VerificacaoAtualizacao { atual: string; nova: NovaVersao | null; }
let atualizacao: VerificacaoAtualizacao | null = null;
let versaoApp = "";
let estadoAtualizacao: "" | "verificando" | "baixando" | "erro" = "";
let erroAtualizacao = "";
/** Procura versão nova. Silenciosa ao abrir o app; com aviso quando a pessoa clica. */
async function verificarAtualizacao(silencioso: boolean) {
  if (estadoAtualizacao === "verificando" || estadoAtualizacao === "baixando") return;
  estadoAtualizacao = "verificando";
  if (!silencioso) desenharAtualizacao();
  try {
    atualizacao = await invoke<VerificacaoAtualizacao>("verificar_atualizacao");
    estadoAtualizacao = "";
    if (!silencioso) aviso(atualizacao.nova ? `Versão ${atualizacao.nova.versao} disponível.` : "Você já está na versão mais recente.", "ok");
  } catch (e) {
    estadoAtualizacao = silencioso ? "" : "erro";
    erroAtualizacao = String(e);
  }
  desenharAtualizacao();
  renderLateral();
}
function htmlAtualizacao() {
  const atual = atualizacao?.atual ?? versaoApp;
  const n = atualizacao?.nova;
  const botao = `<button class="sec" data-acao="verificar-atualizacao" ${estadoAtualizacao === "verificando" ? 'disabled class="ocupado"' : ""}>${estadoAtualizacao === "verificando" ? "Verificando…" : "Verificar atualização"}</button>`;
  let corpo = "";
  if (n) {
    const tam = n.tamanho ? ` (${(n.tamanho / 1048576).toFixed(1).replace(".", ",")} MB)` : "";
    corpo = `<div class="nova-versao"><b>Versão ${esc(n.versao)} disponível</b><span class="pequeno suave">Você está na ${esc(atual)}.</span>
      ${n.notas ? `<details class="avancado"><summary>O que mudou</summary><pre class="resposta notas-versao">${esc(n.notas)}</pre></details>` : ""}
      <div class="botoes">${n.instalador ? `<button data-acao="instalar-atualizacao" ${estadoAtualizacao === "baixando" ? "disabled" : ""}>${estadoAtualizacao === "baixando" ? "Baixando…" : `Baixar e instalar${tam}`}</button>` : ""}
        <button class="sec" data-url="${esc(n.pagina)}">Ver a página da versão</button></div>
      <p class="pequeno suave">O Hub baixa o instalador oficial da página de versões do GitHub, abre o instalador e fecha. Seus projetos, ajustes e contas continuam.</p></div>`;
  } else if (estadoAtualizacao === "erro") {
    corpo = `<div class="avisos">${esc(erroAtualizacao)}</div>`;
  } else if (atualizacao) {
    corpo = `<p class="pequeno suave">Você está na versão mais recente.</p>`;
  }
  return `<div class="linha-versao"><span>Versão instalada: <b>${esc(atual)}</b></span>${botao}</div>${corpo}`;
}
function desenharAtualizacao() {
  const el = document.getElementById("atualizacao");
  if (el) el.innerHTML = htmlAtualizacao();
}

function vistaAjustes() {
  const a = geral.ajustes;
  return `${cabeca("Ajustes", "Aparência, como a IA de cada tarefa é escolhida e quanto pode gastar.")}${abasAjustes()}
    <div class="form">
      <h2>Aparência</h2>
      <div class="esforcos" role="group" aria-label="Tema" style="max-width:420px">${botoesTema()}</div>
      <div class="ajuda">“Sistema” segue o modo claro ou escuro do Windows.</div>
      <h2>Escolha da IA</h2>
      <label class="check"><input type="checkbox" id="aj-assinatura" ${a.preferirAssinatura ? "checked" : ""}> Usar primeiro as contas que você já paga e os modelos grátis (Claude, Gemini, OpenCode)</label>
      <label class="check"><input type="checkbox" id="aj-local" ${a.usarLocal ? "checked" : ""}> Usar modelos locais do Ollama (grátis) nas tarefas econômicas</label>
      <h2>Limites</h2>
      <div class="linha">
        <div><label for="aj-orcamento">Limite de gasto por mês (US$, 0 = sem limite)</label><input id="aj-orcamento" type="number" min="0" step="1" value="${a.orcamentoMensalUsd}"></div>
        <div><label for="aj-contexto">Máx. de caracteres de contexto por tarefa</label><input id="aj-contexto" type="number" min="2000" step="1000" value="${a.maxContextoChars}"></div>
      </div>
      <h2>Obsidian</h2>
      <label class="check"><input type="checkbox" id="aj-obs" ${a.obsidianAtivo ? "checked" : ""}> Anotar cada entrega na nota do projeto</label>
      <label for="aj-obs-pasta">Pasta das notas de projeto</label><input id="aj-obs-pasta" value="${esc(a.obsidianPasta)}" placeholder="…\\Obsidian Vault\\projetos">
      <div class="botoes"><button data-acao="salvar-ajustes">Salvar ajustes</button></div>
      <h2>Atualizações</h2>
      <div id="atualizacao">${htmlAtualizacao()}</div>
      <p class="pequeno suave" style="margin-top:16px">Dados do app em <code>${esc(geral.pastaDados)}</code>. As chaves de API ficam no Gerenciador de Credenciais do Windows.</p>
    </div>`;
}

/** CLIs de modelos grátis também entram como "assinatura" no back-end; aqui dizemos o que é. */
const textoVia = (prov: string, via: string) => (via === "assinatura" && /gr[aá]tis/i.test(nomeProv(prov)) ? "grátis" : via);
interface ItemRegistro { id: string; nome: string; descricao: string; versao: string; adicionado: boolean; precisaNode: boolean; }
let registroAcp: ItemRegistro[] | null = null;
function desenharRegistro() {
  const alvo = document.getElementById("lista-registro");
  if (!alvo || !registroAcp) return;
  const q = (document.getElementById("reg-busca") as HTMLInputElement | null)?.value.trim().toLowerCase() ?? "";
  const itens = registroAcp.filter((a) => !q || `${a.nome} ${a.descricao}`.toLowerCase().includes(q));
  alvo.innerHTML = itens.map((a) => `<div class="item-registro"><div><b>${esc(a.nome)}</b> <span class="pequeno suave">${esc(a.versao)}${a.precisaNode ? " · precisa do Node.js" : ""}</span><div class="pequeno suave">${esc(a.descricao)}</div></div>${a.adicionado ? `<span class="pequeno suave">já está no Hub</span>` : `<button class="mini sec" data-acao="registro-adicionar" data-id="${esc(a.id)}" data-nome="${esc(a.nome)}">Adicionar</button>`}</div>`).join("") || `<p class="pequeno suave">Nada encontrado.</p>`;
}
document.addEventListener("input", (e) => { if ((e.target as HTMLElement).id === "reg-busca") desenharRegistro(); });
interface VerificacaoAcp { pronto: boolean; login?: boolean; modelos?: number; esforcos?: string[]; motivo?: string; }
const verificarAcp = (id: string) => chamar<VerificacaoAcp>("verificar_acp", { provedor: id }).catch((e) => { aviso(String(e), "erro"); return null; });
const tipoDe = (id: string) => provedoresIa.find((x) => x.provedor.id === id)?.provedor.tipo;

/** IAs sendo instaladas ou esperando login; o Hub confere de tempos em tempos até ficarem prontas. */
const acompanhando = new Map<string, "instalar" | "login">();
function acompanhar(id: string, etapa: "instalar" | "login") {
  acompanhando.set(id, etapa);
  if (vista === "provedores") render();
  const fim = Date.now() + 15 * 60_000;
  const conferir = async () => {
    if (acompanhando.get(id) !== etapa) return;
    // Agente ACP: o login só se confirma abrindo uma sessão com ele.
    if (etapa === "login" && tipoDe(id) === "acp") await verificarAcp(id);
    const lista = await chamar<StatusProvedor[]>("status_provedores").catch(() => [] as StatusProvedor[]);
    const s = lista.find((x) => x.provedor.id === id);
    const pronto = etapa === "instalar" ? s?.cliInstalado : s?.disponivel;
    if (s && pronto) {
      acompanhando.delete(id);
      provedoresIa = lista;
      if (etapa === "instalar" && s.provedor.tipo === "acp") {
        const r = await verificarAcp(id);
        aviso(r?.pronto ? `${s.provedor.nome}: instalado e pronto, ${r.modelos} modelo(s).` : `${s.provedor.nome}: instalado. Agora clique em Entrar na conta.`, "ok");
        provedoresIa = await chamar<StatusProvedor[]>("status_provedores");
      } else if (etapa === "instalar" && !s.disponivel) aviso(`${s.provedor.nome}: instalado. Agora clique em Entrar na conta.`, "ok");
      else aviso(`${s.provedor.nome}: pronto para usar.`, "ok");
      if (s.disponivel) carregarConsumo();
      renderLateral();
      if (vista === "provedores") render();
      return;
    }
    if (Date.now() > fim) {
      acompanhando.delete(id);
      aviso(`${s?.provedor.nome ?? id}: não terminou. Veja a janela que abriu e tente de novo.`, "erro");
      if (vista === "provedores") render();
      return;
    }
    setTimeout(conferir, etapa === "login" && tipoDe(id) === "acp" ? 8000 : 3000);
  };
  setTimeout(conferir, 3000);
}
const abasAjustes = () => `<div class="abas" role="tablist" aria-label="Ajustes">${([["provedores", "IAs e contas"], ["ajustes", "Aparência e gastos"]] as const)
  .map(([v, n]) => `<button role="tab" aria-selected="${vista === v}" class="${vista === v ? "ativo" : ""}" data-vista="${v}">${n}</button>`).join("")}</div>`;
/** IAs que entram pela conta (programa instalado), e não por chave de API. */
const eConta = (p: Provedor) => p.tipo === "cli" || p.tipo === "acp";
const grupoIa = (s: StatusProvedor) =>
  s.provedor.id === "opencode" || s.provedor.local ? "gratis" : eConta(s.provedor) ? (s.disponivel ? "conta" : "agentes") : "api";
async function vistaProvedores() {
  const lista = await chamar<StatusProvedor[]>("status_provedores");
  provedoresIa = lista;
  catalogo = await chamar<Catalogo>("obter_catalogo");
  const linha = (s: StatusProvedor) => {
    const p = s.provedor;
    const n = catalogo!.modelos.filter((m) => m.ativo && m.provedor === p.id).length;
    const estado = s.disponivel ? `<span class="status ok">pronto${n ? ` · ${n} modelos` : ""}</span>` : `<span class="status parcial">${esc(s.motivo)}</span>`;
    let acao = "";
    if (eConta(p)) {
      const esperando = acompanhando.get(p.id);
      if (esperando) {
        acao = `<span class="pequeno espera"><span class="giro" aria-hidden="true"></span>${esperando === "instalar" ? "Instalando… termine na janela do PowerShell" : "Esperando o login… termine na janela que abriu"}</span>`;
      } else if (!s.cliInstalado) {
        acao = s.comandoInstalacao
          ? `<button class="mini" data-acao="instalar" data-id="${p.id}">Instalar</button><span class="pequeno suave">${p.tipo === "acp" ? "Baixa a versão oficial do registro ACP" : `Roda o instalador oficial: <code>${esc(s.comandoInstalacao)}</code>`}</span>`
          : `<span class="pequeno suave">Instale o programa <code>${esc(p.cli?.comando)}</code> para usar esta conta.</span>`;
      } else if (p.id === "opencode") {
        acao = `<span class="pequeno suave">Não precisa de login.</span>`;
      } else {
        acao = s.disponivel
          ? `<button class="mini sec" data-acao="sair" data-id="${p.id}">Sair da conta</button>`
          : `<button class="mini" data-acao="login" data-id="${p.id}">Entrar na conta</button>`;
        if (p.tipo === "acp") acao += `<button class="mini sec" data-acao="verificar" data-id="${p.id}">${s.disponivel ? "Atualizar modelos" : "Já entrei, conferir"}</button>`;
      }
    } else if (p.precisaChave) {
      acao = `<input type="password" id="chave-${p.id}" aria-label="Chave de ${esc(p.nome)}" placeholder="${s.temChaveSalva ? "Chave salva: cole outra para trocar" : `Cole a chave${p.envChave ? ` (ou defina ${p.envChave})` : ""}`}">
        <button class="mini" data-acao="salvar-chave" data-id="${p.id}">Salvar</button>
        ${s.temChaveSalva ? `<button class="mini perigo" data-acao="apagar-chave" data-id="${p.id}">Apagar</button>` : ""}
        ${p.siteChave ? `<a href="#" data-url="${esc(p.siteChave)}">Onde pegar</a>` : ""}`;
    } else if (p.local) {
      acao = `<span class="pequeno suave">Abra o Ollama e baixe um modelo, ex.: <code>ollama pull qwen2.5:1.5b</code></span>`;
    }
    const busca = (eConta(p) ? "" : `<button class="mini sec" data-acao="buscar-modelos" data-id="${p.id}">Ver modelos</button>`) +
      (s.removivel ? `<button class="mini perigo" data-acao="remover-provedor" data-id="${p.id}">Remover</button>` : "");
    const uso = grupoIa(s) === "conta" && s.disponivel ? `<div class="uso-papel" id="uso-${p.id}">${htmlUsoPapel(p.id)}</div>` : "";
    return `<div class="prov"><div><div class="nome">${esc(p.nome)}</div><div class="estado">${estado}</div></div><div class="tipo">${({ conta: "Conta", agentes: "Conta", gratis: "Grátis", api: "API" } as Record<string, string>)[grupoIa(s)]}</div><div class="acao">${acao}</div><div>${busca}</div>${uso}</div>`;
  };
  const visiveis = lista.filter((s) => s.provedor.id !== "gemini-cli" || s.disponivel);
  const secao = (g: string, titulo: string, texto: string) => {
    const itens = visiveis.filter((s) => grupoIa(s) === g);
    return itens.length ? `<section class="grupo-ias"><h2>${titulo}</h2><p>${texto}</p>${itens.map(linha).join("")}</section>` : "";
  };
  const provOpts = catalogo.provedores.map((p) => `<option value="${p.id}">${esc(p.nome)}</option>`).join("");
  const modelos = catalogo.modelos.map((m, i) => `<tr>
      <td><input type="checkbox" data-cat="${i}" data-campo="ativo" ${m.ativo ? "checked" : ""} aria-label="Ativo"></td>
      <td><i class="chip ${m.nivel}"></i></td>
      <td>${esc(siglaIa(nomeProv(m.provedor)))}</td><td><input data-cat="${i}" data-campo="nome" value="${esc(m.nome ?? "")}" placeholder="${esc(m.modelo)}" aria-label="Nome"></td><td><input data-cat="${i}" data-campo="modelo" value="${esc(m.modelo)}" aria-label="Id do modelo"></td>
      <td><select data-cat="${i}" data-campo="nivel" aria-label="Nível">${(["economico", "padrao", "premium"] as Nivel[]).map((n) => `<option value="${n}" ${m.nivel === n ? "selected" : ""}>${NIVEIS[n]}</option>`).join("")}</select></td>
      <td><input type="number" step="0.01" data-cat="${i}" data-campo="precoEntrada" value="${m.precoEntrada}" aria-label="Preço de entrada"></td>
      <td><input type="number" step="0.01" data-cat="${i}" data-campo="precoSaida" value="${m.precoSaida}" aria-label="Preço de saída"></td>
      <td><input type="number" step="0.001" data-cat="${i}" data-campo="precoCache" value="${m.precoCache}" aria-label="Preço de cache"></td>
      <td class="r"><button class="mini perigo" data-acao="cat-remover" data-i="${i}">Remover</button></td></tr>`).join("");
  return `${cabeca("Ajustes", "Conecte pelo menos uma IA. Contas e modelos grátis não cobram por tarefa; chaves de API cobram por uso.",
      `<button class="sec" data-acao="atualizar-modelos">Atualizar modelos</button><button class="sec" data-acao="atualizar-consumo">Atualizar consumo</button>`)}${abasAjustes()}
    ${secao("conta", "Contas conectadas", "Já instaladas e com login: o Hub usa o limite do seu plano. Aqui você vê quanto ainda resta e quando reinicia.")}
    ${secao("agentes", "Outros agentes", "Claude, Gemini, ChatGPT, Copilot, Cursor, Grok, Kimi e outros: cada um usa a própria conta. Instale, entre na conta e ele sobe para Contas conectadas, com todos os modelos e níveis de esforço dele.")}
    ${secao("gratis", "Grátis", "Modelos gratuitos do OpenCode e modelos locais do Ollama. Bons para tarefas simples ou como reserva.")}
    ${secao("api", "Chaves de API (pago por uso)", "Opcional. Cada tarefa paga mostra o custo no histórico, e você pode pôr um limite por mês em Ajustes.")}
    <section class="grupo-ias"><h2>Mais agentes do registro ACP</h2><p>O registro oficial tem dezenas de agentes (Amp, Goose, Junie, Qoder, Kilo…). Adicione os que quiser e instale como os outros.</p>
      <div class="linha" style="max-width:640px"><input id="reg-busca" placeholder="Buscar no registro" aria-label="Buscar no registro"><button class="sec fixo" data-acao="ver-registro">Ver agentes</button></div>
      <div id="lista-registro" class="lista-registro"></div></section>
    <section class="grupo-ias"><h2>Provedor personalizado</h2><p>Seu próprio endereço de modelos, com API compatível com a da OpenAI (LM Studio, vLLM, um servidor da empresa…).</p>
      <div class="linha" style="max-width:900px"><input id="cu-nome" placeholder="Nome" aria-label="Nome do provedor"><input id="cu-url" placeholder="https://servidor/v1" aria-label="Endereço da API"><input id="cu-chave" type="password" placeholder="Chave (se precisar)" aria-label="Chave"><button class="fixo" data-acao="custom-adicionar">Adicionar</button></div></section>
    <details class="avancado" id="det-catalogo"><summary>Catálogo de modelos e preços (avançado)</summary>
    <p class="pequeno suave" style="margin-top:10px">Preço em US$ por milhão de tokens: estimativas, confira no site de cada provedor. Modelos de conta, grátis e locais custam zero.</p>
    <table class="catalogo"><thead><tr><th>Ativo</th><th></th><th>IA</th><th>Nome</th><th>Id do modelo</th><th>Nível</th><th>Entrada</th><th>Saída</th><th>Cache</th><th></th></tr></thead><tbody>${modelos}</tbody></table>
    <div class="linha" style="margin-top:14px;max-width:820px"><select id="cat-prov" class="fixo" style="width:220px" aria-label="Provedor">${provOpts}</select><input id="cat-modelo" list="lista-modelos" placeholder="id do modelo" aria-label="Id do modelo"><datalist id="lista-modelos"></datalist><button class="sec fixo" data-acao="cat-adicionar">Adicionar modelo</button></div>
    <div class="botoes"><button data-acao="cat-salvar">Salvar catálogo</button><button class="sec" data-acao="cat-restaurar">Restaurar padrão</button></div></details>`;
}

async function vistaProjeto() {
  const d = detalhe!;
  const lim = d.projeto.orcamentoMensalUsd;
  const sub = `${esc(d.projeto.caminho)} · gasto no mês ${usd(d.gastoMes)}${lim ? ` de ${usd(lim)}` : ""}`;
  if (aba === "tarefa") {
    listaProjeto = await chamar<Entrega[]>("listar_entregas", { projetoId: d.projeto.id }).catch(() => listaProjeto);
    return `<div class="pagina-conversa">${cabeca(esc(d.projeto.nome), sub,
      `<button class="sec" data-acao="abrir-pasta">${icone("pasta")}Abrir pasta</button><button class="sec" data-aba="agentes">${icone("ajustes")}Configurar projeto</button>`)}
      ${vistaTarefa()}</div>`;
  }
  // Configurações do projeto: fora da conversa.
  const nomes = { agentes: `Time de agentes · ${d.agentes.length}`, contexto: "Sobre o projeto", entregas: "Histórico" };
  const abas = (Object.keys(nomes) as (keyof typeof nomes)[]).map((a) => `<button role="tab" aria-selected="${aba === a}" class="${aba === a ? "ativo" : ""}" data-aba="${a}">${nomes[a]}</button>`).join("");
  let corpo = "";
  if (aba === "agentes") corpo = vistaAgentes();
  else if (aba === "contexto") corpo = htmlComandoTeste() + `<div class="form"><p class="suave">Descreva o projeto: objetivo, tecnologias, regras de estilo. Todo agente lê isto antes de cada tarefa; curto e objetivo sai mais barato.</p><textarea id="ctx" aria-label="Sobre o projeto" style="min-height:360px">${esc(d.contexto)}</textarea><div class="botoes"><button data-acao="salvar-contexto">Salvar contexto</button></div></div>`;
  else {
    listaProjeto = await chamar<Entrega[]>("listar_entregas", { projetoId: d.projeto.id }).catch(() => []);
    corpo = medidas(listaProjeto, d.gastoMes, d.projeto.orcamentoMensalUsd) + (listaProjeto.length ? tabelaEntregas(listaProjeto, false) : vazioEntregas(true));
  }
  return `<button class="link voltar" data-aba="tarefa">${icone("voltar")}Voltar à conversa</button>
    ${cabeca(`Configurar ${esc(d.projeto.nome)}`, sub,
    `<button class="sec" data-acao="abrir-pasta">Abrir pasta</button><button class="sec" data-acao="orcamento-projeto">${lim ? `Limite ${usd(lim)}` : "Definir limite"}</button><button class="perigo" data-acao="remover-projeto">Remover da lista</button>`)}
    <div class="abas" role="tablist">${abas}</div>${corpo}`;
}

function htmlPlano() {
  if (!plano) return `<p class="pequeno suave" style="margin:0">Opcional: clique em <b>Ver quem vai fazer</b> para saber, antes de rodar, qual agente e quais IAs vão atender (em ordem) e quanto deve custar.</p>`;
  const rotas = plano.rotas.map((r, i) => `<li><span class="n">${i + 1}</span><span>${esc(nomeModelo(r.provedorId, r.modelo))} · ${esc(siglaIa(r.provedorNome))} <span class="via">${esc(textoVia(r.provedorId, r.via))}, ${NIVEIS[r.nivel]}</span></span><span>${usd(r.estimativaUsd)}</span></li>`).join("");
  return `<div class="pequeno" style="margin-bottom:8px">Agente <b>${esc(plano.agenteNome)}</b> · nível ${plano.nivel ? NIVEIS[plano.nivel] : "–"} · ~${num(plano.tokensEntradaEstimados)} tokens de entrada</div>
    <ol class="rotas">${rotas}</ol>${plano.avisos.length ? `<div class="avisos">${plano.avisos.map((a) => `<div>${esc(a)}</div>`).join("")}</div>` : ""}`;
}

function htmlProgresso() {
  return progresso.map((p, i) => `<li class="${executando && i === progresso.length - 1 ? "atual" : ""}${p.startsWith("Etapa ") ? " linha-etapa" : ""}">${esc(p)}</li>`).join("");
}
/* ===== Estimativa de tempo: mediana do que cada agente levou antes ===== */
let inicioExecucao = 0;
let inicioEtapa = 0;
let relogio = 0;
function mediana(xs: number[]) {
  if (!xs.length) return 0;
  const o = [...xs].sort((a, b) => a - b);
  return o[Math.floor(o.length / 2)];
}
function tempoTipico(agenteId?: string) {
  const base = [...todas, ...listaProjeto].filter((e) => (e.duracaoMs ?? 0) > 0 && e.status !== "falhou");
  const doAgente = agenteId ? base.filter((e) => e.agenteId === agenteId).map((e) => e.duracaoMs!) : [];
  return doAgente.length >= 2 ? mediana(doAgente) : mediana(base.map((e) => e.duracaoMs!));
}
const agentePorNome = (nome: string) => detalhe?.agentes.find((a) => a.nome === nome.trim());
const minSeg = (ms: number) => { const t = Math.round(ms / 1000); return `${Math.floor(t / 60)}:${String(t % 60).padStart(2, "0")}`; };
const aprox = (ms: number) => (ms < 60000 ? `~${Math.max(10, Math.round(ms / 10000) * 10)} s` : `~${Math.round(ms / 60000)} min`);

function textoTempo() {
  if (!executando || !inicioExecucao) return "";
  const agora = Date.now();
  const decorrido = agora - inicioExecucao;
  const etapa = [...progresso].reverse().map((p) => /^Etapa (\d+) de (\d+) · ([^:]+)/.exec(p)).find(Boolean);
  let falta = 0;
  if (etapa) {
    const [i, n] = [Number(etapa[1]), Number(etapa[2])];
    const atual = tempoTipico(agentePorNome(etapa[3])?.id);
    falta = Math.max(0, atual - (agora - inicioEtapa)) + (n - i) * tempoTipico();
  } else {
    const quem = [...progresso].reverse().map((p) => /^(.+?) vai cuidar da tarefa/.exec(p)).find(Boolean);
    const id = quem ? agentePorNome(quem[1])?.id : agenteTarefa !== "auto" ? agenteTarefa : undefined;
    const tipico = tempoTipico(id);
    if (!tipico) return `Decorrido ${minSeg(decorrido)} · ainda sem histórico para estimar`;
    falta = tipico - decorrido;
    if (falta < 0) return `Decorrido ${minSeg(decorrido)} · já passou do tempo típico (${aprox(tipico)}), deve estar perto`;
  }
  return `Decorrido ${minSeg(decorrido)} · faltam ${falta < 10000 ? "poucos segundos" : aprox(falta)}${etapa ? " para o plano todo" : ""}`;
}
function ligarRelogio() {
  clearInterval(relogio);
  relogio = window.setInterval(() => {
    if (!executando) return clearInterval(relogio);
    const el = document.querySelector("#t-tempo");
    if (el) el.textContent = textoTempo();
  }, 1000);
}

/** "Parar" só aparece quando o orquestrador já está executando as etapas do plano. */
let pararPedido = false;
function htmlParar() {
  if (!executando || !progresso.some((p) => p.startsWith("Etapa "))) return "";
  return pararPedido
    ? `<p class="pequeno suave" style="margin:0 16px 12px">Vai parar depois da etapa em andamento.</p>`
    : `<div style="padding:0 16px 12px"><button class="mini sec" data-acao="parar-plano">Parar depois desta etapa</button></div>`;
}

let agenteTarefa = "auto";
let executarEtapas = true;
/** Pedido em andamento (aparece como mensagem enquanto o time trabalha). */
let pedidoPendente = "";
let conversaLimite = 20;
let painelAnexos = false;
let testarDepois = true;

const metaEntrega = (e: { provedor: string; modelo: string; via: string; custoUsd: number; duracaoMs?: number }) =>
  e.modelo ? `${esc(nomeModelo(e.provedor, e.modelo))} · ${esc(textoVia(e.provedor, e.via))} · ${usd(e.custoUsd)}${e.duracaoMs ? ` · ${duracao(e.duracaoMs)}` : ""}` : "";
const chipsArquivos = (arqs: string[]) => (arqs.length ? `<div class="arquivos-msg">${arqs.map((a) => `<code>${esc(a)}</code>`).join("")}</div>` : "");
const horaCurta = (iso: string) => new Date(iso).toLocaleString("pt-BR", { day: "2-digit", month: "2-digit", hour: "2-digit", minute: "2-digit" });

function htmlEtapasMsg(pai: Entrega, r: Resultado | null) {
  const filhos = listaProjeto.filter((e) => e.etapaDe === pai.id).sort((a, b) => (a.indiceEtapa ?? 0) - (b.indiceEtapa ?? 0));
  const itens: { i: number; agenteId: string; nome: string; status: string; pedido: string; resumo: string; arquivos: string[]; meta: string; erro: string; relatorio: string; teste?: ResultadoTeste | null }[] =
    filhos.map((e) => ({ i: e.indiceEtapa ?? 0, agenteId: e.agenteId, nome: e.agenteNome, status: e.status, pedido: e.tarefa, resumo: e.status === "falhou" ? "" : e.resumo, arquivos: e.arquivos, meta: metaEntrega(e), erro: e.status === "falhou" ? e.resumo : "", relatorio: e.caminhoRelatorio ?? "", teste: e.teste }));
  // Etapas que não chegaram a rodar só existem no resultado da última execução.
  for (const x of r?.entrega.id === pai.id ? r.etapas ?? [] : []) {
    if (!itens.some((i) => i.i === x.indice)) itens.push({ i: x.indice, agenteId: x.agenteId, nome: x.agenteNome, status: x.status, pedido: x.pedido, resumo: "", arquivos: [], meta: "", erro: x.erro ?? "", relatorio: "" });
  }
  if (!itens.length) return "";
  itens.sort((a, b) => a.i - b.i);
  const feitas = itens.filter((x) => x.status === "ok" || x.status === "parcial").length;
  const cab = pai.agenteId === "orquestrador" ? `Plano executado: ${feitas} de ${itens.length} etapas entregues` : `Correções depois do teste: ${itens.length}`;
  return `<div class="etapas-msg"><div class="etapas-cab">${cab}</div>
    <ol>${itens.map((x) => `<li class="etapa-msg ${esc(x.status)}">${mascote(agentePorId(x.agenteId), 26)}<div>
      <div class="quem"><b>${x.i}. ${esc(x.nome)}</b><span class="status ${esc(x.status)}">${STATUS[x.status] ?? esc(x.status)}</span>${x.meta ? `<span class="meta">${x.meta}</span>` : ""}</div>
      <div class="pedido-etapa">${esc(x.pedido)}</div>
      ${x.resumo ? `<div class="texto-msg">${esc(x.resumo)}</div>` : ""}${chipsArquivos(x.arquivos)}${htmlTeste(x.teste)}
      ${x.erro ? `<div class="avisos">${esc(x.erro)}</div>` : ""}
      ${x.relatorio ? `<button class="link" data-acao="abrir-arquivo" data-caminho="${esc(x.relatorio)}">Relatório da etapa</button>` : ""}</div></li>`).join("")}</ol></div>`;
}

function htmlMensagens() {
  const r = ultimoResultado;
  const tops = listaProjeto.filter((e) => !e.etapaDe).sort((a, b) => a.data.localeCompare(b.data));
  const visiveis = tops.slice(-conversaLimite);
  const antes = tops.length > visiveis.length ? `<button class="sec mini mais-antigas" data-acao="conversa-mais">Ver ${Math.min(20, tops.length - visiveis.length)} conversas anteriores</button>` : "";
  const msgs = visiveis.map((e) => {
    const atual = r?.entrega.id === e.id ? r : null;
    const ag = agentePorId(e.agenteId);
    const falhou = e.status === "falhou";
    const avisos = atual ? [...atual.avisos, ...atual.erros].map((a) => `<div class="avisos">${esc(a)}</div>`).join("") : "";
    const completa = atual && atual.resposta.trim() ? `<details class="resposta-completa" ${atual.etapas?.length ? "" : "open"}><summary>${atual.etapas?.length ? "Ver o plano do Orquestrador" : "Resposta completa"}</summary><pre class="resposta">${esc(atual.resposta)}</pre></details>` : "";
    return `<div class="msg eu"><div class="balao">${esc(e.tarefa)}</div><time>${horaCurta(e.data)}</time></div>
      <div class="msg agente">${mascote(ag, 34)}<div class="corpo-msg">
        <div class="quem"><b>${esc(e.agenteNome)}</b><span class="status ${esc(e.status)}">${STATUS[e.status] ?? esc(e.status)}</span>${metaEntrega(e) ? `<span class="meta">${metaEntrega(e)}</span>` : ""}</div>
        ${falhou ? `<div class="avisos">${esc(e.resumo || "Nenhuma IA concluiu a tarefa.")}</div>` : e.resumo && !completa ? `<div class="texto-msg">${esc(e.resumo)}</div>` : ""}
        ${avisos}${completa}${chipsArquivos(e.arquivos)}${htmlTeste(e.teste)}${htmlEtapasMsg(e, atual)}
        ${e.caminhoRelatorio ? `<div class="acoes-msg"><button class="link" data-acao="abrir-arquivo" data-caminho="${esc(e.caminhoRelatorio)}">Abrir relatório</button></div>` : ""}
      </div></div>`;
  }).join("");
  const pendente = executando
    ? `<div class="msg eu"><div class="balao">${esc(pedidoPendente)}</div></div>
      <div class="msg agente">${mascote(agenteTarefa === "auto" ? null : agentePorId(agenteTarefa), 34, "trabalhando")}<div class="corpo-msg">
        <div class="quem"><b>Trabalhando nisso…</b><span class="meta" id="t-tempo">${esc(textoTempo())}</span></div><ol class="progresso" id="t-progresso">${htmlProgresso()}</ol><div id="t-parar">${htmlParar()}</div></div></div>`
    : "";
  if (!msgs && !pendente) {
    return `<div class="conversa-vazia">${mascote(null, 64)}<h2>O que o time vai fazer?</h2>
      <p>Escreva o pedido na caixa abaixo. No modo Automático o Hub escolhe o agente; pedidos grandes vão para o Orquestrador, que divide em etapas e chama cada agente.</p>
      <div class="sugestoes">${["Crie a página inicial do site com cabeçalho, destaque e rodapé", "Revise o código e aponte os problemas mais graves", "Escreva o README explicando como rodar o projeto"].map((t) => `<button class="sec mini" data-sugestao="${esc(t)}">${esc(t)}</button>`).join("")}</div></div>`;
  }
  return antes + msgs + pendente;
}

/** Comando de teste sugerido pelos arquivos do projeto. */
function sugestaoTeste() {
  const tem = (re: RegExp) => arquivosProjeto.some((f) => re.test(f));
  if (tem(/(^|\/)(pytest\.ini|conftest\.py)$/) || tem(/^tests?\/test_.*\.py$/)) return "python -m pytest -q";
  if (tem(/^Cargo\.toml$/)) return "cargo test";
  if (tem(/^package\.json$/)) return "npm test";
  if (tem(/^go\.mod$/)) return "go test ./...";
  if (tem(/\.csproj$|\.sln$/)) return "dotnet test";
  return "";
}

function htmlComandoTeste() {
  const d = detalhe!;
  const sug = sugestaoTeste();
  return `<section class="form comando-teste"><h2>Comando de teste</h2>
    <p class="suave">Depois que um agente grava arquivos, o Hub roda este comando na pasta do projeto. Se falhar, a saída volta para o agente corrigir (até 3 vezes). Num plano do Orquestrador, o teste roda no fim do plano. Use um comando que termine sozinho, como os testes; um comando que abre o app fica esperando até o limite de 10 minutos.</p>
    <div class="linha-campo"><input id="cmd-teste" placeholder="${esc(sug || "Ex.: python -m pytest -q, npm test, cargo test")}" value="${esc(d.projeto.comandoTeste ?? "")}" aria-label="Comando de teste" spellcheck="false">
    <button data-acao="salvar-comando-teste">Salvar</button></div>
    ${sug && !d.projeto.comandoTeste ? `<p class="pequeno">Pelos arquivos do projeto, sugiro <button class="link" data-acao="usar-sugestao-teste" data-cmd="${esc(sug)}"><code>${esc(sug)}</code></button>.</p>` : ""}
    <p class="pequeno suave">O comando roda no seu PC, na pasta do projeto, como se você o digitasse no Prompt de Comando. As dependências dele (Python, pytest, Node…) precisam estar instaladas.</p></section>`;
}

function htmlTeste(t?: ResultadoTeste | null) {
  if (!t) return "";
  const tempo = `${Math.max(1, Math.round(t.duracaoMs / 1000))} s`;
  const titulo = t.passou ? "Teste passou" : t.estourouTempo ? "Teste passou do tempo" : `Teste falhou${t.codigo != null ? ` (código ${t.codigo})` : ""}`;
  return `<details class="teste-msg ${t.passou ? "ok" : "falhou"}"><summary><span class="status ${t.passou ? "ok" : "falhou"}">${titulo}</span><code>${esc(t.comando)}</code><span class="meta">${tempo}</span></summary>
    <pre class="resposta">${esc(t.saida || "(sem saída)")}</pre></details>`;
}

function vistaTarefa() {
  const d = detalhe!;
  const ativos = d.agentes.filter((a) => a.ativo);
  if (agenteTarefa !== "auto" && !ativos.some((a) => a.id === agenteTarefa)) agenteTarefa = "auto";
  const opcoesAgente = [`<option value="auto" ${agenteTarefa === "auto" ? "selected" : ""}>Automático</option>`, ...ativos.map((a) => `<option value="${esc(a.id)}" ${agenteTarefa === a.id ? "selected" : ""}>${esc(a.nome)}</option>`)].join("");
  const opcoesEsforco = ESFORCOS.map(([v, n]) => `<option value="${v}" ${esforcoTarefa === v ? "selected" : ""}>${n}</option>`).join("");
  const lista = arquivosProjeto.slice(0, 1500).map((f) => `<label class="check"><input type="checkbox" data-anexo="${esc(f)}" ${anexos.has(f) ? "checked" : ""}>${esc(f)}</label>`).join("");
  return `<div class="conversa" id="conversa">${htmlMensagens()}</div>
    <div class="compositor">
      ${plano ? `<div class="previa-msg"><div class="quem"><b>Quem vai fazer e quanto custa</b><button class="link" data-acao="fechar-previa">Fechar</button></div><div id="t-previa">${htmlPlano()}</div></div>` : ""}
      <div class="painel-anexos" ${painelAnexos ? "" : "hidden"}>
        <input id="t-filtro" placeholder="Filtrar arquivos…" aria-label="Filtrar arquivos"><div class="anexos" id="t-anexos">${lista || '<div class="pequeno suave" style="padding:8px 10px">A pasta ainda não tem arquivos.</div>'}</div>
        <label class="check"><input type="checkbox" id="t-arvore"> Enviar a lista de arquivos do projeto (ajuda o agente a se orientar; custa alguns tokens)</label>
        <label class="check"><input type="checkbox" id="t-testar" ${testarDepois ? "checked" : ""}> Rodar o comando de teste depois (${detalhe!.projeto.comandoTeste ? `<code>${esc(detalhe!.projeto.comandoTeste)}</code>` : "nenhum definido: Configurar › Sobre o projeto"})</label>
        <label class="check"><input type="checkbox" id="t-etapas" ${executarEtapas ? "checked" : ""}> Quando o Orquestrador atender, executar as etapas do plano (desligado: só o plano)</label>
      </div>
      <div class="caixa-msg">
        <textarea id="t-texto" rows="1" placeholder="Peça algo ao time… Ex.: crie a página de contato com formulário e validação" aria-label="Pedido"></textarea>
        <button class="enviar" data-acao="executar" aria-label="Enviar pedido" title="Enviar (Enter)" ${executando ? "disabled" : ""}>${executando ? '<span class="giro" aria-hidden="true"></span>' : icone("enviar")}</button>
      </div>
      <div class="ferramentas">
        <label class="ferramenta"><span>Quem faz</span><select id="t-agente">${opcoesAgente}</select></label>
        <span class="ferramenta"><span>IA</span><button type="button" class="seletor-ia compacto" data-seletor="t-modelo" aria-haspopup="listbox" aria-expanded="false">${rotuloModelo(modeloTarefa)}</button><input type="hidden" id="t-modelo" value="${esc(modeloTarefa)}"></span>
        <label class="ferramenta"><span>Esforço</span><select id="t-esforco">${opcoesEsforco}</select></label>
        <button type="button" class="ferramenta botao" data-acao="alternar-anexos" aria-expanded="${painelAnexos}">${icone("anexo")}<span id="t-qtd">Anexar${anexos.size ? ` (${anexos.size})` : ""}</span></button>
        <button type="button" class="ferramenta botao" data-acao="previa">Ver quem vai fazer</button>
        <span class="separador" aria-hidden="true"></span>
        <button type="button" class="ferramenta botao" data-acao="abrir-pasta">${icone("pasta")}Abrir pasta</button>
        <button type="button" class="ferramenta botao" data-aba="agentes">${icone("ajustes")}Configurar</button>
        <span class="dica">Enter envia · Shift+Enter quebra a linha</span>
      </div>
    </div>`;
}

function vistaAgentes() {
  const d = detalhe!;
  const linhas = d.agentes.map((a) => `<tr style="${a.ativo ? "" : "color:var(--tinta-3)"}">
      <td style="width:44px">${mascote(a, 32)}</td>
      <td><b>${esc(a.nome)}</b> <span class="nivel ${a.nivel}">${NIVEIS[a.nivel]}</span><div class="pequeno suave">${esc(a.papel)}</div></td>
      <td class="trunca" style="width:30%" title="${esc(a.descricao)}">${esc(a.descricao)}</td>
      <td class="pequeno nw" title="${esc(a.modelosPreferidos.map(textoModelo).join(" → "))}">${a.modelosPreferidos.length ? esc(textoModelo(a.modelosPreferidos[0])) + (a.modelosPreferidos.length > 1 ? ` <span class="suave">+${a.modelosPreferidos.length - 1} reserva${a.modelosPreferidos.length > 2 ? "s" : ""}</span>` : "") : '<span class="suave">automático</span>'}</td>
      <td class="pequeno nw">${a.esforco ? nomeEsforco(a.esforco) : '<span class="suave">padrão</span>'}</td>
      <td class="pequeno nw">${a.podeEscreverArquivos ? (a.pastaSaida ? `<code>${esc(a.pastaSaida)}/</code>` : "raiz do projeto") : '<span class="suave">não grava</span>'}</td>
      <td class="r">${a.orcamentoMensalUsd ? usd(a.orcamentoMensalUsd) : "–"}</td>
      <td>${a.ativo ? "ativo" : "pausado"}</td>
      <td class="r" style="white-space:nowrap"><button class="mini sec" data-acao="editar-agente" data-id="${a.id}">Editar</button>
        ${a.preset ? `<button class="mini sec na-linha" data-acao="restaurar-agente" data-id="${a.id}">Restaurar</button>` : ""}
        <button class="mini perigo na-linha" data-acao="remover-agente" data-id="${a.id}">Remover</button></td></tr>`).join("");
  const presets = geral.presets.map((p) => `<option value="${p.id}">${esc(p.nome)}: ${esc(p.papel)}</option>`).join("");
  return `<p class="suave" style="margin-top:16px">Cada agente tem um papel e uma lista de IAs em ordem: a primeira que estiver pronta atende; se acabar o limite dela, a próxima assume.</p>
    <div class="linha" style="margin-bottom:16px;max-width:900px"><select id="ag-preset" aria-label="Agente pré-configurado">${presets}</select><button class="sec fixo" data-acao="add-preset">Adicionar ao time</button><button class="fixo" data-acao="novo-agente">Criar agente do zero</button></div>
    <table><thead><tr><th></th><th>Agente</th><th>Faz</th><th>IA principal</th><th>Esforço</th><th>Grava em</th><th class="r">Limite</th><th>Estado</th><th></th></tr></thead><tbody>${linhas}</tbody></table>`;
}

// ---------- AI / model picker (pick from the AIs you set up; nothing to type) ----------
let provedoresIa: StatusProvedor[] = [];
let modeloTarefa = "";
let seletor: { alvo: string; prov: string; busca: string; multi: boolean } | null = null;

async function carregarIas() {
  const [st, cat] = await Promise.all([chamar<StatusProvedor[]>("status_provedores"), chamar<Catalogo>("obter_catalogo")]).catch(() => [[], null] as const);
  provedoresIa = st as StatusProvedor[];
  if (cat) catalogo = cat as Catalogo;
}
const siglaIa = (nome: string) => nome.replace(/\(.*?\)/g, "").trim().split(/\s+/)[0];
const provsComModelos = () => (catalogo ? provedoresIa.filter((x) => catalogo!.modelos.some((m) => m.ativo && m.provedor === x.provedor.id)) : []);
const nomeProv = (id: string) => provedoresIa.find((x) => x.provedor.id === id)?.provedor.nome ?? id;
const nomeModelo = (prov: string, id: string) => catalogo?.modelos.find((m) => m.provedor === prov && m.modelo === id)?.nome || id;
function textoModelo(v: string) {
  const i = v.indexOf("/");
  return i < 0 ? v : `${nomeModelo(v.slice(0, i), v.slice(i + 1))} (${siglaIa(nomeProv(v.slice(0, i)))})`;
}
function rotuloModelo(v: string) {
  if (!v) return `<span>Automático <span class="suave">· as IAs do agente, em ordem</span></span>`;
  const i = v.indexOf("/");
  return `<span>${esc(nomeModelo(v.slice(0, i), v.slice(i + 1)))} <span class="suave">· ${esc(nomeProv(v.slice(0, i)))}</span></span>`;
}
const valorAlvo = (alvo: string) => (document.getElementById(alvo) as HTMLInputElement | null)?.value ?? "";
function htmlEscolhidos(lista: string[]) {
  if (!lista.length) return `<li class="suave">Nenhum: o roteador escolhe pelo nível do agente.</li>`;
  return lista.map((id, i) => `<li><span class="n">${i + 1}</span>${rotuloModelo(id)}<button type="button" class="mini sec" data-tirar-modelo="${esc(id)}">Tirar</button></li>`).join("");
}
function definirAlvo(alvo: string, v: string) {
  const campo = document.getElementById(alvo) as HTMLInputElement | null;
  if (campo) campo.value = v;
  if (alvo === "t-modelo") {
    modeloTarefa = v;
    const b = document.querySelector<HTMLElement>('[data-seletor="t-modelo"]');
    if (b) b.innerHTML = rotuloModelo(v);
  } else {
    const l = document.getElementById(`${alvo}-lista`);
    if (l) l.innerHTML = htmlEscolhidos(v.split("\n").filter(Boolean));
  }
}
function predefinido() {
  if (seletor?.alvo !== "t-modelo" || !detalhe) return "";
  const id = document.querySelector<HTMLInputElement>("#t-agente")?.value;
  return detalhe.agentes.find((a) => a.id === id)?.modelosPreferidos[0] ?? "";
}
const preco = (v: number) => v.toLocaleString("pt-BR", { maximumFractionDigits: 2 });
function htmlPop() {
  const s = seletor!;
  const lista = provsComModelos();
  const atual = valorAlvo(s.alvo);
  const escolhidos = s.multi ? atual.split("\n").filter(Boolean) : [atual];
  const st = lista.find((x) => x.provedor.id === s.prov);
  const pref = predefinido();
  const nav = (s.multi ? "" : `<button type="button" class="${s.prov === "" ? "ativo" : ""}" data-pop-prov="" title="Automático">Auto</button>`) +
    lista.map((x) => `<button type="button" class="${x.provedor.id === s.prov ? "ativo" : ""} ${x.disponivel ? "" : "off"}" data-pop-prov="${x.provedor.id}" title="${esc(x.provedor.nome)}">${siglaIa(x.provedor.nome)}</button>`).join("");
  let corpo: string;
  if (!st) {
    corpo = `<header><b>Automático</b><span class="pequeno suave">Escolhe pela tarefa, pelo nível do agente e pelo preço, começando pelas contas grátis.</span></header>
      <ul role="listbox"><li><button type="button" role="option" aria-selected="${!atual}" data-pop-modelo=""><i class="marca-sel"></i><span class="nome">Usar as IAs do agente</span>${pref ? `<span class="preco">primeira: ${esc(textoModelo(pref))}</span>` : ""}</button></li></ul>`;
  } else {
    const f = s.busca.toLowerCase();
    const modelos = catalogo!.modelos.filter((m) => m.ativo && m.provedor === st.provedor.id && `${m.nome ?? ""} ${m.modelo}`.toLowerCase().includes(f));
    const itens = modelos.map((m) => {
      const id = `${m.provedor}/${m.modelo}`;
      const pago = m.precoEntrada || m.precoSaida;
      return `<li><button type="button" role="option" aria-selected="${escolhidos.includes(id)}" data-pop-modelo="${esc(id)}" ${st.disponivel ? "" : "disabled"}>
        <i class="marca-sel"></i><span class="nome" title="${esc(m.modelo)}">${esc(m.nome || m.modelo)}</span>${id === pref ? '<span class="etq">predefinido</span>' : "<span></span>"}
        <i class="chip ${m.nivel}" title="${NIVEIS[m.nivel]}"></i><span class="preco" title="US$ por milhão de tokens: entrada / saída">${pago ? `US$ ${preco(m.precoEntrada)} / ${preco(m.precoSaida)}` : eConta(st.provedor) && st.provedor.id !== "opencode" ? "no plano" : "grátis"}</span></button></li>`;
    }).join("");
    corpo = `<header><b>${esc(st.provedor.nome)}</b><span class="pequeno ${st.disponivel ? "suave" : "erro-txt"}">${st.disponivel ? `pronto · ${esc(st.motivo)}` : `indisponível: ${esc(st.motivo)}. Conecte em Ajustes › IAs e contas.`}</span></header>
      <input class="pop-busca" data-pop-busca placeholder="Pesquisar modelos" value="${esc(s.busca)}" aria-label="Pesquisar modelos">
      <ul role="listbox" aria-multiselectable="${s.multi}">${itens || '<li class="pequeno suave" style="padding:10px 14px">Nenhum modelo.</li>'}</ul>`;
  }
  const vazio = !lista.length ? `<div class="pequeno suave" style="padding:10px 14px;border-top:1px solid var(--fio)">Nenhuma IA conectada ainda: entre numa conta ou salve uma chave em Ajustes › IAs e contas.</div>` : "";
  return `<nav class="pop-ias" aria-label="IAs cadastradas">${nav}</nav><div class="pop-corpo">${corpo}${vazio}</div>`;
}
function desenharSeletor() {
  document.querySelector(".pop")?.remove();
  if (!seletor) return;
  const botao = document.querySelector<HTMLElement>(`[data-seletor="${seletor.alvo}"]`);
  if (!botao) return void (seletor = null);
  botao.setAttribute("aria-expanded", "true");
  const r = botao.getBoundingClientRect();
  const d = document.createElement("div");
  d.className = "pop";
  d.innerHTML = htmlPop();
  (botao.closest("dialog") ?? document.body).appendChild(d);
  const w = d.offsetWidth, h = d.offsetHeight;
  d.style.left = `${Math.max(8, Math.min(r.left, innerWidth - w - 8))}px`;
  d.style.top = `${r.bottom + h + 4 > innerHeight ? Math.max(8, r.top - h - 4) : r.bottom + 4}px`;
}
function fecharSeletor(focar = false) {
  if (!seletor) return;
  const b = document.querySelector<HTMLElement>(`[data-seletor="${seletor.alvo}"]`);
  b?.setAttribute("aria-expanded", "false");
  seletor = null;
  desenharSeletor();
  if (focar) b?.focus();
}
function tratarSeletor(el: HTMLElement) {
  const ds = el.dataset;
  if (ds.tirarModelo !== undefined) {
    const alvo = "e-modelos";
    definirAlvo(alvo, valorAlvo(alvo).split("\n").filter((x) => x && x !== ds.tirarModelo).join("\n"));
    if (seletor) desenharSeletor();
    return;
  }
  if (ds.seletor !== undefined) {
    if (seletor?.alvo === ds.seletor) return fecharSeletor();
    const multi = ds.seletor === "e-modelos";
    const atual = multi ? "" : valorAlvo(ds.seletor);
    const lista = provsComModelos();
    const prov = atual ? atual.slice(0, atual.indexOf("/")) : multi ? ((lista.find((x) => x.disponivel) ?? lista[0])?.provedor.id ?? "") : "";
    seletor = { alvo: ds.seletor, prov, busca: "", multi };
    return desenharSeletor();
  }
  if (!seletor) return;
  if (ds.popProv !== undefined) {
    seletor.prov = ds.popProv;
    seletor.busca = "";
    return desenharSeletor();
  }
  if (ds.popModelo !== undefined) {
    if (seletor.multi) {
      const l = valorAlvo(seletor.alvo).split("\n").filter(Boolean);
      const i = l.indexOf(ds.popModelo);
      i >= 0 ? l.splice(i, 1) : l.push(ds.popModelo);
      definirAlvo(seletor.alvo, l.join("\n"));
      return desenharSeletor();
    }
    definirAlvo(seletor.alvo, ds.popModelo);
    fecharSeletor(true);
  }
}

// ---------- Agent editor ----------
function editarAgente(a: Agente | null) {
  const ag: Agente = a ?? {
    id: "", nome: "", papel: "", descricao: "", promptSistema: "", nivel: "auto", modelosPreferidos: [], palavrasChave: [],
    podeEscreverArquivos: true, pastaSaida: "", orcamentoMensalUsd: null, maxTokensSaida: 8192, ativo: true, preset: null, esforco: null,
  };
  const dlg = document.createElement("dialog");
  dlg.innerHTML = `<header>${mascote(a, 40)}<h1 style="font-size:24px">${a ? `Editar ${esc(ag.nome)}` : "Novo agente"}</h1></header><div class="corpo">
    <div class="linha"><div><label for="e-nome">Nome</label><input id="e-nome" value="${esc(ag.nome)}"></div><div><label for="e-papel">Papel</label><input id="e-papel" value="${esc(ag.papel)}"></div></div>
    <label for="e-desc">Descrição (o orquestrador lê isto)</label><input id="e-desc" value="${esc(ag.descricao)}">
    <label for="e-prompt">Instruções do agente</label><textarea id="e-prompt" style="min-height:140px">${esc(ag.promptSistema)}</textarea>
    <div class="linha"><div><label for="e-nivel">Nível de modelo</label><select id="e-nivel">${(Object.keys(NIVEIS) as Nivel[]).map((n) => `<option value="${n}" ${ag.nivel === n ? "selected" : ""}>${NIVEIS[n]}</option>`).join("")}</select></div>
      <div><label for="e-esforco">Esforço</label><select id="e-esforco">${[["", "Padrão da IA"], ["low", "Baixo"], ["medium", "Médio"], ["high", "Alto"], ["xhigh", "Muito alto"], ["max", "Máximo"]].map(([v, n]) => `<option value="${v}" ${(ag.esforco ?? "") === v ? "selected" : ""}>${n}</option>`).join("")}</select></div>
      <div><label for="e-max" title="Só vale para IAs por chave de API. Contas (Claude, Gemini, ChatGPT…) usam o limite do próprio plano.">Máx. tokens de resposta</label><input id="e-max" type="number" min="0" step="256" placeholder="sem limite" value="${ag.maxTokensSaida || ""}" title="Deixe vazio para sem limite. Só vale para IAs por chave de API."></div>
      <div><label for="e-orc">Limite mensal (US$)</label><input id="e-orc" type="number" min="0" step="0.5" value="${ag.orcamentoMensalUsd ?? ""}" placeholder="sem limite"></div></div>
    <label>IAs preferidas, em ordem (a primeira que estiver pronta atende)</label>
    <input type="hidden" id="e-modelos" value="${esc(ag.modelosPreferidos.join("\n"))}">
    <ol class="modelos-escolhidos" id="e-modelos-lista">${htmlEscolhidos(ag.modelosPreferidos)}</ol>
    <button type="button" class="sec mini" data-seletor="e-modelos" aria-haspopup="listbox" aria-expanded="false">Escolher IAs…</button>
    <label for="e-palavras">Palavras-chave (vírgula; usadas no modo Automático)</label><input id="e-palavras" value="${esc(ag.palavrasChave.join(", "))}">
    <div class="linha"><div><label for="e-pasta">Pasta de saída (relativa ao projeto)</label><input id="e-pasta" value="${esc(ag.pastaSaida)}" placeholder="raiz do projeto"></div>
      <div><label class="check"><input type="checkbox" id="e-escreve" ${ag.podeEscreverArquivos ? "checked" : ""}> Pode gravar arquivos</label>
      <label class="check"><input type="checkbox" id="e-ativo" ${ag.ativo ? "checked" : ""}> Ativo</label></div></div>
    <div class="botoes"><button id="e-salvar">Salvar agente</button><button class="sec" id="e-cancelar">Cancelar</button></div></div>`;
  document.body.appendChild(dlg);
  dlg.addEventListener("close", () => { fecharSeletor(); dlg.remove(); });
  dlg.showModal();
  const v = (id: string) => (dlg.querySelector(`#${id}`) as HTMLInputElement).value;
  const chk = (id: string) => (dlg.querySelector(`#${id}`) as HTMLInputElement).checked;
  dlg.querySelector("#e-cancelar")!.addEventListener("click", () => dlg.close());
  dlg.querySelector("#e-salvar")!.addEventListener("click", async () => {
    const novo: Agente = {
      ...ag,
      nome: v("e-nome"), papel: v("e-papel"), descricao: v("e-desc"), promptSistema: v("e-prompt"), nivel: v("e-nivel") as Nivel,
      // Vazio ou 0 = sem limite.
      maxTokensSaida: Number(v("e-max")) > 0 ? Math.max(256, Number(v("e-max"))) : 0,
      esforco: v("e-esforco") || null,
      orcamentoMensalUsd: v("e-orc") ? Number(v("e-orc")) : null,
      modelosPreferidos: v("e-modelos").split("\n").map((s) => s.trim()).filter(Boolean),
      palavrasChave: v("e-palavras").split(",").map((s) => s.trim()).filter(Boolean),
      pastaSaida: v("e-pasta").trim(), podeEscreverArquivos: chk("e-escreve"), ativo: chk("e-ativo"),
    };
    detalhe!.agentes = await chamar<Agente[]>("salvar_agente", { projetoId: detalhe!.projeto.id, agente: novo });
    dlg.close();
    aviso("Agente salvo.", "ok");
    render();
  });
}

// ---------- Inline report (opens under the row; no modal) ----------
async function carregarDetalhe(id: string) {
  const td = document.getElementById(`detalhe-${id}`);
  const e = [...todas, ...listaProjeto].find((x) => x.id === id);
  if (!td || !e) return;
  const caminho = e.caminhoRelatorio ?? "";
  const texto = caminho ? await invoke<string>("ler_relatorio", { caminho }).catch((err) => `Não foi possível ler o relatório: ${err}`) : "Relatório indisponível.";
  td.innerHTML = `<div class="detalhe-corpo"><pre>${esc(texto)}</pre><div class="detalhe-lado">
    <dl><dt>Entrada</dt><dd>${num(e.tokensEntrada)}</dd><dt>Cache</dt><dd>${num(e.tokensCache)}</dd><dt>Saída</dt><dd>${num(e.tokensSaida)}</dd><dt>Duração</dt><dd>${duracao(e.duracaoMs)}</dd><dt>Custo</dt><dd><b>${usd(e.custoUsd)}</b></dd></dl>
    ${e.arquivos.length ? `<div class="rotulo">Arquivos</div><div class="pequeno">${e.arquivos.map((a) => `<code>${esc(a)}</code>`).join("<br>")}</div>` : ""}
    ${caminho ? `<button class="sec mini" data-acao="abrir-arquivo" data-caminho="${esc(caminho)}">Abrir no editor</button>` : ""}</div></div>`;
}

function pedidoTarefa() {
  return {
    projetoId: detalhe!.projeto.id,
    agenteId: $<HTMLInputElement>("#t-agente").value,
    tarefa: $<HTMLTextAreaElement>("#t-texto").value,
    anexos: [...anexos],
    incluirArvore: $<HTMLInputElement>("#t-arvore").checked,
    modeloForcado: $<HTMLInputElement>("#t-modelo").value.trim() || null,
    esforco: esforcoTarefa || null,
    executarEtapas: (document.querySelector("#t-etapas") as HTMLInputElement | null)?.checked ?? executarEtapas,
    testar: (document.querySelector("#t-testar") as HTMLInputElement | null)?.checked ?? testarDepois,
  };
}

// ---------- Actions ----------
const acoes: Record<string, (el: HTMLElement) => Promise<void> | void> = {
  "escolher-pasta": async () => {
    const pasta = await escolherPasta({ directory: true, multiple: false });
    if (typeof pasta === "string") {
      $<HTMLInputElement>("#np-pasta").value = pasta;
      const nome = $<HTMLInputElement>("#np-nome");
      if (!nome.value) nome.value = pasta.split(/[\\/]/).pop() ?? "";
    }
  },
  "criar-projeto": async () => {
    const p = await chamar<Projeto>("criar_projeto", {
      nome: $<HTMLInputElement>("#np-nome").value,
      caminho: $<HTMLInputElement>("#np-pasta").value,
      modeloProjeto: $<HTMLSelectElement>("#np-modelo").value,
      contexto: $<HTMLTextAreaElement>("#np-contexto").value,
    });
    await recarregarGeral();
    aba = "agentes";
    await abrirProjeto(p.id);
    aviso("Projeto criado com o time de agentes.", "ok");
  },
  "salvar-ajustes": async () => {
    const ajustes: Ajustes = {
      preferirAssinatura: $<HTMLInputElement>("#aj-assinatura").checked,
      usarLocal: $<HTMLInputElement>("#aj-local").checked,
      orcamentoMensalUsd: Number($<HTMLInputElement>("#aj-orcamento").value) || 0,
      maxContextoChars: Math.max(2000, Number($<HTMLInputElement>("#aj-contexto").value) || 60000),
      obsidianAtivo: $<HTMLInputElement>("#aj-obs").checked,
      obsidianPasta: $<HTMLInputElement>("#aj-obs-pasta").value.trim(),
    };
    await chamar("salvar_ajustes", { ajustes });
    await recarregarGeral();
    aviso("Ajustes salvos.", "ok");
  },
  instalar: async (el) => {
    const id = el.dataset.id!;
    await chamar("instalar_cli", { provedor: id });
    aviso("Abri o PowerShell com o instalador oficial. Quando terminar, o Hub percebe sozinho.");
    acompanhar(id, "instalar");
  },
  login: async (el) => {
    const id = el.dataset.id!;
    const msg = await chamar<string>("login_cli", { provedor: id });
    aviso(`${msg ?? "Abri uma janela para você entrar na conta."} Quando terminar, o Hub percebe sozinho.`);
    acompanhar(id, "login");
  },
  sair: async (el) => {
    const id = el.dataset.id!;
    if (!confirm(`Sair da conta de ${nomeProv(id)}? O Hub para de usar essa IA até você entrar de novo.`)) return;
    el.setAttribute("disabled", "");
    try {
      await chamar("sair_conta", { provedor: id });
      aviso(`Você saiu da conta de ${nomeProv(id)}.`, "ok");
    } catch (e) {
      aviso(String(e), "erro");
    }
    provedoresIa = await chamar<StatusProvedor[]>("status_provedores");
    render();
  },
  verificar: async (el) => {
    const id = el.dataset.id!;
    el.setAttribute("disabled", "");
    const r = await verificarAcp(id);
    if (r?.pronto) aviso(`${nomeProv(id)}: pronto, ${r.modelos} modelo(s)${r.esforcos?.length ? ` e ${r.esforcos.length} níveis de esforço` : ""}.`, "ok");
    else if (r?.login) aviso(`${nomeProv(id)}: falta entrar na conta.`, "erro");
    render();
  },
  "ver-registro": async () => {
    registroAcp = await chamar<ItemRegistro[]>("registro_acp");
    desenharRegistro();
  },
  "registro-adicionar": async (el) => {
    await chamar("adicionar_acp", { id: el.dataset.id, nome: el.dataset.nome });
    aviso(`${el.dataset.nome} adicionado em Agentes de programação. Agora é só instalar.`, "ok");
    registroAcp = registroAcp?.map((a) => (a.id === el.dataset.id ? { ...a, adicionado: true } : a)) ?? null;
    render();
  },
  "custom-adicionar": async () => {
    const nome = $<HTMLInputElement>("#cu-nome").value, url = $<HTMLInputElement>("#cu-url").value, chave = $<HTMLInputElement>("#cu-chave").value;
    const n = await chamar<number>("adicionar_provedor_custom", { nome, url, chave });
    aviso(n ? `${nome}: ${n} modelos encontrados e adicionados.` : `${nome} adicionado. Não achei a lista de modelos: adicione no catálogo.`, n ? "ok" : "");
    render();
  },
  "remover-provedor": async (el) => {
    if (!confirm(`Tirar ${nomeProv(el.dataset.id!)} do Hub?`)) return;
    await chamar("remover_provedor", { id: el.dataset.id });
    render();
  },
  "salvar-chave": async (el) => {
    const id = el.dataset.id!;
    const campo = $<HTMLInputElement>(`#chave-${id}`);
    if (!campo.value.trim()) return aviso("Cole a chave antes de salvar.", "erro");
    await chamar("salvar_chave", { provedor: id, chave: campo.value });
    campo.value = "";
    aviso("Chave salva no cofre do Windows.", "ok");
    render();
  },
  "apagar-chave": async (el) => {
    if (!confirm("Apagar a chave salva deste provedor?")) return;
    await chamar("apagar_chave", { provedor: el.dataset.id });
    render();
  },
  "atualizar-consumo": () => {
    consumo = null;
    renderLateral();
    document.querySelectorAll<HTMLElement>('[id^="uso-"]').forEach((e) => (e.innerHTML = htmlUsoPapel("")));
    return carregarConsumo();
  },
  "atualizar-modelos": async () => {
    aviso("Perguntando às contas quais modelos elas oferecem…");
    const antes = catalogo?.modelos.length ?? 0;
    catalogo = await chamar<Catalogo>("atualizar_modelos_contas");
    const novos = catalogo.modelos.length - antes;
    aviso(novos > 0 ? `${novos} modelo${novos === 1 ? "" : "s"} novo${novos === 1 ? "" : "s"} no catálogo.` : "Catálogo em dia com as contas.", "ok");
    render();
  },
  "buscar-modelos": async (el) => {
    (document.getElementById("det-catalogo") as HTMLDetailsElement | null)?.setAttribute("open", "");
    const ids = await chamar<string[]>("listar_modelos_provedor", { provedor: el.dataset.id });
    $<HTMLSelectElement>("#cat-prov").value = el.dataset.id!;
    $("#lista-modelos").innerHTML = ids.map((i) => `<option value="${esc(i)}">`).join("");
    aviso(`${ids.length} modelos encontrados: escolha no campo "id do modelo".`, "ok");
    $<HTMLInputElement>("#cat-modelo").focus();
  },
  "cat-adicionar": () => {
    const modelo = $<HTMLInputElement>("#cat-modelo").value.trim();
    if (!modelo || !catalogo) return;
    catalogo.modelos.push({ provedor: $<HTMLSelectElement>("#cat-prov").value, modelo, nivel: "padrao", precoEntrada: 0, precoSaida: 0, precoCache: 0, ativo: true });
    return acoes["cat-salvar"](document.body);
  },
  "cat-remover": (el) => {
    catalogo?.modelos.splice(Number(el.dataset.i), 1);
    return acoes["cat-salvar"](document.body);
  },
  "cat-salvar": async () => {
    if (!catalogo) return;
    document.querySelectorAll<HTMLInputElement>("[data-cat]").forEach((inp) => {
      const m = catalogo!.modelos[Number(inp.dataset.cat)] as any;
      if (!m) return;
      m[inp.dataset.campo!] = inp.type === "checkbox" ? inp.checked : inp.type === "number" ? Number(inp.value) || 0 : inp.value;
    });
    await chamar("salvar_catalogo", { catalogo });
    aviso("Catálogo salvo.", "ok");
    render();
  },
  "cat-restaurar": async () => {
    if (!confirm("Voltar o catálogo ao padrão? Suas edições de preços e modelos serão perdidas.")) return;
    await chamar("restaurar_catalogo");
    render();
  },
  "salvar-comando-teste": async () => {
    const cmd = $<HTMLInputElement>("#cmd-teste").value.trim();
    await chamar("salvar_comando_teste", { id: detalhe!.projeto.id, comando: cmd });
    detalhe!.projeto.comandoTeste = cmd || null;
    const g = geral.projetos.find((p) => p.id === detalhe!.projeto.id);
    if (g) g.comandoTeste = cmd || null;
    aviso(cmd ? "Comando de teste salvo." : "Comando de teste removido.", "ok");
    await render();
  },
  "usar-sugestao-teste": (el) => {
    const c = $<HTMLInputElement>("#cmd-teste");
    c.value = el.dataset.cmd!;
    c.focus();
  },
  "salvar-contexto": async () => {
    await chamar("salvar_contexto", { id: detalhe!.projeto.id, texto: $<HTMLTextAreaElement>("#ctx").value });
    detalhe!.contexto = $<HTMLTextAreaElement>("#ctx").value;
    aviso("Contexto salvo.", "ok");
  },
  "abrir-pasta": () => openPath(detalhe!.projeto.caminho),
  "abrir-arquivo": (el) => openPath(el.dataset.caminho!),
  "orcamento-projeto": async () => {
    const atual = detalhe!.projeto.orcamentoMensalUsd ?? "";
    const r = prompt("Limite mensal deste projeto em US$ (vazio ou 0 = sem limite):", String(atual));
    if (r === null) return;
    await chamar("salvar_orcamento_projeto", { id: detalhe!.projeto.id, valor: Number(r.replace(",", ".")) || null });
    await recarregarGeral();
    await abrirProjeto(detalhe!.projeto.id);
  },
  "remover-projeto": async () => {
    if (!confirm("Remover este projeto da lista? Os arquivos e a pasta .agentes-hub continuam no disco.")) return;
    await chamar("remover_projeto", { id: detalhe!.projeto.id });
    detalhe = null;
    vista = "painel";
    await recarregarGeral();
    render();
  },
  "editar-agente": (el) => editarAgente(detalhe!.agentes.find((a) => a.id === el.dataset.id) ?? null),
  "novo-agente": () => editarAgente(null),
  "remover-agente": async (el) => {
    if (!confirm("Remover este agente do projeto?")) return;
    detalhe!.agentes = await chamar<Agente[]>("remover_agente", { projetoId: detalhe!.projeto.id, agenteId: el.dataset.id });
    render();
  },
  "restaurar-agente": async (el) => {
    if (!confirm("Voltar este agente à configuração original?")) return;
    detalhe!.agentes = await chamar<Agente[]>("restaurar_agente", { projetoId: detalhe!.projeto.id, agenteId: el.dataset.id });
    render();
  },
  "add-preset": async () => {
    detalhe!.agentes = await chamar<Agente[]>("adicionar_preset", { projetoId: detalhe!.projeto.id, presetId: $<HTMLSelectElement>("#ag-preset").value });
    render();
  },
  previa: async () => {
    const texto = $<HTMLTextAreaElement>("#t-texto").value;
    if (!texto.trim()) return aviso("Escreva o pedido para ver quem vai fazer.", "erro");
    plano = await chamar<Plano>("previa_rota", { pedido: pedidoTarefa() });
    await render();
    $<HTMLTextAreaElement>("#t-texto").value = texto;
  },
  "fechar-previa": async () => {
    const texto = $<HTMLTextAreaElement>("#t-texto").value;
    plano = null;
    await render();
    $<HTMLTextAreaElement>("#t-texto").value = texto;
  },
  "alternar-anexos": (el) => {
    painelAnexos = !painelAnexos;
    document.querySelector(".painel-anexos")?.toggleAttribute("hidden", !painelAnexos);
    el.setAttribute("aria-expanded", String(painelAnexos));
  },
  "conversa-mais": async () => {
    conversaLimite += 20;
    const c = document.getElementById("conversa");
    if (c) c.innerHTML = htmlMensagens();
  },
  "verificar-atualizacao": () => verificarAtualizacao(false),
  "instalar-atualizacao": async () => {
    const n = atualizacao?.nova;
    if (!n?.instalador) return;
    if (!confirm(`Baixar e instalar a versão ${n.versao}? O Hub fecha para o instalador atualizar. Seus projetos, ajustes e contas continuam.`)) return;
    estadoAtualizacao = "baixando";
    desenharAtualizacao();
    try {
      await chamar("instalar_atualizacao", { url: n.instalador });
    } catch {
      estadoAtualizacao = "";
      desenharAtualizacao();
    }
  },
  "parar-plano": async () => {
    pararPedido = true;
    await chamar("parar_plano");
    const parar = document.querySelector("#t-parar");
    if (parar) parar.innerHTML = htmlParar();
  },
  executar: async () => {
    if (executando) return;
    const pedido = pedidoTarefa();
    if (!pedido.tarefa.trim()) return aviso("Escreva a tarefa antes de executar.", "erro");
    executando = true;
    pararPedido = false;
    executarEtapas = pedido.executarEtapas;
    progresso = ["Preparando…"];
    ultimoResultado = null;
    plano = null;
    pedidoPendente = pedido.tarefa.trim();
    inicioExecucao = inicioEtapa = Date.now();
    ligarRelogio();
    // Como numa conversa: a caixa fica vazia e o pedido vira mensagem. Se falhar, o texto volta.
    const restaurar = () => {
      const t = document.querySelector<HTMLTextAreaElement>("#t-texto");
      if (t && !t.value) t.value = pedido.tarefa;
    };
    await render();
    try {
      ultimoResultado = await chamar<Resultado>("executar_tarefa", { pedido });
      const et = ultimoResultado.etapas ?? [];
      aviso(et.length ? `Plano concluído: ${et.filter((e) => e.status === "ok" || e.status === "parcial").length} de ${et.length} etapas entregues.` : "Entrega concluída.", "ok");
      carregarConsumo();
      arquivosProjeto = await chamar<string[]>("listar_arquivos_projeto", { id: pedido.projetoId }).catch(() => arquivosProjeto);
      detalhe = await chamar<Detalhe>("abrir_projeto", { id: pedido.projetoId });
      await recarregarGeral();
    } catch {
      /* the toast already showed the error */
    } finally {
      executando = false;
      pedidoPendente = "";
      if (vista === "projeto" && detalhe?.projeto.id === pedido.projetoId) {
        await render();
        if (!ultimoResultado) restaurar();
      }
    }
  },
};

async function alternarEntrega(id: string) {
  aberta = aberta === id ? null : id;
  await render();
  document.querySelector<HTMLElement>(`tr[data-entrega="${CSS.escape(id)}"]`)?.focus();
}

document.addEventListener("click", async (ev) => {
  const alvoClique = ev.target as HTMLElement;
  const noSeletor = alvoClique.closest<HTMLElement>("[data-seletor],[data-pop-prov],[data-pop-modelo],[data-tirar-modelo]");
  if (noSeletor) return tratarSeletor(noSeletor);
  if (seletor && !alvoClique.closest(".pop")) fecharSeletor();
  const botaoTema = alvoClique.closest<HTMLElement>("button[data-tema]");
  if (botaoTema) return aplicarTema(botaoTema.dataset.tema as Tema);
  const cartao = alvoClique.closest<HTMLElement>("[data-escolher-agente]");
  if (cartao) {
    agenteTarefa = cartao.dataset.escolherAgente!;
    $<HTMLInputElement>("#t-agente").value = agenteTarefa;
    document.querySelectorAll<HTMLElement>("[data-escolher-agente]").forEach((b) => b.setAttribute("aria-checked", String(b === cartao)));
    cartao.querySelector(".mascote")?.animate([{ transform: "translateY(0)" }, { transform: "translateY(-7px)" }, { transform: "translateY(0)" }], { duration: 380, easing: "cubic-bezier(.3,1.6,.5,1)" });
    return;
  }
  const sugestao = alvoClique.closest<HTMLElement>("[data-sugestao]");
  if (sugestao) {
    const t = $<HTMLTextAreaElement>("#t-texto");
    t.value = sugestao.dataset.sugestao!;
    t.focus();
    return;
  }
  const botaoEsforco = alvoClique.closest<HTMLElement>("button[data-esforco]");
  if (botaoEsforco) {
    esforcoTarefa = botaoEsforco.dataset.esforco ?? "";
    document.querySelectorAll<HTMLElement>("button[data-esforco]").forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.esforco === esforcoTarefa)));
    return;
  }
  const el = (ev.target as HTMLElement).closest<HTMLElement>("[data-acao],[data-vista],[data-abrir],[data-aba],[data-entrega],[data-url]");
  if (!el) return;
  if (el.dataset.url || el.tagName === "A") ev.preventDefault();
  if (el.dataset.url) {
    return openPath(el.dataset.url);
  }
  if (el.dataset.vista === "projeto-recente") {
    aba = "tarefa";
    const p = geral.projetos[geral.projetos.length - 1];
    return p && abrirProjeto(p.id);
  }
  if (el.dataset.vista) {
    vista = el.dataset.vista as typeof vista;
    aberta = null;
    // A lista pode ter mudado fora do app (outra tarefa, arquivo editado): recarrega ao voltar ao Início.
    if (vista === "painel") await recarregarGeral();
    return render().then(() => vista === "novo" && atualizarAgentesDoModelo());
  }
  if (el.dataset.abrir) {
    aba = "tarefa";
    return abrirProjeto(el.dataset.abrir);
  }
  if (el.dataset.aba) {
    aba = el.dataset.aba as typeof aba;
    aberta = null;
    return render();
  }
  if (el.dataset.entrega) return alternarEntrega(el.dataset.entrega);
  const acao = acoes[el.dataset.acao!];
  if (acao) {
    try {
      await acao(el);
    } catch {
      /* already reported */
    }
  }
});

document.addEventListener("keydown", (ev) => {
  if (ev.key === "Escape" && seletor) {
    ev.preventDefault();
    return fecharSeletor(true);
  }
  const el = ev.target as HTMLElement;
  if ((ev.key === "Enter" || ev.key === " ") && el.dataset?.entrega) {
    ev.preventDefault();
    alternarEntrega(el.dataset.entrega);
  }
});

document.addEventListener("keydown", (ev) => {
  const el = ev.target as HTMLElement;
  if (el.id === "t-texto" && ev.key === "Enter" && !ev.shiftKey && !ev.isComposing) {
    ev.preventDefault();
    acoes.executar(el);
  }
});
document.addEventListener("input", (ev) => {
  const el = ev.target as HTMLTextAreaElement;
  if (el.id !== "t-texto") return;
  el.style.height = "auto";
  el.style.height = `${Math.min(el.scrollHeight, 240)}px`;
});

document.addEventListener("change", (ev) => {
  const el = ev.target as HTMLInputElement;
  if (el.dataset.anexo !== undefined) {
    el.checked ? anexos.add(el.dataset.anexo) : anexos.delete(el.dataset.anexo);
    const qtd = document.querySelector("#t-qtd");
    if (qtd) qtd.textContent = `Anexar${anexos.size ? ` (${anexos.size})` : ""}`;
  }
  if (el.id === "t-agente") agenteTarefa = el.value;
  if (el.id === "t-testar") testarDepois = el.checked;
  if (el.id === "t-esforco") esforcoTarefa = el.value;
  if (el.id === "np-modelo") atualizarAgentesDoModelo();
});

document.addEventListener("input", (ev) => {
  const el = ev.target as HTMLInputElement;
  if (el.dataset.popBusca !== undefined && seletor) {
    seletor.busca = el.value;
    desenharSeletor();
    const b = document.querySelector<HTMLInputElement>("[data-pop-busca]");
    b?.focus();
    b?.setSelectionRange(el.value.length, el.value.length);
    return;
  }
  if (el.id === "t-filtro") {
    const f = el.value.toLowerCase();
    document.querySelectorAll<HTMLElement>("#t-anexos label").forEach((l) => (l.style.display = l.textContent!.toLowerCase().includes(f) ? "" : "none"));
  }
});

function atualizarAgentesDoModelo() {
  const sel = document.querySelector<HTMLSelectElement>("#np-modelo");
  if (!sel) return;
  const m = geral.modelosProjeto.find((x) => x.id === sel.value);
  const nomes = (m?.agentes ?? []).map((id) => geral.presets.find((p) => p.id === id)?.nome ?? id);
  $("#np-agentes").textContent = `Time inicial: ${nomes.join(", ")}.`;
}

if (naTauri) {
  listen<{ projetoId: string; texto: string }>("tarefa-progresso", (ev) => {
    progresso.push(ev.payload.texto);
    if (ev.payload.texto.startsWith("Etapa ")) inicioEtapa = Date.now();
    const el = document.querySelector("#t-progresso");
    if (el) el.innerHTML = htmlProgresso();
    const parar = document.querySelector("#t-parar");
    if (parar) parar.innerHTML = htmlParar();
    if (vista === "projeto" && aba === "tarefa") rolarConversa();
  });
}

(async () => {
  versaoApp = naTauri ? await getVersion().catch(() => "") : "0.0.2";
  await recarregarGeral();
  await carregarIas();
  vista = "painel" as typeof vista;
  carregarConsumo();
  setInterval(carregarConsumo, 5 * 60 * 1000);
  // Procura versão nova pouco depois de abrir (e a cada 6 h), sem incomodar se não houver.
  if (naTauri) {
    setTimeout(() => verificarAtualizacao(true), 4000);
    setInterval(() => verificarAtualizacao(true), 6 * 60 * 60 * 1000);
  }
  // Browser preview only: ?vista=provedores, ?vista=projeto:agentes, ?vista=vazio…
  const inicial = naTauri ? null : new URLSearchParams(location.search).get("vista");
  if (inicial?.startsWith("projeto")) {
    aba = (inicial.split(":")[1] as typeof aba) || "tarefa";
    return abrirProjeto(geral.projetos[0].id);
  }
  if (inicial) vista = inicial as typeof vista;
  await render();
  if ((vista as string) === "novo") atualizarAgentesDoModelo();
})();

document.addEventListener("scroll", (ev) => {
  if (seletor && !(ev.target instanceof Element && ev.target.closest(".pop"))) fecharSeletor();
}, true);
window.addEventListener("resize", () => fecharSeletor());

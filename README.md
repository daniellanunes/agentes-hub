# Agentes Hub

App desktop (Tauri 2 + Rust) para trabalhar com **agentes de IA pré-configurados por projeto**.
Cada projeto começa com um time pronto (orquestrador, arquiteto, front-end, back-end, revisor…), que você ajusta, amplia ou reduz.
Ele usa **qualquer IA**, seja pela conta (assinatura) ou por chave de API, com foco em **economia** e **entrega de resultados**.

Inspirado nas ideias do OpenBot, mas escrito do zero, mais leve (Tauri em vez de Electron) e com as chaves no cofre do Windows.

## Como rodar

```powershell
npm install
npm run tauri dev      # desenvolvimento
npm run tauri build    # instalador (NSIS) em src-tauri/target/release/bundle
```

Testes do back-end: `cd src-tauri; cargo test`. Para o teste real com o Ollama: `cargo test -- --ignored e2e_ollama`.

## IAs: o que cada pessoa precisa instalar

O Hub não traz as IAs dentro dele e não depende de nenhum outro app (nem do OpenBot).
Em **Ajustes › IAs e contas**, cada IA sem programa tem o botão **Instalar**, que roda o instalador oficial, e depois **Entrar na conta**.

| IA | Instalador oficial | Login |
|---|---|---|
| Claude | `irm https://claude.ai/install.ps1 \| iex` | conta Claude |
| Gemini (Antigravity CLI) | `irm https://antigravity.google/cli/install.ps1 \| iex` | conta Google |
| OpenCode (modelos grátis) | `npm install -g opencode-ai` (precisa do Node.js) | nenhum |
| Codex | `npm install -g @openai/codex` (precisa do Node.js) | conta ChatGPT |
| APIs pagas | nada | chave colada em Ajustes |
| Ollama | ollama.com/download | nenhum |

## Conceitos

| Conceito | Onde fica |
|---|---|
| Projeto | qualquer pasta; o app cria `.agentes-hub/` dentro dela |
| Agentes do projeto | `.agentes-hub/agentes.json` (editável pela tela **Agentes**) |
| Contexto do projeto | `.agentes-hub/contexto.md` (vai em toda tarefa e entra no cache) |
| Memória curta do agente | `.agentes-hub/memoria/<agente>.md` (últimos resumos, máx. 4 KB) |
| Relatórios | `.agentes-hub/relatorios/<data>_<agente>.md` |
| Registro de entregas (custo/tokens) | `.agentes-hub/entregas.jsonl` |
| Backup de arquivos sobrescritos | `.agentes-hub/backup/<data>/` |
| Configuração do app e catálogo de modelos | `%APPDATA%\agentes-hub\` |
| Chaves de API | Gerenciador de Credenciais do Windows (serviço `agentes-hub`) |

### Modelos de projeto
`web`, `mobile`, `api`, `conteudo` e `completo`. Cada um define quais agentes pré-configurados o projeto recebe.
Na tela **Agentes** dá para editar tudo: prompt, nível, modelos preferidos, palavras-chave, pasta de saída e limite de gasto. Também dá para adicionar outro pré-configurado, criar um agente do zero, remover ou "restaurar padrão".

### IAs suportadas
- **Conta/assinatura (custo por token = 0):** Claude Code (`claude`), Codex (`codex`), Gemini CLI (`gemini`). O botão "Entrar na conta" abre o login do CLI num terminal.
- **Chave de API:** Anthropic, OpenAI, Google Gemini, Groq, DeepSeek, OpenRouter, xAI e Mistral.
- **Local (grátis):** Ollama.

O **catálogo de modelos** (tela *IAs, contas e chaves*) é editável: nível, preço por milhão de tokens e ativo/inativo. O botão "Ver modelos da conta" lista os modelos que a sua chave enxerga. **Os preços que vêm de fábrica são estimativas.** Confira no site de cada provedor.

## Economia

1. **Roteamento sem custo:** o agente (modo Automático, por palavras-chave) e o nível da tarefa (agentes em "Auto") são escolhidos por heurística local, sem chamar IA.
2. **Ordem das rotas:** modelos preferidos do agente → nível certo → conta/assinatura → local (Ollama, só no econômico) → API mais barata. Se uma falhar, tenta a próxima.
3. **Orçamentos:** limite mensal global, por projeto e por agente. Modelos pagos cuja estimativa passa do saldo ficam de fora; os gratuitos continuam.
4. **Contexto enxuto:** só vai o contexto do projeto, a memória curta do agente e os arquivos que você anexar (com teto de caracteres). A lista de arquivos do projeto é opcional.
5. **Cache:** as instruções e o contexto vão num bloco estável. Na Anthropic há `cache_control` explícito; OpenAI, DeepSeek e Gemini fazem cache automático do prefixo.
6. **Claude Code enxuto:** pela conta, o app chama o `claude` sem ferramentas, sem MCP e com o prompt do agente no lugar do padrão (`--tools "" --strict-mcp-config --system-prompt-file`). Uma tarefa pequena caiu de ~41.800 para ~1.900 tokens de entrada.
7. **Respostas curtas:** limite de tokens de saída por agente e instrução para não repetir o enunciado.

## Entregas

O agente escreve arquivos neste formato:

```
<<<ARQUIVO caminho/relativo.ext
conteúdo completo
>>>ARQUIVO
```

O app grava cada arquivo **dentro do projeto**. Ele recusa caminhos absolutos, `..`, `.git` e `.agentes-hub`. O arquivo anterior vai antes para o backup. Depois, o app:

- escreve o relatório da tarefa (IA usada, tokens, custo, arquivos, resposta);
- registra a entrega no `entregas.jsonl` (é o que alimenta o **Painel de entregas**);
- atualiza a memória curta do agente;
- se ligado em *Economia e ajustes*, acrescenta a entrega à nota do projeto no Obsidian.

## Limitações conhecidas (v0.1)

- O **Gemini CLI com conta pessoal** foi descontinuado pelo Google (migração para o Antigravity). Use a chave de API do Gemini.
- Os argumentos dos CLIs podem mudar entre versões; eles ficam no catálogo (`%APPDATA%\agentes-hub\catalogo.json`).
- O orquestrador planeja e indica qual agente faz cada etapa, mas ainda não dispara as etapas sozinho (próximo passo: pipeline multiagente).

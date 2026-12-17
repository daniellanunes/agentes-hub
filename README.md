# Agentes Hub

App para Windows que organiza **times de agentes de IA por projeto**. Cada projeto já começa com um time pronto: orquestrador, arquiteto, front-end, back-end, revisor, documentador e outros. Você ajusta, amplia ou reduz esse time.

O Hub usa **as IAs que você já tem**:

- as contas que você já paga (Claude, Gemini, ChatGPT, Copilot, Cursor, Grok…), sem custo por tarefa;
- modelos grátis (OpenCode e Ollama);
- chaves de API, cobradas por uso.

Ele escolhe a IA mais econômica que dá conta da tarefa, grava os arquivos entregues dentro do projeto e registra tudo o que foi feito.

O Hub é feito em Tauri 2 + Rust, é leve e **não depende de nenhum outro programa**. Cada IA se instala pelo próprio Hub, com o instalador oficial dela.

> Versão atual: **0.0.5**.

---

## Sumário

1. [Instalação](#1-instalação)
2. [Primeiro uso: conectar uma IA](#2-primeiro-uso-conectar-uma-ia)
3. [Criar um projeto](#3-criar-um-projeto)
4. [Pedir uma tarefa](#4-pedir-uma-tarefa)
5. [Time de agentes: editar, criar e remover](#5-time-de-agentes-editar-criar-e-remover)
6. [Sobre o projeto e Histórico](#6-sobre-o-projeto-e-histórico)
7. [Início: painel de entregas](#7-início-painel-de-entregas)
8. [Ajustes › IAs e contas](#8-ajustes--ias-e-contas)
9. [Ajustes › Aparência e gastos](#9-ajustes--aparência-e-gastos)
10. [Como o Hub economiza](#10-como-o-hub-economiza)
11. [Onde ficam os arquivos](#11-onde-ficam-os-arquivos)
12. [Problemas comuns](#12-problemas-comuns)
13. [Para desenvolvedores](#13-para-desenvolvedores)

---

## 1. Instalação

1. Baixe o instalador **`Agentes-Hub_0.0.5_x64-setup.exe`** na [página de versões (Releases)](https://github.com/daniellanunes/agentes-hub/releases/latest), em *Assets*.
2. Dê dois cliques e siga os passos. O Windows pode mostrar o aviso "O Windows protegeu o computador", porque o instalador ainda não é assinado. Nesse caso, clique em **Mais informações › Executar assim mesmo**.
3. Abra o **Agentes Hub** pelo menu Iniciar.

Não precisa instalar mais nada antes. As IAs são instaladas depois, de dentro do Hub, só as que você quiser usar.

**Rodando em segundo plano:** fechar a janela no X não fecha o Hub, só esconde a janela. As tarefas em andamento continuam, e o ícone do Hub fica na bandeja, perto do relógio do Windows:
- clique no ícone para abrir a janela de novo;
- para fechar de vez, clique com o botão direito no ícone e escolha **Sair do Agentes Hub**.

Abrir o Hub pelo atalho enquanto ele está na bandeja só traz a janela de volta, sem abrir uma segunda cópia.

## 2. Primeiro uso: conectar uma IA

O Hub precisa de **pelo menos uma IA conectada**. Abra **Ajustes** (menu lateral) › aba **IAs e contas**.

Opção mais simples, sem conta e sem pagar: no cartão **OpenCode (modelos grátis)**, clique em **Instalar**. Em alguns segundos ele aparece como *pronto* e já serve para tarefas simples.

Para usar uma assinatura que você já tem (Claude, Gemini, ChatGPT…):

1. Na seção **Outros agentes**, ache a IA e clique em **Instalar**.
   - Abre uma janela do PowerShell com o instalador oficial. Espere terminar.
   - O cartão mostra "Instalando…" e percebe sozinho quando acabar.
2. Clique em **Entrar na conta**.
   - Abre uma janela de login. Em geral ela abre o navegador para você confirmar a conta.
3. Quando o login termina, a IA **sobe para Contas conectadas**. Ali aparecem:
   - quantos modelos ela tem;
   - quanto do seu plano ainda resta e quando ele reinicia.

Para usar uma **chave de API**, cole a chave no cartão do provedor, na seção **Chaves de API**, e clique em **Salvar**. A chave fica no Gerenciador de Credenciais do Windows, e não em arquivo.

## 3. Criar um projeto

1. No menu lateral, clique em **Novo projeto**.
2. Escolha uma **pasta**. Pode ser uma pasta vazia ou um projeto que já existe.
3. Escolha o **modelo de projeto**. Ele define quais agentes vêm no time:

   | Modelo | Time inicial |
   |---|---|
   | **Site / aplicação web** | orquestrador, arquiteto, front-end, back-end, revisor, documentador |
   | **App mobile** | orquestrador, arquiteto, mobile, back-end, revisor, devops |
   | **API / back-end** | orquestrador, arquiteto, back-end, dados, revisor, devops |
   | **Conteúdo / marketing** | orquestrador, redator, SEO, revisor |
   | **Completo** | todos os agentes disponíveis |

4. Opcional: escreva **Sobre o projeto**, ou seja, do que se trata, a tecnologia e as regras. Esse texto vai em toda tarefa.

O projeto aparece no menu lateral, junto com quanto já gastou no mês. O Hub cria uma pasta `.agentes-hub` dentro do projeto para guardar o time, os relatórios e o histórico.

Ao abrir o projeto você vê uma **conversa** com o time. No topo ficam dois botões:
- **Abrir pasta:** abre a pasta do projeto no Explorer.
- **Configurar projeto:** abre as configurações, separadas da conversa:
  - Time de agentes;
  - Sobre o projeto;
  - Histórico;
  - **Definir limite:** teto de gasto em US$ por mês só para esse projeto;
  - **Remover da lista:** tira o projeto do Hub. A pasta e os arquivos **não** são apagados.

  O link **Voltar à conversa** leva de volta.

## 4. Pedir uma tarefa

A página do projeto funciona como uma conversa:
- seus pedidos aparecem à direita;
- as respostas dos agentes aparecem à esquerda.

Escreva o pedido na caixa de baixo, em português normal. Por exemplo: "Crie a página de contato com formulário e validação".
- **Enter** envia.
- **Shift+Enter** quebra a linha.

Na linha abaixo da caixa ficam as opções do pedido:

- **Quem faz:**
  - **Automático:** o Hub escolhe o agente pelas palavras do pedido, sem gastar nada com isso.
  - Ou escolha um agente (Front-end, Back-end, Revisor…).
- **IA:**
  - **Automático:** usa as IAs preferidas do agente, na ordem.
  - Ou escolha um modelo específico. O seletor mostra cada IA conectada, os modelos dela e o nível de cada um. Os níveis são *Econômico*, *Padrão* e *Premium*; os modelos de conta aparecem como "no plano".
- **Esforço:** quanto a IA "pensa" antes de responder.
  - **Do agente:** usa o esforço configurado no agente.
  - **Baixo**, **Médio**, **Alto** ou **Máximo**: mais esforço deixa a resposta melhor, mas mais lenta e com mais consumo do plano.
  - Funciona com Claude, Gemini e os agentes que oferecem níveis de esforço.
- **Anexar:** escolha arquivos do projeto para o agente ler. Ali também ficam duas opções:
  - enviar a lista de arquivos do projeto;
  - executar ou não as etapas do Orquestrador.
- **Ver quem vai fazer:** mostra, antes de enviar, qual agente e qual IA seriam usados e a estimativa de custo.
- **Abrir pasta** e **Configurar:** os mesmos botões do topo, repetidos aqui para você não precisar rolar a conversa até em cima.

Enquanto o time trabalha, a resposta mostra o andamento passo a passo, o tempo decorrido e quanto falta. A estimativa usa o tempo que cada agente costuma levar nas suas entregas anteriores; num plano em etapas, ela vale para o plano todo. Quando termina, a resposta traz:
- o resumo do que foi feito;
- os **arquivos gravados** no projeto (um arquivo que já existia vai antes para o backup);
- a IA usada, o custo e o tempo.

O link **Abrir relatório** mostra tudo em detalhe. Se a IA falhar, aparece só o motivo, sem códigos técnicos.

### Pedidos grandes: o Orquestrador executa o plano

Quando quem atende é o **Orquestrador** (escolhido por você ou pelo modo Automático), o trabalho acontece em duas partes:

1. O Orquestrador divide o pedido em etapas, no máximo 8, e diz qual agente faz cada uma.
2. O Hub **executa as etapas em sequência**, chamando cada agente. Cada etapa recebe:
   - o pedido original;
   - a descrição da etapa dela;
   - o que as etapas anteriores entregaram, já com os arquivos que elas gravaram;
   - os arquivos do projeto citados na etapa.

Enquanto roda, a resposta mostra a etapa atual. O botão **Parar depois desta etapa** interrompe o plano com segurança: a etapa em andamento termina e as seguintes não rodam.

No fim, as etapas aparecem dentro da resposta do Orquestrador. Para cada etapa a lista mostra:
- o agente, a IA e o custo;
- o que foi pedido;
- os arquivos gravados e o relatório.

Se uma etapa falhar, as seguintes não rodam, porque dependem dela, e o motivo aparece na lista.

Para receber **só o plano**, sem executar: em *Opções avançadas*, desligue "Quando o Orquestrador atender, executar as etapas do plano".

## 5. Time de agentes: editar, criar e remover

Aba **Time de agentes** do projeto. Cada cartão é um agente com o seu mascote. Clique em **Editar** para mudar:

| Campo | O que faz |
|---|---|
| **Nome** e **Papel** | Como o agente aparece na tela. |
| **Descrição** | Resumo do que ele faz. O orquestrador lê isso para decidir quem faz cada etapa. |
| **Instruções do agente** | O "prompt" do agente: como ele trabalha, regras e formato da entrega. |
| **Nível de modelo** | *Econômico*, *Padrão*, *Premium* ou *Auto*. No Auto, o Hub decide o nível pelo tamanho do pedido. |
| **Esforço** | Esforço padrão do agente (Baixo, Médio, Alto ou Máximo). |
| **Máx. tokens de resposta** | Tamanho máximo da resposta. **Deixe vazio para sem limite.** Só vale para IAs por chave de API: as contas seguem o limite do próprio plano. |
| **Limite mensal (US$)** | Quanto esse agente pode gastar por mês em APIs pagas. Vazio = sem limite. |
| **IAs preferidas, em ordem** | Clique em **Escolher IAs…** e marque os modelos. A primeira IA da lista que estiver pronta atende; se ela falhar ou estiver sem limite, passa para a próxima. |
| **Palavras-chave** | Separadas por vírgula. No modo Automático, um pedido com essas palavras vai para esse agente. |
| **Pasta de saída** | Onde, dentro do projeto, o agente grava os arquivos. Vazio = raiz do projeto. |
| **Pode gravar arquivos** | Desligado: o agente só responde, sem criar arquivos. |
| **Ativo** | Desligado: o agente sai do time sem ser apagado. |

Na mesma aba você também pode:
- adicionar outro agente pré-configurado;
- criar um agente do zero;
- remover um agente;
- clicar em **Restaurar**, que volta um agente pré-configurado para a configuração de fábrica.

## 6. Sobre o projeto e Histórico

- **Sobre o projeto:** o contexto que vai em toda tarefa, como objetivo, tecnologia, padrões e o que evitar. Quanto mais claro, melhores as entregas. Ele fica em `.agentes-hub/contexto.md`.
- **Histórico:** todas as tarefas do projeto, com data, agente, IA, tokens, custo e arquivos gravados. Cada uma tem o seu relatório.

### Comando de teste: o Hub testa e devolve o erro para o agente

Os agentes escrevem arquivos, mas não rodam nada no seu PC. Quem testa é o Hub.

1. Em **Configurar › Sobre o projeto › Comando de teste**, escreva o comando que roda os testes do projeto. Por exemplo:
   - `python -m pytest -q`
   - `npm test`
   - `cargo test`

   O Hub sugere um comando pelos arquivos do projeto.
2. Depois que um agente grava arquivos, o Hub roda esse comando na pasta do projeto. O resultado aparece na conversa como **Teste passou** ou **Teste falhou**, com a saída.
3. Se falhar, o Hub manda a saída do erro para o agente que escreveu o código. O agente corrige e o Hub testa de novo, até 3 vezes. As correções aparecem dentro da resposta.
4. Num plano do Orquestrador, o teste roda uma vez no fim do plano, porque no meio dele o código ainda está pela metade.

Cuidados com o comando:
- É sempre o comando que **você** definiu, nunca um inventado pela IA.
- Use um comando que termine sozinho. Um comando que abre o app fica esperando até o limite de 10 minutos.
- As ferramentas do comando (Python, pytest, Node…) precisam estar instaladas no PC.
- Para não testar um pedido específico, desmarque **Rodar o comando de teste depois** em **Anexar**.

## 7. Início: painel de entregas

A tela **Início** reúne todos os projetos:
- entregas no mês;
- arquivos criados;
- tokens usados;
- gasto contra o limite mensal;
- a lista de entregas, com o agente, a IA (e o nível) e o custo de cada uma.

Na barra lateral, **Restante nas contas** mostra o quanto ainda resta de cada plano conectado, como a sessão de 5 h e a semana. O botão ↻ atualiza esses números.

## 8. Ajustes › IAs e contas

A tela é dividida assim:

| Seção | O que tem |
|---|---|
| **Contas conectadas** | IAs instaladas e com login. Mostra o plano, a conta e o consumo. O botão **Sair da conta** desconecta a IA, e o cartão desce para *Outros agentes*. |
| **Outros agentes** | IAs por conta ainda não conectadas: Claude, Gemini, ChatGPT (Codex), GitHub Copilot, Cursor, Grok, Kimi Code, Devin, Cline, Mistral Vibe, Qwen Code, Pi e Muse. O fluxo é **Instalar › Entrar na conta**, e depois ela sobe para *Contas conectadas*. |
| **Grátis** | **OpenCode**, com modelos grátis e sem login, e **Ollama**, com modelos locais no seu PC. Para o Ollama, instale pelo site ollama.com e baixe um modelo (`ollama pull qwen2.5:1.5b`). |
| **Chaves de API** | Anthropic, OpenAI, Google Gemini, Groq, DeepSeek, OpenRouter, xAI (Grok), Mistral e Inception (Mercury). Cole a chave, clique em **Salvar** e use **Ver modelos** para listar o que a chave enxerga. O link **Onde pegar** leva à página de chaves do provedor. |
| **Mais agentes do registro ACP** | Clique em **Ver agentes** para listar todos os agentes do registro oficial ACP (Amp, Goose, Junie, Qoder, Kilo e outros). Há uma busca. **Adicionar** coloca o agente em *Outros agentes*, e daí é só instalar. |
| **Provedor personalizado** | Para um servidor seu com API no formato da OpenAI (LM Studio, vLLM, servidor da empresa). Informe nome, endereço (`https://servidor/v1`) e chave, se houver. O Hub busca os modelos sozinho. |

**Como os agentes por conta funcionam:**
- Eles seguem o **ACP (Agent Client Protocol)**, o padrão aberto para conversar com agentes de IA.
- O Hub baixa cada agente do registro oficial, confere o arquivo (sha256) e guarda tudo numa pasta própria, `%APPDATA%\agentes-hub\acp`.
- Ao entrar na conta, o Hub pergunta ao agente **quais modelos e níveis de esforço ele tem** e coloca todos no catálogo.
- O botão **Atualizar modelos** refaz essa consulta.
- Alguns agentes precisam do **Node.js** instalado. O registro avisa quando é o caso.

**Catálogo de modelos e preços (avançado):** fica no fim da tela. Ali dá para:
- ligar ou desligar modelos;
- mudar o nível (Econômico, Padrão ou Premium);
- ajustar o preço por milhão de tokens;
- adicionar um modelo pelo id.

Os preços de fábrica são estimativas. Confira no site de cada provedor.

Botões do topo:
- **Atualizar modelos:** pergunta a todas as contas e agentes conectados quais modelos eles têm.
- **Atualizar consumo:** relê o quanto resta de cada plano.

## 9. Ajustes › Aparência e gastos

| Opção | O que faz |
|---|---|
| **Aparência** | Tema claro, escuro ou automático (segue o Windows). |
| **Usar primeiro as contas e os modelos grátis** | Ligado: o Hub tenta as assinaturas e os modelos grátis antes de qualquer API paga. |
| **Usar modelos locais do Ollama** | Usa o Ollama nas tarefas de nível econômico. |
| **Limite de gasto por mês (US$)** | Teto global de gasto com APIs pagas. 0 = sem limite. Quando o teto chega, os modelos pagos param de ser usados; as contas e os modelos grátis continuam. |
| **Máx. de caracteres de contexto por tarefa** | Quanto texto (contexto e arquivos anexados) pode ir em cada tarefa. Menos texto deixa a tarefa mais barata. |
| **Obsidian** | Ligado: cada entrega é anotada na nota do projeto, dentro da pasta de notas que você escolher. |

### Atualizações

No fim da tela fica a seção **Atualizações**:
- mostra a **versão instalada**;
- o botão **Verificar atualização** consulta a página de versões do GitHub.

Se houver versão nova:
- aparece o que mudou e o botão **Baixar e instalar**;
- o Hub baixa o instalador oficial, abre o instalador e fecha;
- seus projetos, ajustes e contas continuam.

O Hub também procura sozinho, alguns segundos depois de abrir e a cada 6 horas. Quando acha versão nova, aparece **Nova versão X · atualizar** na barra lateral, acima de Ajustes.

Os gastos podem ter limite em três lugares: **global** (aqui), **por projeto** (botão *Definir limite*) e **por agente** (campo *Limite mensal*).

## 10. Como o Hub economiza

1. **Escolha sem custo:** o agente e o nível da tarefa são escolhidos por regras locais, sem chamar uma IA para isso.
2. **Ordem das rotas:** modelos preferidos do agente › nível certo › contas que você já paga › modelos grátis/locais › API mais barata. Se uma falha, tenta a próxima.
3. **Limites:** um modelo pago cuja estimativa passa do saldo fica de fora; os grátis continuam.
4. **Contexto enxuto:** só vão o contexto do projeto, a memória curta do agente e os arquivos anexados, com teto de tamanho.
5. **Cache:** as instruções vão num bloco estável, e as APIs que têm cache cobram menos pela parte repetida.
6. **Claude enxuto:** pela conta, o Claude é chamado sem ferramentas e sem MCP, só com o prompt do agente. Uma tarefa pequena caiu de ~41.800 para ~1.900 tokens de entrada.

## 11. Onde ficam os arquivos

| O quê | Onde |
|---|---|
| Time do projeto | `<projeto>\.agentes-hub\agentes.json` |
| Contexto do projeto | `<projeto>\.agentes-hub\contexto.md` |
| Memória curta de cada agente | `<projeto>\.agentes-hub\memoria\<agente>.md` |
| Relatórios das tarefas | `<projeto>\.agentes-hub\relatorios\` |
| Registro de entregas (custo e tokens) | `<projeto>\.agentes-hub\entregas.jsonl` |
| Backup de arquivos sobrescritos | `<projeto>\.agentes-hub\backup\<data>\` |
| Ajustes e catálogo de modelos | `%APPDATA%\agentes-hub\` |
| Agentes instalados pelo registro ACP | `%APPDATA%\agentes-hub\acp\` |
| Chaves de API | Gerenciador de Credenciais do Windows (serviço `agentes-hub`) |

**Como os arquivos são gravados:** a entrega só grava **dentro da pasta do projeto**. Caminhos absolutos, `..`, `.git` e `.agentes-hub` são recusados.

## 12. Problemas comuns

| Problema | O que fazer |
|---|---|
| A IA não aparece como pronta depois do login | Espere alguns segundos. Nos agentes, clique em **Já entrei, conferir**. |
| "CLI sem login" no Claude ou no Gemini | Clique em **Entrar na conta** e termine o login na janela que abrir. |
| O agente pede Node.js | Instale o Node.js LTS (nodejs.org) e clique em **Instalar** de novo. |
| A tarefa usou outra IA | A primeira IA preferida não estava pronta ou estava sem limite. Veja no relatório qual foi usada e por quê. |
| "Sem saldo" em API paga | Aumente o limite em *Aparência e gastos*, no projeto ou no agente, ou use uma conta ou um modelo grátis. |
| Quero tirar uma IA | Contas: **Sair da conta**. Agentes adicionados do registro e provedores personalizados: **Remover**. Chaves: **Apagar**. |

## 13. Para desenvolvedores

```powershell
npm install
npm run tauri dev      # desenvolvimento (Vite na porta 1430)
npm run tauri build    # instalador NSIS em src-tauri\target\release\bundle\nsis
```

Testes do back-end: `cd src-tauri; cargo test --lib`. Os testes com IAs de verdade são marcados `#[ignore]`. Para rodar um deles: `cargo test --lib e2e_acp_opencode -- --ignored --nocapture`.

**Estrutura:**
- `src/`: interface em TypeScript puro + Vite (`main.ts`, `style.css`, `demo.ts` com dados de mentira para a prévia no navegador).
- `src-tauri/src/`:
  - `lib.rs`: comandos do app.
  - `router.rs`: escolha da IA.
  - `llm.rs`: chamadas às APIs e aos programas.
  - `acp.rs`: conector ACP.
  - `contas.rs`: consumo dos planos.
  - `instalar.rs`: instaladores oficiais.
  - `presets.rs`: agentes e catálogo de fábrica.
  - `tarefa.rs`: execução e gravação das entregas.

**Formato da entrega** que o agente usa para gravar arquivos:

```
<<<ARQUIVO caminho/relativo.ext
conteúdo completo
>>>ARQUIVO
```

**Limitações da 0.0.5:**
- Os argumentos dos programas de cada IA podem mudar entre versões. Eles ficam no catálogo (`%APPDATA%\agentes-hub\catalogo.json`), e o Hub os atualiza sozinho a cada versão.
- O instalador não é assinado digitalmente.

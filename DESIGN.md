---
name: Agentes Hub
description: Painel de entregas de agentes de IA lido como partitura (Labanotation) em papel branco e tinta.
colors:
  papel: "#ffffff"
  tinta: "#111111"
  tinta-press: "#333333"
  tinta-2: "#4a4a4a"
  tinta-3: "#6b6b6b"
  fio: "#d4d4d4"
  compasso: "#e6e6e6"
  papel-2: "#f6f6f4"
  erro: "#c8102e"
  erro-fundo: "#fbe9ec"
  parcial: "#9a6200"
  ok: "#1d6b3a"
  trilho-texto: "#d9d9d9"
  trilho-rotulo: "#8f8f8f"
  trilho-hover: "#262626"
  trilho-fio: "#2e2e2e"
typography:
  display:
    fontFamily: "Saira Extra Condensed, Arial Narrow, sans-serif"
    fontSize: "34px"
    fontWeight: 700
    lineHeight: 1
    letterSpacing: "0.01em"
  numeral:
    fontFamily: "Saira Extra Condensed, Arial Narrow, sans-serif"
    fontSize: "30px"
    fontWeight: 500
    lineHeight: 1.05
  headline:
    fontFamily: "Saira Extra Condensed, Arial Narrow, sans-serif"
    fontSize: "19px"
    fontWeight: 700
    letterSpacing: "0.06em"
  title:
    fontFamily: "Saira Extra Condensed, Arial Narrow, sans-serif"
    fontSize: "17px"
    fontWeight: 700
    letterSpacing: "0.04em"
  body:
    fontFamily: "Segoe UI Variable Text, Segoe UI, system-ui, sans-serif"
    fontSize: "13.5px"
    fontWeight: 400
    lineHeight: 1.45
    fontFeature: "tnum"
  body-small:
    fontFamily: "Segoe UI Variable Text, Segoe UI, system-ui, sans-serif"
    fontSize: "12.5px"
    fontWeight: 400
    lineHeight: 1.45
  label:
    fontFamily: "Saira Extra Condensed, Arial Narrow, sans-serif"
    fontSize: "13px"
    fontWeight: 500
    letterSpacing: "0.12em"
  button:
    fontFamily: "Segoe UI Variable Text, Segoe UI, system-ui, sans-serif"
    fontSize: "13px"
    fontWeight: 600
  mono:
    fontFamily: "Cascadia Mono, Consolas, monospace"
    fontSize: "12.5px"
    lineHeight: 1.55
rounded:
  none: "0px"
spacing:
  xs: "4px"
  sm: "8px"
  md: "12px"
  lg: "16px"
  xl: "24px"
  2xl: "32px"
  page-y: "28px"
  page-x: "36px"
  trilho: "248px"
  pauta: "92px"
components:
  button-primary:
    backgroundColor: "{colors.tinta}"
    textColor: "{colors.papel}"
    typography: "{typography.button}"
    rounded: "{rounded.none}"
    padding: "0 16px"
    height: "36px"
  button-primary-hover:
    backgroundColor: "{colors.tinta-press}"
    textColor: "{colors.papel}"
  button-secondary:
    backgroundColor: "{colors.papel}"
    textColor: "{colors.tinta}"
    typography: "{typography.button}"
    rounded: "{rounded.none}"
    padding: "0 16px"
    height: "36px"
  button-secondary-hover:
    backgroundColor: "{colors.compasso}"
  button-danger:
    backgroundColor: "{colors.papel}"
    textColor: "{colors.erro}"
    rounded: "{rounded.none}"
    padding: "0 16px"
    height: "36px"
  button-danger-hover:
    backgroundColor: "{colors.erro-fundo}"
  button-mini:
    padding: "0 10px"
    height: "28px"
  button-disabled:
    backgroundColor: "{colors.compasso}"
    textColor: "{colors.tinta-3}"
  input:
    backgroundColor: "{colors.papel}"
    textColor: "{colors.tinta}"
    typography: "{typography.body}"
    rounded: "{rounded.none}"
    padding: "8px 10px"
    height: "36px"
  nav-item:
    backgroundColor: "{colors.tinta}"
    textColor: "{colors.trilho-texto}"
    typography: "{typography.body}"
    padding: "8px 20px"
  nav-item-hover:
    backgroundColor: "{colors.trilho-hover}"
    textColor: "{colors.papel}"
  nav-item-active:
    backgroundColor: "{colors.papel}"
    textColor: "{colors.tinta}"
  tab:
    textColor: "{colors.tinta-3}"
    height: "42px"
  tab-active:
    textColor: "{colors.tinta}"
  table-header:
    backgroundColor: "{colors.papel}"
    textColor: "{colors.tinta-3}"
    typography: "{typography.label}"
    padding: "10px 12px 8px"
  table-row-hover:
    backgroundColor: "{colors.compasso}"
  table-row-detail:
    backgroundColor: "{colors.papel-2}"
  staff-column:
    width: "92px"
    height: "44px"
  bar-line-today:
    backgroundColor: "{colors.compasso}"
    textColor: "{colors.tinta}"
    height: "26px"
  tag:
    textColor: "{colors.tinta-2}"
    rounded: "{rounded.none}"
    padding: "0 8px"
    height: "22px"
---

# Design System: Agentes Hub

## Overview

**Creative North Star: "A Partitura de Entregas"**

O Agentes Hub registra o trabalho dos agentes como uma partitura de dança (Labanotation): o tempo corre pela pauta, cada entrega é um bloco cujo comprimento é o tempo exato que levou, e o preenchimento do bloco diz o nível do modelo. Tudo é tinta sobre papel branco: fios de 1 px, cantos retos, nenhuma cor decorativa. A informação mora na forma (altura, lado, textura), não no matiz.

A densidade é alta e calma. O painel mostra numa só tela o que foi entregue, por quem, com qual IA, em quanto tempo e por quanto, e o custo nunca fica atrás de um clique: está em cada projeto no trilho, na linha de medidas e no medidor de limite no rodapé do trilho. O trilho de navegação é a única massa escura: tinta preta com texto claro, que ancora a página e deixa a área de trabalho inteira para o papel.

O sistema recusa o dashboard escuro com cartões de métricas, gradientes e acento roxo. Não há cartões flutuantes, sombras de superfície ou ícones decorativos; a hierarquia vem de peso tipográfico, caixa alta espaçada e fios.

**Key Characteristics:**
- Papel branco, tinta quase preta, uma única faixa cinza (#E6E6E6) para "agora", seleção e hover.
- Cor semântica escassa: vermelho só em falha/limite, âmbar só em parcial, verde só em entregue.
- Duas vozes tipográficas: Saira Extra Condensed para títulos, números e rótulos; Segoe UI Variable para tudo que se lê como frase.
- A pauta como assinatura: altura = duração, preenchimento = nível, lado = grátis ou pago.
- Planos e retos: raio zero, fios de 1 px, sombra só em camadas sobrepostas (diálogo, aviso).

## Colors

Uma paleta de impressão: papel, tinta em três tons, um fio, uma faixa de compasso e três cores de status que só aparecem quando há algo a dizer.

### Primary
- **Tinta** (#111111): texto principal, fios fortes (sob o cabeçalho, sob o `th`, nas barras de dia), o fundo do trilho, o botão primário, as linhas da pauta e o preenchimento dos blocos. É a "cor de marca" do sistema.
- **Tinta Pressionada** (#333333): só o hover do botão primário.

### Neutral
- **Papel** (#FFFFFF): fundo de toda a área de trabalho, do cabeçalho fixo da tabela e dos botões secundários.
- **Papel Dois** (#F6F6F4): a segunda camada neutra, levemente quente; linha expandida de detalhe, blocos de código e resposta (`pre`).
- **Faixa de Compasso** (#E6E6E6): o único realce. Hover e linha aberta na tabela, barra de "Hoje", etapa atual no progresso ao vivo, hover do botão secundário, fundo do botão desabilitado.
- **Tinta Dois** (#4A4A4A): texto secundário (subtítulos, legenda, nomes de dia nas barras); 8,9:1 sobre o papel.
- **Tinta Três** (#6B6B6B): rótulos em caixa alta, cabeçalhos de tabela, abas inativas; 5,3:1 sobre o papel.
- **Fio** (#D4D4D4): divisórias entre linhas, entre medidas e sob as abas.
- **Trilho** (#D9D9D9 texto, #8F8F8F rótulos de seção, #262626 hover, #2E2E2E fio do rodapé): a escala de cinzas que só existe dentro do trilho preto.

### Tertiary (status)
- **Vermelho de Falha** (#C8102E): status "falhou", bloco de falha tracejado, botão de perigo, aviso de erro, medidor acima de 80% do limite. Fundo de hover do perigo em #FBE9EC.
- **Âmbar Parcial** (#9A6200): status "parcial", avisos da prévia de rota, etiqueta de alerta.
- **Verde Entregue** (#1D6B3A): status "entregue" e etiqueta ok.

### Named Rules
**The Red Means Stop Rule.** O vermelho aparece só em falha ou limite estourado; o âmbar, só em parcial; o verde, só em entregue. Nenhuma das três cores serve de acento, decoração ou destaque de marca.

**The One Band Rule.** A faixa de compasso #E6E6E6 é o único realce do sistema: hover, seleção, "agora" e etapa em curso usam a mesma faixa. Não se cria um segundo cinza de realce nem um realce colorido.

**The Ink Rail Rule.** O trilho de navegação é a única superfície escura. O item ativo inverte para papel com texto em tinta, como uma página recortada no trilho.

## Typography

**Display Font:** Saira Extra Condensed (auto-hospedada, pesos 300/500/700, latin e latin-ext; fallback Arial Narrow)
**Body Font:** Segoe UI Variable Text (fallback Segoe UI, system-ui)
**Label/Mono Font:** Saira Extra Condensed para rótulos; Cascadia Mono (fallback Consolas) para relatórios e código

**Character:** A condensada dá a voz de partitura e de placar: títulos em caixa alta, números grandes e rótulos espaçados que ocupam pouca largura. A Segoe é a voz nativa do Windows para tudo que se lê, preenche ou compara em tabela.

### Hierarchy
- **Display** (700, 34px, 1, caixa alta, 0,01em): o título da tela ("Entregas", nome do projeto).
- **Numeral** (500, 30px, 1,05; complemento em 300, 18px, Tinta Três): os números da linha de medidas. No trilho, o gasto do mês usa 500/22px e o gasto por projeto 500/15px.
- **Headline** (700, 19px, caixa alta, 0,06em): seções dentro de uma tela.
- **Title** (700, 17px, caixa alta, 0,04em): cabeçalho de painel, de diálogo e do estado vazio. As abas usam 700/16px, 0,1em.
- **Body** (400, 13,5px, 1,45): texto corrido, formulários e células da tabela; parágrafos limitados a 72ch. Body-small (12,5px) para subtítulos, legenda, rotas e detalhes.
- **Label** (500, 13px, caixa alta, 0,12–0,14em, Tinta Três): rótulos de medida, cabeçalhos de tabela, rótulos de campo. Seções do trilho usam 12,5px e 0,16em.
- **Mono** (12,5px, 1,55): relatório da entrega e resposta do agente.

### Named Rules
**The Two Voices Rule.** Saira Extra Condensed só para títulos, números de destaque e rótulos em caixa alta espaçados; Segoe UI Variable para qualquer texto lido como frase, campo de formulário ou célula comum. A condensada nunca vai para parágrafo.

**The Tabular Rule.** Todo o corpo usa algarismos tabulares (`font-variant-numeric: tabular-nums`) para que custos, tokens e durações se alinhem em coluna.

## Layout

Grade de duas colunas fixas: trilho de 248px à esquerda e área de trabalho fluida com padding de 28px no topo, 36px nas laterais e 48px embaixo. A área de trabalho segue uma ordem constante: cabeçalho (título e ações à direita, fechado por um fio de tinta), linha de medidas (números separados por fios verticais), legenda da pauta e a tabela de entregas com cabeçalho fixo.

O ritmo de espaçamento é de 4 em 4: 4, 8, 12, 16, 24 e 32px, com 20px como padding horizontal interno do trilho e dos painéis de detalhe. Formulários limitam-se a 760px; a tela de nova tarefa usa duas colunas (formulário fluido + painel de rota e custo de 360px, separados por 32px).

Responsivo: abaixo de 1600px a coluna Projeto da tabela some e o nome do projeto desce para dentro da célula de entrega; abaixo de 1100px o trilho estreita para 208px, as colunas de tokens, arquivos e duração somem e as telas de duas colunas empilham. Ações por linha aparecem no hover/foco e ficam sempre visíveis em telas sem hover.

## Elevation & Depth

O sistema é plano. A profundidade vem de fios de 1 px, da inversão tinta/papel e das duas camadas neutras (papel e papel dois); nenhuma superfície da página tem sombra. Sombra existe apenas no que flutua sobre a página.

### Shadow Vocabulary
- **Diálogo** (`box-shadow: 0 24px 60px rgba(0, 0, 0, 0.22)`, fundo atrás em `rgba(17, 17, 17, 0.45)`): o editor de agente.
- **Aviso** (`box-shadow: 0 10px 30px rgba(0, 0, 0, 0.25)`): o toast no canto inferior direito.

### Named Rules
**The Flat Paper Rule.** Superfícies dentro da página nunca recebem sombra nem fundo flutuante; separação é feita com fio. Sombra só em diálogo e aviso, que de fato estão acima da página.

## Shapes

Cantos retos em tudo (raio 0): botões, campos, abas, painéis, diálogo, etiquetas, blocos da pauta e até o marcador de status, que é um quadrado de 7px. Os fios são de 1 px: tinta para estrutura (cabeçalho, `th`, borda de painel e diálogo, barras de dia), fio cinza para divisões repetidas (linhas da tabela, medidas, abas). O medidor de limite é uma régua: fio horizontal entre dois batentes verticais, com a barra preenchida por cima. O sinal de abrir/fechar em `details` é uma cruz/um traço desenhado com fios, não um glifo.

### Named Rules
**The Square Corner Rule.** Nenhum elemento tem `border-radius` acima de 0.

## Components

### Buttons
Peças de tinta, firmes e retangulares.
- **Shape:** reto (0), altura 36px, padding 0 16px, Segoe 600/13px.
- **Primary:** fundo tinta, texto papel, borda tinta; hover em Tinta Pressionada. Uma ação primária por cabeçalho ("Nova tarefa", "Executar tarefa").
- **Secondary:** papel com borda e texto em tinta; hover na faixa de compasso.
- **Danger:** papel com borda e texto vermelhos; hover em #FBE9EC. Só para ações destrutivas ("Remover da lista").
- **Mini:** 28px de altura, padding 0 10px, 12,5px; ações dentro de linhas.
- **Disabled:** faixa de compasso, texto Tinta Três, borda fio. **Ocupado:** o rótulo some e o texto de `data-ocupado` aparece centralizado em Tinta Dois.
- **Focus:** contorno de 2px em tinta com 2px de afastamento (contorno em papel dentro do trilho). Transições de 160ms em `cubic-bezier(0.16, 1, 0.3, 1)`.

### Inputs / Fields
- **Style:** borda 1px #8A8A8A, fundo papel, raio 0, padding 8px 10px, 36px de altura; textarea com mínimo de 120px e redimensionamento vertical.
- **Hover:** borda vira tinta. **Focus:** borda tinta + `inset 0 0 0 1px` tinta (borda dupla interna), sem contorno externo.
- **Rótulo:** Saira 500/13px em caixa alta espaçada (0,12em), Tinta Três, acima do campo. Checkbox de 16px com `accent-color` tinta, rótulo em Segoe.

### Navigation
- **Trilho:** fundo tinta, marca (logotipo de pauta em SVG + "AGENTES HUB" em Saira 700/21px, 0,08em) no topo; seções "Projetos" e "Configuração" com rótulo Saira 12,5px, 0,16em, #8F8F8F.
- **Itens:** Segoe 13,5px, padding 8px 20px; nome à esquerda com reticências, gasto do mês à direita em Saira 500/15px. Hover #262626 com texto papel; ativo invertido para papel/tinta.
- **Rodapé:** gasto do mês em Saira 500/22px e régua de limite (barra papel; acima de 80% muda de cor).
- **Abas:** Saira 700/16px, 0,1em, caixa alta, sem fundo; ativa em tinta com traço inferior de 3px, inativa em Tinta Três. Separadas por 28px sobre um fio cinza.

### Tables
- **Cabeçalho:** fixo no topo, fundo papel, rótulo Saira em Tinta Três, fio de tinta embaixo.
- **Linhas:** padding 9px 12px, fio cinza embaixo; números (hora) em Saira 500/16px; valores à direita. Linha clicável ganha a faixa de compasso no hover e quando aberta.
- **Detalhe expandido:** fundo papel dois, relatório em mono à esquerda e lista de definição (arquivos, tokens, custo) numa coluna de 280px à direita, fechado por fio de tinta.

### Status e etiquetas
- **Status:** texto 600/12,5px na cor semântica, precedido de um quadrado de 7px: cheio (entregue), vazado (parcial), tracejado (falhou).
- **Etiqueta:** 22px de altura, borda fio, texto Tinta Dois; variantes ok/alerta/erro trocam borda e texto pela cor semântica.

### A Pauta (signature)
A primeira coluna da tabela de entregas (92px) é a pauta. Cada linha traz uma linha central dupla em tinta (fios em 50px e 54px), o número da entrega à esquerda em Saira e um bloco de 14px de largura.
- **Altura = duração:** a altura do bloco é proporcional à maior duração da lista (até 36px, mínimo 3px) dentro de uma célula de 44px.
- **Preenchimento = nível:** econômico pontilhado (pontos de tinta em grade de 4px), padrão hachurado (diagonal de 1px a cada 4px), premium sólido. Falha: bloco vazio com borda vermelha tracejada.
- **Lado = quem paga:** à esquerda da linha central, conta ou local (grátis); à direita, API (pago).
- **Barras de dia:** a troca de dia é uma linha de 26px com fio de tinta em cima e o nome do dia em Saira caixa alta (0,14em); a barra de hoje carrega a faixa de compasso como marca de "agora".
- **Legenda:** sempre acima da tabela, com chips de 10×16px nos três preenchimentos e as frases "altura do bloco = tempo de execução" e "à esquerda da pauta: conta ou local (grátis) · à direita: API (pago)".
- O mesmo vocabulário aparece no estado vazio (uma pauta de 120px com dois blocos de exemplo), no chip de nível da lista de agentes e no progresso ao vivo, em que a etapa atual recebe a faixa de compasso e seu marcador pulsa ao longo de um fio vertical.

### Named Rules
**The Length Is Time Rule.** Na pauta, só a altura do bloco codifica duração; ela nunca é usada para custo ou tokens.

**The Fill Is Tier Rule.** O nível do modelo é dito pela textura (pontilhado, hachurado, sólido), nunca por cor.

**The Left Is Free Rule.** Esquerda da linha central = grátis (conta/local); direita = pago (API). O lado não muda entre telas.

## Do's and Don'ts

### Do:
- **Do** manter papel #FFFFFF e tinta #111111 como base de toda superfície nova, com fios de 1 px e raio 0.
- **Do** usar a faixa de compasso #E6E6E6 para todo hover, seleção, linha aberta e "agora".
- **Do** mostrar custo junto de cada entrega, projeto e medida; números em Saira com algarismos tabulares.
- **Do** escrever títulos, números de destaque e rótulos em Saira Extra Condensed caixa alta espaçada, e todo o resto em Segoe UI Variable.
- **Do** reutilizar o vocabulário da pauta (altura = tempo, textura = nível, lado = grátis/pago) sempre que uma tela mostrar entregas ou modelos.
- **Do** respeitar `prefers-reduced-motion`: todas as animações e transições são desligadas.

### Don't:
- **Don't** usar vermelho #C8102E, âmbar #9A6200 ou verde #1D6B3A fora de falha/limite, parcial e entregue.
- **Don't** construir o dashboard escuro de cartões de métricas com acento roxo; medidas são números separados por fios, não cartões.
- **Don't** pôr sombra em superfícies dentro da página; sombra é só de diálogo e aviso.
- **Don't** codificar nível de modelo por cor; use o preenchimento.
- **Don't** arredondar cantos.

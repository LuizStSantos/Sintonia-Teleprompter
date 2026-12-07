# Changelog

Formato baseado em [Keep a Changelog](https://keepachangelog.com/pt-BR/); versões
seguem o [Versionamento Semântico](https://semver.org/lang/pt-BR/).

## 0.7.1 — 2026-12-07
- **Abrir sempre ao iniciar**: cada monitor do menu Apresentador tem uma
  caixinha (o que ela faz aparece ao passar o mouse). Marcada, a tela do
  apresentador abre sozinha, em tela cheia, no monitor escolhido, toda vez que o programa abre —
  sem precisar escolher o monitor de novo. O monitor é guardado pelo nome, então
  continua certo se a ordem dos monitores mudar. Não abre se o monitor estiver
  desligado ou for o mesmo da janela do operador (avisa na tela).
- Menu Apresentador mais enxuto: "Inverter vertical" e "Prévia espelhada também"
  saíram dele (continuam no painel Formatação), assim como "Em janela (para
  testar)" — com um monitor só, "Abrir tela do apresentador" já abre em janela.
  O botão de espelhar diz só **Espelhar** (vermelho quando ligado).
- Prints do menu Apresentador e da entrada atualizados.

## 0.7.0 — 2026-12-07
- **Endereço do servidor travado** na tela de entrada: abre sempre travado (só
  leitura, com cadeado), para ninguém apagar sem querer. O cadeado destrava e já
  põe o cursor no endereço; clicar de novo ou Enter trava.
- **Intervalo comercial** com faixa: no lugar de "——— INTERVALO — volta no bloco
  2 (2:00) ———" (que quebrava em duas linhas), uma faixa de ponta a ponta na cor
  dos títulos, com INTERVALO, o tempo e "VOLTA NO BLOCO 2". Funciona espelhada;
  a seta de leitura continua visível sobre a faixa.
- Todos os prints refeitos (novo print do intervalo).
- CI: ações do GitHub atualizadas (checkout 7, upload-artifact 7,
  download-artifact 8, action-gh-release 3), que agora rodam no Node 24.

## 0.6.4 — 2026-12-07
- **Cor da sigla igual à do Sintonia**: o selo do programa (lista de espelhos,
  filtros, barra de cima e painel do roteiro) usa a cor escolhida na aba
  Programas do Sintonia 1.47+ (campo `programaCor` de `GET /api/espelho`), com a
  mesma conta do `.badge-cor` do site. Servidor antigo ou cor "Automática":
  continua a cor calculada pela sigla.

## 0.6.3 — 2026-12-02
- Botão da tela de entrada agora diz só **"Sem login"**.

## 0.6.2 — 2026-12-02
- Tela de entrada mais simples: só o **login do Sintonia** ou o **modo manual**
  ("Sem login (modo manual, só TXT)"). O botão "Só o cronômetro" saiu; a tela só
  cronômetro continua na barra de baixo (ou F7), com ou sem login.
- Print da tela de entrada atualizado.

## 0.6.1 — 2026-11-30
- **Cor de cada programa** igual à do Sintonia: a sigla aparece num selo
  colorido (ex.: SCNEWS amarelo, SUCA azul, JC verde) nos filtros e nos cartões
  do **Abrir espelho**, no alto do painel **Espelho** e na barra de cima. A cor
  sai da mesma conta que o site usa, então é sempre a mesma nos dois.
- Prints atualizados.

## 0.6.0 — 2026-11-30
- Painel da esquerda se chama **Espelho**; em cima aparece só o **nome do
  programa** e a data (sem "ESPELHO DO PROGRAMA:"), também no seletor e no
  título da janela.
- **Título do cronômetro** editável: o "TEMPO DE ENTREVISTA" pode virar outro
  texto (ou nenhum). Um botão com lápis na barra de baixo abre uma janela com
  campo grande, atalhos (nome do entrevistado do bloco atual, INTERVALO, AO VIVO,
  Sem título) e os títulos usados por último. Fica salvo para a próxima vez.
- Tela só cronômetro mostra o título em cima e, no modo Com tempo, "FALTAM · DE
  mm:ss" embaixo.
- Botões de cima da prévia removidos: **Abrir/Fechar tela do apresentador**,
  **Espelhar**, inverter vertical e prévia espelhada ficam no menu
  **Apresentador**, junto com a escolha do monitor.
- Documentação e todos os prints refeitos (novo print da janela de título).

## 0.5.7 — 2026-11-30
- Quadro do relógio na barra de baixo do tamanho do conteúdo (antes se esticava
  até a borda direita).
- README reorganizado e todos os prints refeitos com a versão atual.

## 0.5.6 — 2026-11-30
- Velocidade com **um medidor só**: uma barra que se enche, com o valor dentro
  (antes eram uma barra com bolinha e uma caixa com o número, que pareciam dois
  medidores). Clicar ou arrastar na barra muda a velocidade.

## 0.5.5 — 2026-11-30
- Teclado igual ao mouse: **↑** começa a rolar subindo e **↓** descendo, na
  velocidade escolhida, e continuam rolando; **← / →** mudam a velocidade;
  **Espaço** para (com o texto parado, volta a rolar). Shift + ↑ / ↓ seguradas
  passam rápido (↑ para a frente, ↓ para trás).

## 0.5.4 — 2026-11-30
- Mouse igual ao Apotec: segurar o botão esquerdo e levar o mouse levemente para
  cima faz o texto rolar subindo, na velocidade escolhida (para baixo, rola
  descendo, de volta); ao soltar, continua rolando. Um clique só **para** a
  rolagem (antes alternava rolar/parar). Voltando, para sozinho no começo.

## 0.5.3 — 2026-11-30
- Login: ao digitar o usuário, o cursor não pula mais para a senha (o foco
  automático agora é decidido uma vez só, ao abrir a tela).
- A janela do operador abre centralizada no monitor; em telas pequenas
  (ex.: 1366 × 768) abre maximizada, respeitando a barra de tarefas.

## 0.5.2 — 2026-11-27
- Corrige letras embaçadas nos menus e botões (desde a 0.5.0): a interface volta
  a ficar alinhada ao pixel; só o texto que rola no teleprompter anda em frações
  de pixel, para continuar liso.
- Release automática no GitHub: a cada versão nova no `main`, o CI cria a tag e
  publica os pacotes de Windows, macOS e Linux, o código-fonte e as notas.

## 0.5.1 — 2026-11-27
- A prévia usa o tamanho e a orientação (inclusive retrato) do monitor escolhido
  para o apresentador, antes mesmo de abrir; a janela já abre nesse tamanho.
- Espelhamento à vista: botão "Espelhar" em cima da prévia e no menu Apresentador;
  opção "ver espelhado" para a prévia mostrar o que vai para o vidro.
- Prints do README atualizados (galeria com todas as telas).

## 0.5.0 — 2026-11-27
### Telas
- Ícones desenhados (play, pausa, voltar, avançar, zerar, cronômetro…) no lugar
  dos símbolos do sistema; etiquetas MAT/ENT/INT/MAN/TXT na lista de blocos.
- Setinhas para recolher a barra de baixo e o painel do roteiro.
- Barra de baixo mais enxuta sozinha em telas baixas (1366 × 768).
- F11 deixa a janela do operador em tela cheia.
- Tela do apresentador: escolha o monitor pelo nome/resolução e ela já abre em
  tela cheia nele; botão "Abrir apresentador" acima da prévia.
- Títulos longos na lista cortados com "…".
### Desempenho
- Renderizador OpenGL por padrão (mais leve); opção "Moderno" em Formatação.
- Rolagem pelo relógio real e em frações de pixel (sem "degraus").
- Texto espelhado reaproveitado entre quadros, em vez de recalculado.
### Executável
- Ícone do Sintonia e dados do programa embutidos no .exe; .icns em alta resolução.
- Assinatura digital automática no CI quando os certificados estiverem nos
  Secrets (ver docs/ASSINATURA.md). Corrige o arquivo do CI (YAML inválido).

## 0.4.0 — 2026-11-27
### Entrada (login)
- Novo visual no padrão do Sintonia, com campos maiores e faixa vermelha no cartão.
- Situação do servidor enquanto o endereço é digitado ("Conectado" / "Sem conexão").
- Mostrar/ocultar a senha; foco já no campo da senha.
- Tentativas restantes antes do bloqueio e contagem regressiva do bloqueio de 15 min.
- "Entrar automaticamente ao abrir" (com a senha lembrada no cofre do sistema).
- Renovação automática da sessão do Sintonia (12 h) no meio do uso, repetindo a
  última operação.
### Projeto
- Workspace com três crates: `sintonia-roteiro` (lógica), `sintonia-api` (cliente
  do Sintonia) e `sintonia-teleprompter` (aplicativo); telas divididas em arquivos.
- CI com formatação, lint (`-D warnings`) e testes antes dos builds; dependabot;
  modelos de issue e pull request.
- `CONTRIBUTING.md`, `SECURITY.md`, `rustfmt.toml`, `.editorconfig` e scripts
  (`verificar.sh`, `build-windows.sh`, `sintonia-local.sh`).

## 0.3.0 — 2026-11-27
- Cronômetro com tempo: quando estoura, a tela pisca em vermelho e mostra o tempo a mais (+00:15).
- Velocidade: rodinha e setas mudam 5 % (Shift: 1 %), botões Lenta/Normal/Rápida/Máx.
  e curva com controle fino nas velocidades de leitura.
- "Passar rápido": segurar ⏩/⏪, o botão direito do mouse ou Shift + ↓/↑.
- Barra de baixo reorganizada em blocos (Rolagem, Velocidade, Programa, Entrevista,
  Agora) e barra de progresso clicável com a marca de cada bloco.
- Novo seletor de espelho: dia com ◀ ▶, Hoje/Amanhã, filtro por programa, itens
  do espelho antes de abrir e atalho para os dias que têm espelho.

## 0.2.0 — 2026-11-27
- Painel de Formatação escondido; abre pelo botão "Formatação" no menu.
- Predefinições com nome (fonte, tamanho, cores, monitor, tela cheia...).
- Cronômetro do apresentador desligado por padrão ("Mostrar ao apresentador").
- Tela só cronômetro para entrevistas (F7), com cronômetro próprio (F6).
- Mouse: arrastar rola o texto na hora; um clique roda/para.
- Lembrar usuário e senha (senha no cofre do sistema).
- Cronômetro da entrevista "Só rodando" (conta para cima) ou "Com tempo" (regressivo).
- "Usar só o cronômetro" direto da tela de entrada.
- Velocidade de 0 a 100 %, com máximo cerca de 4 vezes mais rápido que antes.

## 0.1.0 — 2026-11-27
Primeira versão.
- Login com usuário e senha do Sintonia; abre o Espelho do dia.
- Tela do operador (roteiro, edição, formatação, prévia) e tela do apresentador
  (tela cheia, escolha de monitor, espelhamento horizontal/vertical).
- Gravar no Espelho os textos corrigidos no teleprompter.
- TXT: `#` títulos, `//` laudas e `<<` `>>` destaque (compatível com o Apotec).
- Formatação: fonte (Sintonia ou do sistema), negrito, tamanho, entrelinha,
  margem, alinhamento, CAIXA ALTA, cores, seta de leitura.
- Cronômetro automático, tempo do programa, estimativa de leitura, relógio.
- Identidade visual do Sintonia, temas escuro e claro.
- Builds para Windows, macOS (universal) e Linux no GitHub Actions.

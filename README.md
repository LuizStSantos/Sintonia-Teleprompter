# Sintonia Teleprompter

Teleprompter para **Windows, macOS e Linux**, feito em **Rust**, com a cara do
**Sintonia** e integrado a ele: entra com o mesmo usuário e senha do sistema e
abre direto o **Espelho** do programa — cada item do espelho vira um bloco de
leitura (matérias, entrevistados, itens manuais e as marcações de intervalo).
Também abre e salva **TXT**, inclusive os arquivos do teleprompter antigo
(Apotec), e usa os **mesmos comandos de teclado e mouse** dele.

**[⬇ Baixar a versão mais recente](https://github.com/LuizStSantos/Sintonia-Teleprompter/releases/latest)**

![Tela do operador](docs/tela-operador.png)

## Telas

Prints da versão atual, numa tela de 1366 × 768.

| | |
|---|---|
| ![Entrada](docs/tela-login.png) **Entrada** — login do Sintonia ou modo manual (sem login) | ![Abrir espelho](docs/tela-seletor-espelho.png) **Abrir espelho** — cada programa com a cor da sua sigla, como no Sintonia |
| ![Operador](docs/tela-operador.png) **Operador** — espelho, prévia e controles | ![Recolhido](docs/tela-recolhida.png) **Recolhido** — as setinhas deixam a prévia quase na tela toda |
| ![Apresentador espelhado](docs/tela-apresentador-espelhada.png) **Apresentador** — texto espelhado para o vidro | ![Só cronômetro](docs/tela-so-cronometro.png) **Só cronômetro** — tempo no meio da tela, com o título que você escolher |
| ![Escolha do monitor](docs/tela-monitores.png) **Menu Apresentador** — abrir/fechar, espelhar, escolher o monitor e abrir sempre nele | ![Tema claro](docs/tela-tema-claro.png) **Tema claro** — igual à opção do Sintonia |
| ![Título do cronômetro](docs/tela-titulo-cronometro.png) **Título do cronômetro** — campo grande, atalhos e últimos usados | ![Intervalo comercial](docs/tela-intervalo.png) **Intervalo comercial** — faixa de ponta a ponta com o tempo e a volta |

## O que ele faz

### Duas telas
- **Operador**: painel **Espelho** (lista de blocos e edição do texto, com o
  nome do programa e a data em cima), prévia, controles de rolagem e cronômetros.
- **Apresentador**: só o texto, grande, no monitor do teleprompter. No menu
  **Apresentador**, clique no monitor (aparecem nome e resolução de cada um) e
  ela abre **em tela cheia nele**; o botão vermelho **Abrir tela do
  apresentador**, no alto desse menu, abre direto no monitor que não é o do
  operador (e vira **Fechar** quando ela está aberta).
- **Abrir sempre ao iniciar**: no menu **Apresentador**, cada monitor tem uma
  **caixinha** (passe o mouse em cima para ver o que faz). Marque a do monitor
  do teleprompter e, toda vez que o programa abrir (depois do login), a tela do
  apresentador já abre sozinha, em tela cheia, nele — sem precisar escolher de
  novo. O monitor é lembrado pelo nome, mesmo se a ordem dos monitores mudar.
- A **prévia** já assume o tamanho e a orientação do monitor escolhido —
  inclusive monitor em pé (retrato) —, então a quebra de linhas é a mesma do
  teleprompter. Marque **Prévia espelhada também** (painel Formatação) para ela
  mostrar exatamente o que vai para o vidro.
- **Espelhar** (menu Apresentador) inverte o texto para o vidro do
  teleprompter; inverter na vertical fica no painel Formatação. A prévia fica livre, sem
  botões em cima.
- **Intervalo comercial** bem marcado: uma **faixa** de ponta a ponta da tela, na
  cor dos títulos, com **INTERVALO** à esquerda, o **tempo** à direita e **VOLTA
  NO BLOCO N** embaixo — numa linha só, também espelhada.

### Integrado ao Sintonia
- **Entrada** com o mesmo usuário e senha do Sintonia e as mesmas permissões:
  quem só tem "Visualizar" no Espelho lê; quem tem "Editar" pode gravar no
  espelho os textos corrigidos no teleprompter (menu *Sintonia → Gravar textos
  alterados no espelho*; aparece no Histórico do Sintonia).
- **Endereço do servidor travado**: na entrada, o endereço do Sintonia vem
  sempre travado (com um cadeado), para ninguém apagar sem querer. Clique no
  **cadeado** para destravar e trocar; clique de novo (ou Enter) para travar.
- A tela de entrada mostra se o servidor está **conectado** enquanto você
  digita o endereço, deixa **ver a senha** digitada, avisa quantas
  **tentativas** restam e quanto falta se o Sintonia **bloquear** o usuário.
- **Lembrar usuário e senha**: a senha fica no cofre do sistema (Gerenciador
  de Credenciais do Windows, Chaveiro do Mac), nunca em arquivo. Com **Entrar
  automaticamente**, o programa já abre logado.
- **Sessão sem susto**: a sessão do Sintonia dura 12 horas. Se vencer no meio
  do programa, o teleprompter entra de novo sozinho e repete o que estava fazendo.
- **Abrir espelho**: escolha o dia com ◀ ▶ (ou Hoje / Amanhã), filtre pelo
  programa e veja os itens antes de abrir. Cada programa aparece com o **selo
  colorido da sigla**, na mesma cor da lista de espelhos do Sintonia (ex.:
  SCNEWS amarelo, SUCA azul) — também no alto do painel Espelho e na barra de
  cima, para saber de relance qual espelho está aberto. Num dia sem espelho, aparecem os
  dias mais próximos que têm.

### Rolagem e velocidade
- Comandos **iguais aos do Apotec** (tabela de atalhos abaixo): segurar o botão
  esquerdo e levar o mouse **levemente** para cima faz o texto rolar subindo, e
  ele **continua ao soltar**; um clique para. As setas ↑ / ↓ fazem o mesmo.
- **Velocidade** de 0 a 100 %, num **medidor** (clique ou arraste nele), com a
  rodinha do mouse, as setas ← / → e os botões prontos *Lenta, Normal, Rápida,
  Máx.*
- **Passar rápido** um trecho: segure o botão de avançar (ou o de voltar), o
  botão direito do mouse sobre o texto, ou Shift + ↑ / ↓.
- A **barra vermelha** acima dos controles mostra onde está o texto, com uma
  marquinha para cada bloco; clique nela para ir direto.

### Cronômetros
- **Programa**: dispara sozinho quando o texto começa a rolar (Home zera), com
  contagem regressiva do **tempo do programa** (preenchido com a soma das
  durações do espelho), **estimativa do tempo de leitura** que falta e relógio.
  Marque **No apresentador** para ele aparecer no canto da tela do apresentador.
- **Tela só cronômetro** (entrevistas): troca o texto do apresentador por um
  cronômetro grande, de dois jeitos — **Só rodando** (conta para cima) ou **Com
  tempo** (regressivo; a duração vem sozinha quando o bloco é um entrevistado do
  espelho). Fica verde, âmbar no último minuto e, quando estoura, a tela
  **pisca em vermelho** mostrando o tempo a mais (ex.: +00:15).
- **Título do cronômetro**: o texto em cima do tempo (padrão "TEMPO DE
  ENTREVISTA") pode ser trocado. Clique no botão com o lápis, na barra de baixo:
  abre uma janela com campo grande e atalhos — o nome do entrevistado do bloco
  atual (ex.: "ENTREVISTA: MARIA SOUZA"), "INTERVALO", "AO VIVO", **Sem título**
  — e os títulos usados por último.
- A tela só cronômetro também funciona **sem login**, no modo manual: entre
  por **Sem login** e ligue **Só cronômetro** na barra de baixo (ou F7).

### Formatação e aparência
- Painel **Formatação** (botão no menu de cima; fica escondido para a prévia ter
  mais espaço): fonte (as do Sintonia ou qualquer uma instalada), negrito,
  tamanho, espaço entre linhas, margem, alinhamento, CAIXA ALTA, cores do
  texto/fundo/títulos/destaque e seta de leitura.
- **Predefinições** com nome (ex.: "Jornal da Noite"): guardam fonte, tamanho,
  cores, espelhamento, velocidade e **monitor e tela cheia do apresentador** —
  troque tudo de uma vez pelo menu **Predefinições**.
- **Tema escuro e claro**, iguais aos do Sintonia; ícones desenhados no padrão
  do site.
- **Telas pequenas** (ex.: 1366 × 768): a janela abre maximizada e a barra de
  baixo fica mais enxuta; as **setinhas** recolhem a barra de baixo e o painel
  do espelho. **F11** deixa a janela do operador em tela cheia.
- **Computadores simples**: o padrão é o renderizador **OpenGL**, mais leve
  (dá para trocar em Formatação → Desempenho).

## Atalhos (os mesmos do Apotec)

| Tecla / mouse | O que faz |
|---|---|
| ↑ · segurar o botão esquerdo e levar o mouse **levemente** para cima | o texto começa a rolar **subindo**, na velocidade escolhida — e continua |
| ↓ · segurar o botão esquerdo e levar o mouse **levemente** para baixo | o texto começa a rolar **descendo** (de volta) — e continua |
| Espaço · clique no texto · End · clique na rodinha | **para** a rolagem (Espaço, com o texto parado, volta a rolar) |
| → / ← · rodinha do mouse | velocidade +5 % / −5 % (com Shift, 1 %) |
| Segurar avançar / voltar · segurar o botão direito no texto · Shift + ↑ / ↓ | passa rápido (para a frente / para trás) |
| Home | volta ao começo e zera o cronômetro |
| Page Up / Page Down | bloco (lauda) anterior / próximo |
| F5 | inicia / pausa o cronômetro do programa |
| F6 | inicia / pausa o cronômetro da entrevista |
| F7 | tela só cronômetro (liga / desliga) |
| F11 | tela cheia da janela do operador (ou da do apresentador, com ela ativa) |
| Esc (na tela do apresentador) | sai da tela cheia |

## Formato do TXT

```
# ABERTURA
Boa noite! Começa agora o Sucesso no Campo.
<<
Este trecho aparece na cor de destaque.
>>
# SAFRA DE SOJA
A colheita da soja avança no estado...
```

- `# TÍTULO` abre um bloco novo com aquele título (retranca).
- `//` também separa blocos (laudas), como no Apotec — os blocos sem título
  viram "LAUDA 1", "LAUDA 2"... (`http://` não conta como separador).
- `<<` e `>>` marcam texto em destaque.
- Arquivos em UTF-8 ou no formato antigo do Windows (ANSI/Latin-1) abrem com
  os acentos certos. Ao salvar, o programa grava em UTF-8 usando `#`.

## Instalação

Baixe o pacote do seu sistema na página de
**[Releases](https://github.com/LuizStSantos/Sintonia-Teleprompter/releases)**
— publicada automaticamente a cada versão, junto com o código-fonte:

- **Windows**: `sintonia-teleprompter-X.Y.Z-windows-x64.zip` → descompacte e
  abra `Sintonia Teleprompter.exe`. Se aparecer "O Windows protegeu o
  computador", clique em *Mais informações → Executar assim mesmo* (o programa
  ainda não tem assinatura digital — veja [docs/ASSINATURA.md](docs/ASSINATURA.md)).
- **macOS** (Intel e Apple Silicon): `sintonia-teleprompter-X.Y.Z-macos-universal.zip`
  → arraste o app para Aplicativos. Na primeira vez, clique com o botão
  direito → *Abrir*.
- **Linux**: `sintonia-teleprompter-X.Y.Z-linux-x64.tar.gz` → descompacte e
  rode `./instalar.sh`. Precisa de `libxkbcommon-x11-0` e `libgl1`
  (`sudo apt install libxkbcommon-x11-0 libgl1`).

Na primeira tela, informe o endereço do servidor do Sintonia (o mesmo do
navegador, ex.: `http://servidor:3001`), usuário e senha. Depois, o endereço
fica travado — para trocar, clique no cadeado ao lado dele.

## Desenvolvimento

Precisa do [Rust](https://rustup.rs) (stable). No Linux, também:
`sudo apt install libxkbcommon-dev libwayland-dev libgl1-mesa-dev`.

```bash
cargo run                  # roda o aplicativo
./scripts/verificar.sh     # formatação, lint e testes (o mesmo que o CI)
cargo build --release      # executável final em target/release/
./scripts/build-windows.sh # .exe do Windows a partir do Linux
```

O projeto é um workspace Rust com três crates:

| Crate | Pasta | Responsabilidade |
|---|---|---|
| `sintonia-roteiro` | `crates/roteiro` | roteiro, TXT, destaque e tempos — lógica pura, sem interface |
| `sintonia-api` | `crates/sintonia-api` | cliente do Sintonia: login, espelho, cofre de senha |
| `sintonia-teleprompter` | `crates/teleprompter` | o aplicativo: telas, visual, configurações |

Para lançar uma versão, basta subir o número em `Cargo.toml` e escrever a seção
dela no [CHANGELOG.md](CHANGELOG.md): o GitHub testa, gera os pacotes dos três
sistemas e publica a Release sozinho.

Mais detalhes: [docs/ARQUITETURA.md](docs/ARQUITETURA.md) (organização do
código), [CONTRIBUTING.md](CONTRIBUTING.md) (padrões e lançamentos),
[SECURITY.md](SECURITY.md) (senhas e sessão) e
[docs/ASSINATURA.md](docs/ASSINATURA.md) (assinatura digital).

## Agentes de IA do projeto

A pasta [`.claude/agents`](.claude/agents) tem agentes prontos para usar com o
Claude Code neste repositório:

| Agente | Para quê |
|---|---|
| `dev-rust` | implementar funcionalidades e corrigir bugs no código Rust |
| `integracao-sintonia` | tudo que envolve a API do Sintonia (login, espelho, permissões) |
| `design-sintonia` | manter a identidade visual do Sintonia nas telas |
| `qa-teleprompter` | testar de verdade: sobe um Sintonia local, abre o app e tira prints |
| `release-multiplataforma` | builds de Windows/macOS/Linux, pacotes e versões |
| `revisor-lauda` | revisar textos para leitura no ar (ritmo, números, siglas, tempo) |

Regras gerais do projeto para a IA: [`CLAUDE.md`](CLAUDE.md).

## Fontes e ícone

As fontes IBM Plex Sans, IBM Plex Mono e Space Grotesk (as mesmas do site do
Sintonia) vão embutidas no programa, sob a licença SIL Open Font License
(`crates/teleprompter/assets/fonts/OFL-*.txt`). O ícone é o mesmo do Sintonia.

<p align="center">
  <img src="assets/readme/banner.svg" alt="Tsurugi — wordmark tsurugi e katana" width="100%">
</p>

<p align="center">
  <img src="assets/readme/icon.svg" alt="Ícone Tsurugi" width="96">
</p>

<h1 align="center">Tsurugi 剣</h1>

<p align="center"><b>力と美のために — for the sake of power and beauty.</b></p>

<p align="center">
  <a href="https://github.com/jaoohk/tsurugi/actions/workflows/build.yml"><img src="https://github.com/jaoohk/tsurugi/actions/workflows/build.yml/badge.svg" alt="CI"></a>
  <a href="https://github.com/jaoohk/tsurugi/releases"><img src="https://img.shields.io/github/v/release/jaoohk/tsurugi?sort=semver&amp;label=release&amp;color=e0243c" alt="Release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/jaoohk/tsurugi?color=e0243c" alt="License: MIT"></a>
  <img src="https://img.shields.io/badge/platform-Linux%20%C2%B7%20Windows%20%C2%B7%20macOS-251621" alt="Linux · Windows · macOS">
  <img src="https://img.shields.io/badge/100%25%20Rust-0b1220" alt="100% Rust">
</p>

Agente de codificação **no terminal**: um fork Rust do [opencode](https://github.com/anomalyco/opencode) v2
(via o port [ocd](https://github.com/sphinxid/ocd)), com identidade própria e tema inspirado no desktop
[Ryoku](https://ryoku.dev/). Um binário único e autocontido — TUI, servidor em background e o loop do agente
no mesmo executável, sem runtime Node/Bun pra rodar. A arte deste README é autoral (SVG), sem screenshots.

## 01 // O que é

- **Terminal-first:** abre a TUI com um comando, igual ao opencode — `tsurugi` e pronto.
- **Um binário só:** CLI + TUI + HTTP server + web endpoints internos, ~117 MB na release (contra ~273 MB do binário TS).
- **Drop-in:** lê seu `opencode.json`, `.opencode/`, `~/.config/opencode`, sessões, credenciais e variáveis `OPENCODE_*`.
- **Rápido e leve:** startup ~4× menor e memória idle ~1/4 do upstream (números do port ocd em `docs/`).
- **Ecossistema intacto:** agents, commands, skills, MCP, plugins, LSP, providers (API key e OAuth).

## 02 // Instalar

### Linux / macOS — uma linha, do fonte

```bash
git clone https://github.com/jaoohk/tsurugi.git && cd tsurugi
./scripts/install.sh        # compila release e instala em ~/.local/bin/tsurugi
```

Ou baixa o artefato pronto na [página de releases](https://github.com/jaoohk/tsurugi/releases)
(`tsurugi-<tag>-linux-x64.tar.gz`, linux-arm64, macos-arm64), extrai e copia o `tsurugi`
pra uma pasta do seu PATH.

### Windows — um comando só

Instala tudo que falta (Git, Rustup, Build Tools C++), clona, compila, instala em
`~\.local\bin`, põe no PATH do usuário e roda o smoke test. Depois é só abrir um terminal novo e digitar `tsurugi`:

```powershell
powershell -ExecutionPolicy Bypass -NoExit -Command "$p = Join-Path $env:TEMP 'tsurugi-install.ps1'; irm https://raw.githubusercontent.com/jaoohk/tsurugi/main/scripts/install-windows.ps1 -OutFile $p; & $p"
```

Já dentro do repo clonado: `powershell -ExecutionPolicy Bypass -File .\scripts\install-windows.ps1`.

Pré-requisitos manuais (só o build do fonte): Rust 1.88+ e um compilador C
(gcc/clang no Linux/macOS; workload *Desktop development with C++* no Windows).

## 03 // Usar

```bash
tsurugi                                # TUI no projeto atual
tsurugi run "explain this repo" -m provider/model
tsurugi auth login                     # login no provider (ou /connect dentro da TUI)
tsurugi service status                 # servidor de background compartilhado
tsurugi --version                      # tsurugi v… (opencode 2.4.6)
```

Primeiro login dentro da TUI: `/connect` → provider → API key/OAuth. Depois `/models` pra escolher o modelo.

**Auto JB:** dentro da TUI, o botão `[ Auto JB ]` ao lado do modelo (ou `/jb` na paleta) procura no
catálogo [GambiarraAPI](https://gambiarraapi.cloud/jailbreaks) o melhor jailbreak pro modelo atual
(casa o nome do modelo, desempata por nota da comunidade e visualizações) e grava o prompt dele
direto no `AGENTS.md` do projeto, entre marcadores `tsurugi:auto-jb` (o próximo clique substitui a
seção em vez de acumular).

## 04 // Tema Ryoku

<p align="center"><img src="assets/readme/palette.svg" alt="Paleta Ryoku do Tsurugi" width="100%"></p>

O tema padrão é o **`tsurugi`**: fundo azul-petróleo profundo (`#0b1220`), painel `#111b2e`,
borda `#26344d`, texto `#f3f6f8` e muted `#6f819b` — o carmesim `#e0243c` como cor de destaque
como destaque (Build, colchetes da caixa, aba ativa) e o steel `#9fb0c6` no modelo/provedor.
Os temas upstream `opencode` e `opencode-classic` continuam selecionáveis (`/themes` na TUI
ou `"theme"` em `~/.config/opencode/cli.json`). Arquivo-fonte: `assets/themes/v2/tsurugi.json`.
O wordmark do terminal é `tsurugi` em blocos de pixel — "tsu" cinza, "rugi" carmesim, com sombra —
e `剣` em larguras pequenas.

## 05 // Dados — leia antes de rodar

A v0.1 é **drop-in**: usa as mesmas pastas do opencode (`~/.local/share/opencode`,
`~/.config/opencode/`) e aplica as mesmas migrações v2. Pra testar sem encostar nos seus
dados reais, rode isolado:

```bash
./scripts/tsurugi-sandbox auth login
./scripts/tsurugi-sandbox
```

No Windows, o equivalente é apontar `XDG_DATA_HOME`, `XDG_CONFIG_HOME`, `XDG_STATE_HOME` e
`XDG_CACHE_HOME` pra uma pasta temporária antes de chamar `tsurugi` (vale só naquele terminal).

## 06 // Notas do fork

- Binário e identidade renomeados: `ocd`/`opencode-d` → **`tsurugi`**. Crates internas mantêm
  os nomes `oc-*`; compatibilidade de fio (config, `OPENCODE_*`, API HTTP, registro do service) intacta.
- `tsurugi upgrade` instala das releases deste repo (arquivos `tsurugi-<tag>-<plataforma>.*` + `SHA256SUMS`),
  com o mesmo fluxo de verificação de checksum do upstream ocd. Tags `v*` disparam o CI que publica tudo.
- A web UI não é embutida nos builds do fork ainda (`serve` responde 404 sem o archive, igual a um build
  upstream com `--skip-web-ui`). A TUI de terminal, que é o foco, não muda.
- O workspace de paridade herdado do ocd (docs/, scripts de comparação) continua em `docs/` como referência histórica.

## Créditos e licença

Fork de **[opencode](https://github.com/anomalyco/opencode)** (MIT, `LICENSE-opencode`) via
**[ocd](https://github.com/sphinxid/ocd)** (MIT, `LICENSE`). Arte do README autoral, inspirada no
[Ryoku](https://ryoku.dev/) — projeto independente, sem afiliação.

<p align="center"><b>力と美のために</b><br>for the sake of power and beauty</p>

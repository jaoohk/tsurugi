# Tsurugi 剣

**力と美のために — for the sake of power and beauty.**

Tsurugi is a terminal coding agent: a Rust fork of [opencode](https://github.com/anomalyco/opencode) v2
(via the [ocd](https://github.com/sphinxid/ocd) Rust port), rebranded and re-themed.
One self-contained binary — TUI, background server and agent loop in the same executable,
no Node/Bun runtime needed to run it. Runs on **Linux**, Windows and macOS.

The visual identity is inspired by the [Ryoku](https://ryoku.dev/) desktop: rose-on-marble
dark palette, kanji marks, numbered editorial labels (`01 //`). Tsurugi is an independent
fork and is not affiliated with Ryoku or with the opencode project.

## Build

Requires Rust 1.88+ and a C compiler (gcc/clang on Linux/macOS, MSVC on Windows).

```bash
git clone <this-repo> tsurugi && cd tsurugi
cargo build --release -p tsurugi
./target/release/tsurugi --version   # tsurugi v… (opencode 2.4.6)
```

Linux, one-liner from a checkout (builds from source, installs to `~/.local/bin`):

```bash
./scripts/install.sh
```

### Windows — one command

Installs every prerequisite (Git, Rustup, MSVC C++ build tools), clones or reuses
the repo, builds release, installs `tsurugi.exe` to `~\.local\bin` and adds it to
your user PATH. Afterwards: open a **new** terminal and type `tsurugi`.

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\install-windows.ps1
# bare machine, no clone yet:
powershell -ExecutionPolicy Bypass -Command "irm https://raw.githubusercontent.com/tsurugi-code/tsurugi/main/scripts/install-windows.ps1 | iex"
```

## Use

```bash
tsurugi                                # open the TUI in the current project
tsurugi run "explain this repo" -m provider/model
tsurugi auth login                     # sign in to a provider (or /connect in the TUI)
tsurugi service status                 # shared background server status
tsurugi --help
```

## Theme

The built-in **`tsurugi`** theme is the default: deep plum-marble backgrounds
(`#100610`–`#251621`), rose accent (`#ff6f9f`), peach functions, jade strings,
violet keywords — Ryoku's Pink mood translated to the terminal. It has dark and
light variants. The upstream `opencode` and `opencode-classic` themes are still
selectable (`/themes` in the TUI, or `"theme"` in `~/.config/opencode/cli.json`).

- Dark background base: `#100610` · accent `#ff6f9f` · muted `#bb93a5`
- Light background base: `#ffffff` · ink `#2b1620` · accent `#ec5b8c`

## Data directories — read this

v0.1 is a **drop-in fork**: like `ocd`, Tsurugi reads and writes the same folders as
opencode (`~/.local/share/opencode`, `~/.config/opencode/opencode.json`, `.opencode/`)
and keeps the `OPENCODE_*` environment variables, so your sessions, config and
provider logins carry over. It also applies the same v2 database migrations.

To try Tsurugi without touching your real opencode data, use the sandbox:

```bash
cargo build --release -p tsurugi
./scripts/tsurugi-sandbox                 # isolated data/config/state/cache
./scripts/tsurugi-sandbox auth login
```

Giving Tsurugi its own data directory is planned for a later release.

## Fork notes

- Binary and CLI identity renamed: `ocd`/`opencode-d` → **`tsurugi`** (剣), including
  `--version` output, help texts, shell completions and the TUI wordmark.
  Internal crates keep their `oc-*` names; wire compatibility (config files,
  `OPENCODE_*`, HTTP API, service registration) is intentionally unchanged.
- Self-upgrade is **disabled** in v0.1: there is no published release repository yet,
  so `tsurugi upgrade` and the update notice never phone home. Rebuild from source.
  When the fork is published, point `API`/`RELEASES` in
  `crates/tsurugi/src/release.rs` at the real repository and the updater works again.
- Release workflows from upstream `ocd` were replaced by
  [`.github/workflows/build.yml`](.github/workflows/build.yml)
  (Linux x64/ARM64, Windows x64, macOS ARM64; `--version` smoke test; tag artifacts).
- The web UI archive is not embedded in fork builds yet (`serve` answers 404 without
  one, exactly like an upstream `--skip-web-ui` build). The terminal TUI is unaffected.

## Lineage and licenses

- [opencode](https://github.com/anomalyco/opencode) — MIT (see `LICENSE-opencode`)
- [ocd](https://github.com/sphinxid/ocd) — MIT (see `LICENSE`)

Porting notes, compatibility tables and parity results inherited from `ocd` live in
[`docs/`](docs/). Theme file: [`assets/themes/v2/tsurugi.json`](assets/themes/v2/tsurugi.json).

© Tsurugi contributors. 力と美のために

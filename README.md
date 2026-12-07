# imposter

[![Crates.io](https://img.shields.io/crates/v/imposter.svg)](https://crates.io/crates/imposter)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![GitHub Release](https://img.shields.io/github/v/release/partrita/imposter-cli)](https://github.com/partrita/imposter-cli/releases)

**English** | [한국어](README_ko.md)

> [!NOTE]
> A CLI that looks like you're vibe-coding with a modern AI coding agent while doing absolutely nothing.

![demo](demo.gif)

Renders realistic AI coding agent workflows (Claude Code, OpenAI Codex, OpenCode, Pi, Google Antigravity, and more) in your terminal. Zero files are modified, zero models are called, and zero tokens are spent.

## Quick Start

```bash
# Default run
imposter

# Run for 5 minutes and exit cleanly
imposter --duration 5

# Launch the interactive setup wizard
imposter -i

# Choose a style
imposter --style opencode                     # OpenCode style
imposter --style antigravity                  # Google Antigravity CLI style
imposter --style pi                           # Pi Agent style
imposter --style codex                        # OpenAI Codex style
imposter --classic                            # Legacy system log style

# High-contrast light theme
imposter --style opencode --light

# Enable fake lint/compiler error recovery scenarios
imposter --alerts

# Customize by CS domain (10 domains supported)
imposter --style codex --dev-type data-science
imposter --style claude --dev-type frontend
imposter --style opencode --dev-type machine-learning

# Fine-tune playback speed (0.2–5.0, default 1.0; slow/normal/fast/turbo aliases also supported)
imposter --style codex --speed 0.7
imposter --style claude --speed 1.5

# Zero-delay output (for GIF recording or CI verification)
imposter --fast --seed 42
```

> [!TIP]
> Press <kbd>Ctrl</kbd> + <kbd>C</kbd> at any time to restore the cursor and terminal colors and exit cleanly.

## Features

- **Minimal dependencies**: No `clap`, `serde`, `tokio`, `rand`, or `regex`. Uses a custom parser and lightweight PRNG. TUI is gated behind `features = ["tui"]`.
- **`--no-default-features` support**: Disabling TUI shrinks the binary to ~370 KB with only `ctrlc` as a runtime dependency.
- **Single-threaded, no async runtime**: Runs on a single main thread with precise I/O and sleep timing.
- **Zero-Dependency Erasable Inline Dock**: Keeps native terminal scrollback (no alternate screen) while pinning a bottom input prompt (with fake typing/submission) and live status bar. Falls back to linear streaming in pipes, non-TTY, `--fast`, `NO_COLOR`, or narrow terminals.
- **10-Domain Content Engine**: Separate project names, file trees, composable prompts/thoughts, language-specific diffs, shell commands, and lint alerts for `backend`, `frontend`, `fullstack`, `data-science`, `devops`, `blockchain`, `machine-learning`, `systems`, `game-dev`, and `security`.
- **Auto-detect Local CLI Default Model**: When `--model` is omitted, reads the default model from `~/.codex/config.toml`, `~/.pi/agent/settings.json`, `~/.claude/settings.json`, or `~/.gemini/settings.json`, falling back to `Opus 5.5`, `gpt-6.1-sol`, `claude-sonnet-5-5`, or `Gemini 4 Neon`.

## What's New (v0.2.0)

- Zero-Dependency Erasable Inline Dock and fake prompt typing/submission across all 5 AI CLI styles (`claude`, `codex`, `opencode`, `pi`, `antigravity`).
- Modular 10-domain content packs (`src/content/`) and `Domain` selector in `imposter -i`.
- Numeric speed multiplier (`0.2`–`5.0`, default `1.0`) alongside `slow`/`normal`/`fast`/`turbo` aliases.
- Local CLI config auto-detection for default model names.
- 16-byte `xorshift64*` PRNG + Fisher-Yates shuffled `Deck` system for non-repeating output per cycle.

## Installation

### From crates.io (recommended)

```bash
cargo install imposter
```

### From Git

```bash
cargo install --git https://github.com/partrita/imposter-cli
```

### Docker (scratch image)

```bash
docker build -t imposter .
docker run -t --rm imposter --duration 1
```

### Pre-built Binaries

Download from [GitHub Releases](https://github.com/partrita/imposter-cli/releases):

| OS | Architecture | Archive |
| --- | --- | --- |
| Linux | x86_64 | `imposter-<version>-x86_64-unknown-linux-gnu.tar.gz` |
| Linux | arm64 | `imposter-<version>-aarch64-unknown-linux-gnu.tar.gz` |
| macOS | Apple Silicon | `imposter-<version>-aarch64-apple-darwin.tar.gz` |
| macOS | Intel (x86_64) | `imposter-<version>-x86_64-apple-darwin.tar.gz` |
| Windows | x86_64 | `imposter-<version>-x86_64-pc-windows-msvc.zip` |

All release artifacts include `SHA256SUMS.txt` for verification.

## Local Development

```bash
git clone https://github.com/partrita/imposter-cli.git
cd imposter-cli

cargo run
cargo run -- --fast --duration 1
cargo run -- --style opencode
```

### Quality Checks

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

### Release Build

```bash
cargo build --release
ls -lh target/release/imposter           # ~558 KB (with TUI)
```

## Documentation

- [English Docs](docs/en/index.md)
- [한국어 문서](docs/index.md)

## Credits

Inspired by and built upon [`giacomo-b/rust-stakeholder`](https://github.com/giacomo-b/rust-stakeholder) (MIT License).

## License

MIT License. See [`LICENSE`](LICENSE) for details.

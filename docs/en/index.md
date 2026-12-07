# imposter User Guide (English)

**English** | [한국어](../index.md)

`imposter` is a Rust CLI that simulates realistic AI coding agent workflows in your terminal without modifying any files or calling any models.

> [!WARNING]
> **Satire Notice**
> This project is a humor/satire tool. Do not use it to misrepresent actual work progress.

## Key Features

- **5 AI Coding Agent Styles + Classic**: `claude` (Claude Code), `codex` (OpenAI Codex), `opencode` (OpenCode), `pi` (Pi Agent), `antigravity` (Google Antigravity), plus `classic` (legacy system log).
- **Dark & Light Themes**: High-contrast `--light` and default `--dark` palettes across all styles, toggleable in `imposter -i` with `t`.
- **Zero-Dependency Erasable Inline Dock**: Keeps native terminal scrollback without alternate screen, pinning a bottom input prompt and live status bar.
- **10 CS Domain Content Packs**: `backend`, `frontend`, `fullstack`, `data-science`, `devops`, `blockchain`, `machine-learning`, `systems`, `game-dev`, and `security`.
- **Minimal Dependencies & Tiny Binary**: ~370 KB without TUI (`--no-default-features`), ~558 KB with TUI, ~2 MB RSS.
- **Non-Repeating `Deck` Engine**: 16-byte `xorshift64*` PRNG with Fisher-Yates shuffled decks.

## Quick Reference

- Run with defaults: `imposter`
- Interactive setup wizard: `imposter -i`
- Choose style & domain: `imposter --style codex --dev-type data-science`
- Set speed (`0.2`–`5.0`): `imposter --speed 1.5`
- Auto-stop timer (minutes): `imposter --duration 5`
- Instant output (CI / GIF): `imposter --fast --seed 42`

## Korean Documentation

For detailed per-topic guides (CLI options, TUI wizard, `config.toml`, architecture, and individual style previews), see the Korean documentation:

- [소개 (Korean Index)](../index.md)
- [빠른 시작 (Getting Started)](../getting-started.md)
- [스타일 가이드 (Styles)](../styles.md)
- [CLI 옵션 레퍼런스 (CLI Options)](../cli-options.md)
- [TUI 대화형 마법사 (TUI Wizard)](../tui.md)
- [설정 파일 (config.toml)](../configuration.md)
- [아키텍처 및 원리 (Architecture)](../architecture.md)

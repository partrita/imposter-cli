---
name: imposter-cli
description: Simulate realistic AI coding agent sessions (Claude Code, Codex, OpenCode, Pi, Antigravity, Hollywood, Classic) in the terminal without modifying files or calling any LLM. Use when the user wants to run a fake AI coding session, generate deterministic terminal demos/GIFs, or test terminal UI rendering.
---

# imposter-cli

`imposter` is a lightweight Rust CLI that renders realistic AI coding agent sessions in the terminal. It is purely satirical: it never modifies any files, never makes network or model calls, and consumes zero tokens.

## Prerequisites

Install `imposter` via Cargo (or run from source inside this repository):

```bash
cargo install imposter
# Or from git:
cargo install --git https://github.com/partrita/imposter-cli
# Or run directly from the repo:
cargo run -- [OPTIONS]
```

## Usage

Run `imposter` in a terminal, optionally specifying a style, duration, persona, or deterministic seed:

```bash
# Default (Claude Code style, dark theme, backend persona)
imposter

# Stop automatically after N minutes (max 999)
imposter --duration 5

# Choose an AI CLI style: claude, codex, opencode, pi, antigravity, hollywood, classic
imposter --style opencode
imposter --style codex
imposter --style antigravity
imposter --style pi
imposter --classic

# Light theme for bright terminal backgrounds
imposter --style opencode --light

# Persona & output tuning
imposter --dev-type frontend --jargon high --complexity high --speed fast

# Include simulated lint/compile error recovery scenarios
imposter --alerts

# Deterministic instant output (useful for GIF recording or CI checks)
imposter --fast --seed 42

# Launch the interactive setup wizard (requires default `tui` feature)
imposter -i
```

## Key Options

| Flag | Description |
| --- | --- |
| `-s`, `--style <STYLE>` | Output style: `claude`, `codex`, `opencode`, `pi`, `antigravity`, `hollywood`, `classic` |
| `-t`, `--theme <THEME>` | Color theme: `dark` (default) or `light` (`--dark` / `--light` shortcuts) |
| `-d`, `--dev-type <TYPE>` | Developer persona (e.g., `backend`, `frontend`) |
| `-j`, `--jargon <LEVEL>` | Technical jargon density |
| `--complexity <LEVEL>` | Task complexity level |
| `--speed <SPEED>` | Pacing: `slow`, `normal`, `fast`, `turbo` |
| `-T`, `--duration <MIN>` | Auto-exit after `MIN` minutes (`0` = run until `Ctrl+C`) |
| `-a`, `--alerts` | Enable fake lint/compiler error & recovery events |
| `-m`, `--model <NAME>` | Override displayed model name |
| `--fast` | Disable typing/animation delays |
| `--seed <N>` | Seed the PRNG for reproducible output |
| `-i`, `--interactive` | Open the interactive TUI setup wizard |

## Safety & Behavior

- Read-only / no-op: no workspace files are created, edited, or deleted.
- Zero external calls: no API keys, network access, or LLM calls are used.
- Press `Ctrl+C` at any time to restore cursor/terminal colors and exit cleanly.

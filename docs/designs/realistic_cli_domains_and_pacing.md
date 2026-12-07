# Realistic AI CLI Impersonation, 10-Domain Content Engine, and Numeric Pacing Overhaul

*   **Author:** deepthought
*   **Status:** Proposed
*   **Date:** 2026-12-07

--------------------------------------------------------------------------------

## Overview

`imposter-cli` is a satire Rust CLI that simulates an active AI coding session in a terminal without calling any model, spending tokens, or touching files on disk. This design overhauls three user-facing areas of the simulator:

1.  **Terminal UI Fidelity for 5 AI CLIs**: Redesign the `claude`, `codex`, `opencode`, `pi`, and `antigravity` styles against each tool's documented terminal interface, adding a pinned bottom composer box (with fake prompt typing and submission) and live status bar while keeping native terminal scrollback intact.
2.  **10-Domain Content Engine**: Separate all domain-revealing content (project name, directory roots, file paths, prompts, reasoning thoughts, search queries, task plans, code diffs, shell commands/outputs, and lint alerts) across all 10 `DevelopmentType` categories, and expose domain selection in the interactive TUI setup wizard.
3.  **Numeric Pacing & Correctness**: Replace categorical speed presets (`slow`/`normal`/`fast`/`turbo`) with a numeric playback-speed multiplier (`0.2` to `5.0`, default `1.0` calibrated to 2–3 second thinking spinner intervals), while fixing existing bugs in pause jitter, deadline adherence, macOS terminal mode handling, and accidental exits on arrow keys.

## The Problem

When a user runs `imposter-cli` today—especially with `--style codex` or a non-backend domain such as `--dev-type data-science`—three flaws break the simulation:

1.  **Unconvincing Terminal Layout**: All five AI CLI styles render as plain append-only scrollback text with static turn-end footers. Real AI coding CLIs display a persistent bottom composer input box, live status/context indicators, and distinct tool-call formatting. In addition, `-m/--model` overrides are ignored in headers and footers, and `codex` hardcodes `~/code/distributed-cluster` in its static chrome (`Skin`, the per-style static metadata struct).
2.  **Domain Leakage Across Non-Backend Settings**: Although `DevelopmentType` defines 10 computer science domains, only file paths vary by domain. Selecting `data-science`, `frontend`, `fullstack`, `machine-learning`, `devops`, `blockchain`, `systems`, `game-dev`, or `security` still outputs backend payment-service prompts, Rust `cargo clippy` alerts (when `--alerts`, the optional flag that injects a simulated linter failure and fix cycle, is enabled), `src/` search roots, and `distributed-cluster` project headers. Furthermore, the interactive TUI setup wizard has no control for choosing a domain.
3.  **Unrealistic Output Speed & Coarse Controls**: Even `--speed slow` scrolls faster than an actual AI coding agent. Base delays are short (55–250ms), the thinking spinner is fixed at 1.05s, inline renderer delays ignore `--speed`, and an integer underflow bug in `pacing_pause()` cuts every pause by 60% with zero random jitter. Users also cannot fine-tune speed beyond four fixed labels.

Solving these three gaps makes `imposter-cli` match real AI coding sessions across all 10 supported `DevelopmentType` domains on interactive TTY terminals meeting the minimum dimensions (`>= 40x12`), with linear streaming fallback elsewhere, without violating the project's zero-model, zero-file-write, minimal-dependency principles.

## Goals

*   **Static Layout Fidelity for 5 AI CLIs**: Match the documented terminal layout, glyphs, colors (both dark and light themes), tool blocks, diff format, and status bars of `claude`, `codex`, `opencode`, `pi`, and `antigravity`, anchored to a reference version per tool.
*   **Pinned Bottom Composer & Status Bar**: Display a persistent bottom input box and live status bar during interactive TTY sessions, where each turn's fake prompt types into the composer box and submits into the scrolling transcript above—preserving native terminal scrollback and working identically in `--no-default-features` builds.
*   **Graceful Degradation & Terminal Safety**: Automatically fall back to linear streaming (no cursor-repositioning chrome) when `color` is false (`NO_COLOR` set or stdout is not a TTY), `animate` is false (`!color || --fast`), or the terminal is smaller than `40x12`. Restore cursor visibility, SGR attributes, and cooked terminal mode on `Ctrl-C`, `Esc`, `--duration` expiry, and broken pipe (emitting ANSI escapes only when stdout is a TTY), and ignore multi-byte escape sequences such as arrow keys or terminal focus events.
*   **10-Domain Content with Bounded Variety**: Produce domain-specific output across all 10 `DevelopmentType`s (`backend`, `frontend`, `fullstack`, `data-science`, `devops`, `blockchain`, `machine-learning`, `systems`, `game-dev`, `security`) with zero cross-domain leakage (including alerts, search roots, and project names). Keep shared `INTENTS` (opening assistant acknowledgments) and `VERBS` (spinner status words) domain-neutral. Achieve zero prompt/thought repetition over a 30-minute session (~60–90 turns at `1.0` speed) and non-repeating curated `changes`/`bash_runs` for 12–16 consecutive turns per domain.
*   **Interactive Domain Selection**: Expose `DevelopmentType` selection inside the `ratatui` setup wizard alongside style, model, speed, theme, and duration.
*   **Fine-Grained Numeric Speed Control**: Support a numeric playback-speed multiplier (`0.2` to `5.0`, default `1.0`, `0.1` step in TUI) where `1.0` targets 2–3s thinking spinner intervals (with a 0.8–1.2s Turn 1 warm-up) and higher numbers run proportionally faster. Scale every pause, spinner, typing tick, diff line, and shell output through a single owner, accept legacy string aliases (`slow` = `0.5`, `normal` = `1.0`, `fast` = `2.0`, `turbo` = `4.0`) for backward compatibility, make `--fast`/non-TTY sleeps 0ms, and stop within 80ms of `--duration` expiry.
*   **Codebase Defect Remediation**: Remove the orphaned `src/transcript.rs` duplicate, fix the `pacing_pause()` underflow bug, fix the macOS `Termios` ABI layout mismatch, honor `-m/--model` in all headers/footers/docks, and keep the `--no-default-features` release binary at or below 650 KB.

## Non-Goals

*   **Real AI Execution or File Mutation**: The CLI will never call any network API, spend tokens, run real shell commands, or modify user files.
*   **Interactive Session Input or In-App Scrollback**: Users cannot submit their own prompts, edit text in the fake composer, expand collapsed tool output, or scroll using in-app keybindings; native terminal scrollback remains the scrolling mechanism.
*   **Overhauling Legacy Styles**: `classic` and `hollywood` remain linear streaming styles without pinned bottom docks or visual redesigns.
*   **New Mandatory Dependencies**: Do not add `clap`, `serde`, `rand`, `tokio`, or make `ratatui`/`crossterm` mandatory for the core build.

## Open Questions

None.

## Critical User Journeys (CUJs)

### CUJ 1: Realistic Codex Session in a Specific CS Domain

*   **Given**: A user runs `imposter --style codex --dev-type data-science` in an interactive dark or light terminal (`>= 80x24`) with default speed `1.0`.
*   **When**: The session starts and runs for 30 minutes.
*   **Then**:
    1.  The terminal displays the Codex header box with a data-science project name and the configured model, and pins the Codex composer box and live status bar at the bottom.
    2.  Each turn types a data-science prompt into the pinned bottom composer, submits it into the transcript above, runs a thinking spinner (0.8–1.2s on Turn 1, 2.0–3.2s on subsequent turns) inside the dock working row with live elapsed time and token counts, and streams data-science files, diffs (Python/pandas/SQL), and shell outputs (`pytest`, `dbt run`, pipeline runs) with zero repeated prompts or thoughts across the 30-minute run.
    3.  Native terminal scrollback retains prior turns without ghost dock lines, pressing arrow keys does not exit or corrupt the dock, and pressing `Esc` or `Ctrl-C` exits within 80ms with cursor visible, SGR reset, and cooked mode restored.

### CUJ 2: Fine-Tuning Speed and Domain in the Setup TUI

*   **Given**: A user runs `imposter setup` or `imposter -i` (with the default `tui` feature enabled).
*   **When**: The user navigates the setup wizard, selects `frontend` as the domain, adjusts speed numerically from `1.0` to `0.7` in `0.1` increments, chooses `claude`, and saves the configuration.
*   **Then**:
    1.  The live preview updates immediately to render the `claude` style and `frontend` domain artifacts using the real `Renderer` output.
    2.  `config.toml` persists `dev_type = frontend` and `speed = 0.7`.
    3.  Subsequent `imposter` runs start with `claude` style, frontend content, and `1.0 / 0.7` (~1.43x) slower delays across all phases.

### CUJ 3: Minimal Core Build, Piped Output, and Timed Runs

*   **Given**: `imposter` is built with `--no-default-features`, or invoked with piped stdout (`imposter --style opencode --duration 1 | cat`), or run with `--fast` in CI.
*   **When**: Execution runs to completion or hits `--duration`.
*   **Then**:
    1.  In a TTY under `--no-default-features`, the pinned bottom inline dock works identically to the default build with zero `ratatui` dependency.
    2.  When piped or given `--fast`, the pinned dock is suppressed automatically (linear streaming output, zero cursor-up/erase control artifacts, 0ms sleeps under `--fast`).
    3.  Timed runs (`--duration N`) terminate within 80ms of deadline expiry and leave the terminal cursor visible and SGR attributes reset.

## Technical Plan (Architecture)

The architecture separates three concerns that are currently entangled across `src/ansi.rs`, `src/engine.rs`, `src/style/`, and `src/content.rs`:

1.  **Terminal Viewport & Inline Dock Host (`src/ansi.rs`)**: Owns raw terminal I/O, size detection `(width, height)`, `SIGWINCH` resize tracking, theme color translation, single-owner speed scaling (`delay_factor`) and deadline enforcement, raw-mode input handling, in-memory capture mode (for TUI preview), and the zero-dependency erasable inline dock. Contains zero style-specific palettes or spinner definitions.
2.  **Style Renderers (`src/style/`)**: Pure presentation adapters implementing `Renderer` for the 5 AI CLIs (`claude`, `codex`, `opencode`, `pi`, `antigravity`) plus legacy `classic` and `hollywood`. Each style supplies its own `Skin`, spinner specification, transcript formatting, and pinned bottom dock rows.
3.  **Transcript Engine & 10-Domain Content Packs (`src/engine.rs`, `src/content/`)**: Drives the turn state machine, maintains `SessionState`, draws domain-specific content from `DomainPack`s, and orchestrates composer typing, submission, thinking spinners, tool calls, diffs, and shell runs.

```text
+-------------------------------------------------------------------------+
|                       CLI / Config / Setup TUI                          |
|  src/cli.rs, src/config.rs, src/types.rs (Speed), src/tui.rs            |
+-----------------------------------+-------------------------------------+
                                    | Config (style, dev_type, speed, model, theme)
                                    v
+-------------------------------------------------------------------------+
|                  Transcript Engine (src/engine.rs)                      |
|  - Turn state machine + SessionState (model, project, tokens, phase)    |
|  - Draws from DomainPack (src/content/<domain>.rs) + shared decks       |
|  - Drives composer typing -> submit -> dock spinner -> tools -> summary |
+-----------------+-------------------------------------+-----------------+
                  | semantic events + &SessionState     | Deck draws
                  v                                     v
+-----------------------------------+   +---------------------------------+
|   Style Renderer (src/style/*)    |   |   10-Domain Content Engine      |
|  - boot/welcome/prompt            |   |   src/content/mod.rs            |
|  - intent/summary/read/update     |   |   - shared.rs (INTENTS, VERBS)  |
|  - search/grep/bash/alert         |   |   - 10 x <domain>.rs DomainPack |
|  - render_dock(&Ui, &State, buf)  |   |     (project, search_root,      |
+-----------------+-----------------+   |      files, topics, templates,  |
                  | complete-line rows  |      diffs, bash_runs, alerts)  |
                  v                     +---------------------------------+
+-------------------------------------------------------------------------+
|           Terminal Host & Inline Dock (src/ansi.rs)                     |
|  - Single-owner delay_factor + deadline (<=80ms abort on Esc/Ctrl-C)    |
|  - Erasable Inline Dock: \x1b[?2026h -> erase (N-1)A -> write -> dock   |
|  - Auto-fallback: dock off when !animate || !color || size < 40x12      |
|  - OS-specific Termios (Linux + macOS) & Windows VT + TTY-only cleanup  |
+-------------------------------------------------------------------------+
```

### 1. Zero-Dependency Erasable Inline Dock (`src/ansi.rs`)

To render a pinned bottom composer box and status bar without `ratatui`, without an alternate screen, and without VT100 DECSTBM (Set Top and Bottom Margins) scroll-region hazards:

*   **Mode Flags**: Define `color = NO_COLOR.is_none() && stdout_is_tty()` and `animate = color && !args.fast`. Enable `dock_active` only when `animate && color && width >= 40 && height >= 12 && renderer.supports_dock()` (`false` for `classic` and `hollywood`).
*   **Terminal Size & Resize Tracking**: Detect `(width, height)` on Unix (`ioctl(TIOCGWINSZ)`), Windows (`ConsoleScreenBufferInfo`), and environment fallback (`COLUMNS`/`LINES`, defaulting to `80x24`). On Unix, register a `SIGWINCH` handler setting an `AtomicBool` checked at zero syscall cost on every dock refresh tick. When dimensions change, compute the reflowed physical row count of the previously painted dock lines (`sum(ceil(prev_cols / new_width))`) before erasing, and call `clear_dock()` if the pane shrinks below `40x12`.
*   **Complete-Line Transcript Commits & Exact Cursor Math**:
    *   Because the dock leaves the cursor at the end of its bottom row without a trailing newline, erasing an `N`-row dock moves up `N - 1` rows (`\x1b[{N-1}A\r\x1b[J` when `N > 1`, and `\r\x1b[J` with no `CSI A` when `N == 1`).
    *   Every dock row is clamped to `ui.width.saturating_sub(1)` display columns via an ANSI-aware truncation helper (skipping CSI sequences, appending `\x1b[0m` when truncated, and using verified 1-column glyphs) to avoid VT100 pending-wrap (`xenl`) desynchronization across emulators.
    *   While `dock_active` is true, all transcript output commits complete lines through `Ui`'s dock-aware line path wrapped in Synchronized Output (`\x1b[?2026h`…`\x1b[?2026l`) inside a single `write_all`. Inline `write_raw`/`type_text` streaming is not used on the transcript while the dock is active: `intent`, `thought`, and `summary` commit line-by-line at reading cadence, and the thinking spinner renders inside the dock's working status row (eliminating `\r\x1b[2K` collisions). Char-by-char typing is reserved for `SessionState.composer_text` inside the dock.
    *   Terminals that do not implement Mode 2026 ignore `\x1b[?2026h/l` harmlessly while still benefiting from single-`write_all` batching.
*   **Fake Prompt Typing & Submission Flow**:
    1.  At turn start (when `dock_active`), the engine sets `TurnPhase::Typing` and appends characters of the prompt into `SessionState.composer_text` at prompt-typing cadence, refreshing the dock in place.
    2.  After a 250ms (scaled) pre-submit pause, the engine clears `composer_text`, switches to `TurnPhase::Thinking`, and submits the prompt via `renderer.prompt(ui, &state, prompt)` into native scrollback above while the bottom dock resets to its working state.
    3.  When `!dock_active`, `renderer.prompt` streams directly into stdout.
*   **Teardown**: `RawModeGuard::drop` restores only terminal input mode. A centralized `cleanup_terminal()` function is called on `Ctrl-C`, `Esc`, and normal exit; it emits ANSI reset sequences (`\x1b[?25h\x1b[0m\n`) only when `stdout_is_tty() && color`, preventing escape leakage into piped stdout.

### 2. Reference Visual Anatomy for the 5 AI CLIs (`src/style/`)

Each style renders its documented transcript layout and pinned bottom dock via `Renderer::render_dock(&self, ui: &Ui, state: &SessionState, out: &mut Vec<String>)` (reusing `Ui`'s buffer and dark/light theme resolution without per-tick `Vec` allocations):

| Style | Reference Target | Transcript Anatomy | Pinned Bottom Dock (3–5 rows) |
| :--- | :--- | :--- | :--- |
| **`claude`** | Claude Code v2.1+ | `●` accent assistant bullet; `Read`/`Update`/`Bash`/`Search`/`Grep` headers with `⎿` result trees; warm coral accent (`#d77757` dark / `#b44c2b` light). | Working spinner row (when thinking), top rule (`─`), `❯ <composer_text or placeholder>`, bottom rule (`─`), live status line (`<model> · ~/code/<project> (main) · <ctx>% · >> accept edits on (shift+tab)`). |
| **`codex`** | OpenAI Codex CLI (`codex-rs` v0.114+) | `>_` header box with live `<model>` and `~/code/<project>`; `›` submitted prompt; `• Explored` / `• Edited` / `• Ran` / `• Updated Plan` with `└` results; `─ Worked for Xs ───` divider; blue accent (`#72a1ff` / `#0969da`). | Working spinner row (when thinking), ruled composer frame (`› <composer_text or placeholder>`), live `/statusline` bar (`<model> · ~/code/<project> · <left>% context left · ? for shortcuts`). |
| **`opencode`** | OpenCode TUI (`anomalyco/opencode` v1.2+) | Full-width `backgroundPanel` + `SplitBorder` (`┃`) containers for `Header` (title + tokens/cost), `UserMessage`, and `BlockTool` (`← Edit`, `# Shell`, `# Todo`); muted `┃ Thinking:` reasoning; inline `→ Read` / `✱ Glob` / `✱ Grep`. | Full-width `backgroundPanel` composer (`┃  <composer_text or placeholder>`), keybind/working row (`ctrl+t variants  tab agents  ctrl+p commands`), split footer (`~/code/<project> (main)` left, `• LSP  • MCP  1.2.14` right). |
| **`pi`** | Pi (`pi-coding-agent` v0.67+) | `▀█▀ / █▀█` block logo + hotkey list + `[context] AGENTS.md`; full-width tinted boxes (`userMessageBg`, `toolSuccessBg`, `toolErrorBg`) for `read`, `edit`, `$ <cmd>`, `find`, `grep`; soft teal accent (`#8abeb7` / `#14766e`). | Accent horizontal editor rule, `<composer_text or placeholder>`, 2-line `FooterComponent` (`~/code/<project> (main)` + `↑in ↓out Rcache Wcache $cost ctx% (auto)  (provider) <model>`). |
| **`antigravity`** | Google Antigravity CLI (`agy`, 2026) | Dotted horizon ASCII banner + `"Welcome to the Antigravity CLI."`; `○` tool trajectory lines (`Read`, `Edit`, `Bash`, `Search`, `Grep`) with `⎿` tree output and `(ctrl+o to expand)`; Google blue accent (`#8ab4f8` / `#1a73e8`). | `───`-framed sticky prompt box (`❯ <composer_text or placeholder>`), 2-line `/statusline` HUD (10-block context bar + `<model>` + `~/code/<project>` + `>> accept-edits (shift+tab) · ? for help`). |

**Renderer Trait & Preview Unification**:

*   Pass `&SessionState` (trimmed to `model`, `project`, `tokens`, `context_pct`, `elapsed_secs`, `phase`, `composer_text`, `spinner_line`) into `boot`, `welcome`, `prompt`, `read`, `update`, `edit`, `footer`, and `render_dock`. Suppress post-footer `decks.hints` when `dock_active` is true so shortcut hints are not duplicated.
*   Split `Renderer::assistant` into `intent` and `summary`, eliminating `opencode.rs`'s `is_reasoning_opener` heuristic.
*   Move `Classic::alert` and `Hollywood::alert` to inherent `render_alert` methods so `Renderer::alert(&self, ui, fixture: &AlertFixture)` serves the 5 AI CLI renderers cleanly.
*   Move `PI_*` and `OC_PANEL_*` constants out of `src/ansi.rs` into dark/light `Palette` structs local to `pi.rs` and `opencode.rs`, and move spinner formatting into `SpinnerSpec` on each `Renderer`.
*   Add an in-memory capture mode (`Ui::new_capture`) so `src/tui.rs::draw_preview` invokes the real `Renderer` hooks and translates the captured SGR subset into `ratatui::Text`, eliminating dual maintenance of all 5 CLI layouts.

**Synthetic Telemetry Model**:

*   `tokens` starts at `rng.range(380, 940)` and increments per tool step (`+60..=1400`).
*   `context_pct` is derived as `((tokens / 2000) as u8).min(95)`; when a long session reaches `95%`, the engine simulates context compaction by resetting `tokens` to `rng.range(18000, 32000)` (~9–16% context) at the next turn boundary so 30+ minute runs stay plausible.
*   `$cost`, `Rcache`, and `Wcache` (used by `opencode` and `pi`) are derived deterministically from `tokens`; `provider` comes from `Skin::provider`.

### 3. Modular 10-Domain Content Engine (`src/content/`)

Replace monolithic `src/content.rs` with `src/content/` containing `mod.rs` (`DomainPack`, `TopicSlot`, `AlertFixture`, `domain(DevelopmentType)`), `shared.rs` (domain-neutral `INTENTS` and `VERBS`), and 10 per-domain modules (`backend`, `frontend`, `fullstack`, `data_science`, `devops`, `blockchain`, `machine_learning`, `systems`, `game_dev`, `security`).

Each `DomainPack` supplies:

*   A domain-specific `project` name, `search_root`, and `files` slice.
*   `topics: &'static [TopicSlot]` (subsystems, components, symptoms, metrics) used to seed per-turn coherence. One `TopicSlot` is drawn per turn via `Deck`, expanding `prompt_templates`, `thought_templates`, and `todo_templates` into a reusable scratch `String` buffer (yielding hundreds of unique combinations—exceeding 60–90 turns in 30 minutes with zero prompt/thought repeats).
*   12–16 curated language-idiomatic `changes` (diffs + summaries), 12–16 domain-native `bash_runs`, `searches`, and 2–3 `alerts` (`AlertFixture`s), tagged with topic affinity where applicable so turns stay coherent while keeping the `--no-default-features` release binary at or below 650 KB.

### 4. Numeric Speed Model & Single-Owner Pacing

*   Replace the 4-variant `Speed` enum with a fixed-point tenths type (`Speed` covering `0.2` to `5.0` in exact `0.1` steps, default `1.0`, preserving `Eq` and avoiding floating-point drift).
*   `Speed::parse` accepts finite floats within `0.2..=5.0` (with optional trailing `x`) and rejects out-of-range or non-finite values with `None`; legacy aliases (`slow` = `0.5`, `normal` = `1.0`, `fast` = `2.0`, `turbo` = `4.0`) remain valid for backward compatibility. Clamping applies only to `Speed::step` in the TUI (`±0.1` on Left/Right, `±0.5` on Shift+Left/Right or PageUp/PageDown).
*   Store `delay_factor: f32` (`1.0 / speed`) and `deadline: Option<Instant>` directly on `Ui` as the **single owner** of speed scaling. Remove manual `speed_factor` multiplication from `pacing_pause()`, `classic.rs`, and `hollywood.rs` to eliminate double-scaling.
*   Every `Ui` sleep slices into `<= 80ms` increments checking `check_esc()` and `deadline`, and returns immediately (`0ms`) when `!animate`.
*   Remediate the four active codebase bugs: delete orphaned `src/transcript.rs`, replace `pacing_pause()`'s underflowing negative cast with saturating unsigned arithmetic, split Unix `Termios` FFI by `(target_os, target_arch)` with full 64-bit macOS `speed_t` fields, and restrict `check_esc()` to standalone `0x1b` reads.

## Alternatives Considered

### Alternative A: Full `ratatui` Alternate-Screen Session Renderer

*   **Pros**: Built-in layout engine, widget clipping, resize handling, and mouse/scroll support across Linux, macOS, and Windows via `crossterm`.
*   **Cons**: Requires the `tui` Cargo feature, which breaks parity with `--no-default-features` (or forces maintaining two separate renderers per style). Enters the alternate screen buffer (`\x1b[?1049h`), destroying native terminal scrollback (which real Claude Code and Codex preserve), conflicts with `ansi::RawModeGuard`, and violates `AGENTS.md` ("no alternate screen in normal output mode").
*   **Reason for Rejection**: Breaks `--no-default-features` core parity and destroys native terminal scrollback when an inline erasable dock achieves the same pinned-composer visual fidelity with zero extra dependencies.

### Alternative B: VT100 DECSTBM Scroll Regions (`\x1b[1;Nr`)

*   **Pros**: Zero runtime dependencies; works in `--no-default-features` builds while keeping the bottom rows stationary without redrawing them on every scroll line.
*   **Cons**: Known reflow and scrollback corruption issues on Windows ConPTY, tmux, and Zellij during terminal resize. Because `Cargo.toml` sets `panic = "abort"`, any crash or `SIGKILL` before `\x1b[r` is emitted leaves the user's shell permanently trapped in a truncated scroll region.
*   **Reason for Rejection**: Unrecoverable terminal scroll-margin corruption on abort/`SIGKILL` and cross-terminal resize fragility outweigh the minor byte savings over the erasable inline dock.

### Alternative C: Inline-Only Refinement (No Pinned Bottom Dock)

*   **Pros**: Smallest code change, zero cursor-up/erase logic, no terminal height tracking or width-clamping edge cases.
*   **Cons**: Cannot display a persistent bottom composer box, live status bar, or in-box prompt typing/submission animation, leaving the output visually distinct from real Codex, Claude Code, OpenCode, Pi, and Antigravity CLI sessions.
*   **Reason for Rejection**: Fails the primary requirement to replicate real AI CLI terminal interfaces. Retained only as the automatic degradation fallback for non-TTY, `--fast`, `NO_COLOR`, and small terminals.

### Alternative D: Cluster 10 Domains into 4–5 Shared Content Families

*   **Pros**: Reduces static copy authoring and binary `.rodata` footprint by roughly 50% compared to 10 distinct packs.
*   **Cons**: Causes visible cross-domain leakage when closely related domains share diffs or CLI commands (e.g., `frontend` showing backend API diffs, `game-dev` showing kernel/systems diffs, or `data-science` showing PyTorch CUDA training logs instead of SQL/pandas/dbt).
*   **Reason for Rejection**: All 10 `DevelopmentType` categories must produce domain-specific artifacts; binary size and maintenance cost are instead bounded via modular `DomainPack`s and template composition.

### Alternative E: Brute-Force 10x Monolithic Static Pools in `src/content.rs`

*   **Pros**: Preserves the existing `&'static str` zero-allocation `Deck` draw path with minimal changes to `src/engine.rs`.
*   **Cons**: Expands `src/content.rs` to 5,000–6,000+ lines in a single file, roughly doubles the `--no-default-features` binary size, and amplifies intra-turn incoherence at slower realistic speeds because independent decks mix unrelated prompts, diffs, and shell runs.
*   **Reason for Rejection**: Splitting into `src/content/<domain>.rs` with topic-seeded templates and curated diffs/bash runs achieves 30-minute prompt/thought non-repetition with better turn coherence and a smaller binary footprint.

### Alternative F: Keep Categorical Speed Presets (`slow` / `normal` / `fast` / `turbo`)

*   **Pros**: Zero schema or UI changes to `Speed`, `config.toml`, or `src/tui.rs`.
*   **Cons**: Prevents users from fine-tuning output speed to match their personal terminal reading pace or specific demo/recording timing.
*   **Reason for Rejection**: Numeric playback-speed control (`0.2`–`5.0` in `0.1` increments) gives direct fine-grained control while preserving legacy string aliases for backward compatibility.

## Risks & Mitigations

*   **`unsafe` Unix `Termios` FFI ABI Mismatch**:
    *   *Risk*: Struct layout or flag constant mismatches across OSes or CPU architectures cause stack buffer overflows in `tcgetattr` or broken terminal modes.
    *   *Mitigation*: Gate layouts by `(target_os, target_arch)` matching Linux and macOS `<termios.h>` headers (including 64-bit `c_ispeed`/`c_ospeed` on macOS), enforce compile-time `size_of::<Termios>()` assertions, fall back to a no-op raw-mode guard on unsupported Unix architectures, and verify on Linux/macOS/Windows CI.
*   **Abrupt Termination (`SIGKILL` / `panic = "abort"`)**:
    *   *Risk*: While avoiding alternate screen and DECSTBM ensures abrupt termination never leaves a wedged scroll region or alternate buffer, `RawModeGuard` disables `ICANON`/`ECHO`, so `SIGKILL` can still leave the shell in no-echo mode until `reset` or `stty sane`.
    *   *Mitigation*: Handle `Ctrl-C`, `Esc`, broken pipe, and normal exit through one idempotent `cleanup_terminal()` path; avoid panicking paths in runtime I/O.
*   **Terminal Narrowing Reflow Drift**:
    *   *Risk*: Rapidly narrowing a terminal mid-session causes emulators to reflow previously printed dock lines into more physical rows, which can leave 1–2 orphaned lines in scrollback if an emulator clips instead of reflowing.
    *   *Mitigation*: Track `SIGWINCH` via `AtomicBool` on every tick, estimate reflowed row count from each painted line's column width before erasing, and disable the dock via `clear_dock()` below `40x12`.
*   **ANSI / Unicode Display-Width Drift**:
    *   *Risk*: Truncating mid-escape sequence leaks SGR colors, and ambiguous-width glyphs (such as `⏵`) wrap unexpectedly across terminal emulators.
    *   *Mitigation*: Clamp dock lines to `width.saturating_sub(1)` via an ANSI-aware `truncate_display_width` helper that appends `\x1b[0m` on truncation, restrict dock chrome to verified 1-column glyphs, and unit-test all 5 styles at `width = 40`.
*   **Upstream UI Drift Across 5 Third-Party CLIs**:
    *   *Risk*: Claude Code, Codex, OpenCode, Pi, and Antigravity update their terminal UIs frequently.
    *   *Mitigation*: Isolate each CLI's layout in its own `src/style/<name>.rs` file and drive `src/tui.rs::draw_preview` directly from those renderers via `Ui::new_capture` so each CLI has a single source of truth.
*   **Binary Size Growth Under `--no-default-features`**:
    *   *Risk*: 10 domain packs could inflate `.rodata` past the minimal-core budget.
    *   *Mitigation*: Use template composition for prompts/thoughts/todos, cap curated diffs/bash runs to 12–16 entries per domain, and enforce `<= 650 KB` stripped binary size in the Verification Plan.

## Non-Functional Requirements

*   **Performance & Binary Footprint**:
    *   `cargo build --release --no-default-features` stripped binary size must remain `<= 650 KB`.
    *   Single-threaded execution; reuse `Ui` output buffers and emit one `write_all` per transcript line or dock refresh.
    *   `--fast` and non-TTY piped runs execute with 0ms inter-line sleeps.
    *   `Esc`, `Ctrl-C`, and `--duration` expiry terminate within `<= 80ms`.
*   **Cross-Platform Compatibility**:
    *   Linux, macOS, and Windows (including `cargo clippy --target x86_64-pc-windows-gnu --all-targets -- -D warnings`) must compile with zero warnings.
    *   Unix `raw_input` uses OS-specific `Termios` struct layouts and constants matching Linux and macOS headers, with a safe no-op fallback on other Unix targets.
*   **Backward Compatibility & Rollback**:
    *   Existing `config.toml` files containing `speed = slow | normal | fast | turbo` (quoted or unquoted) continue to parse via numeric aliases (`0.5`, `1.0`, `2.0`, `4.0`).
    *   Existing CLI flags (`--style`, `--dev-type`, `--speed`, `--model`, `--duration`, `--fast`, `--light`, `--seed`, `--alerts`, `-i`/`--interactive`/`setup`) remain backward-compatible.
    *   `--seed` output streams will change relative to prior releases due to expanded domain decks and fixed jitter math; document this in `README.md`.
    *   No user files are ever modified; rollback is a standard binary downgrade.

## Additional Resources

*   [AGENTS.md](../../AGENTS.md) — Project architecture, minimal-dependency rules, and cross-target build/verify commands.
*   [concepts_brief.md](../../concepts_brief.md) — Upstream brainstorm synthesis from 7 Goldfish lenses.

## Future Improvements

*   **Custom User Domain Packs**: Optionally load external TOML/JSON domain packs from `~/.config/imposter/domains/` behind an opt-in flag without adding mandatory runtime dependencies.
*   **Live Speed Hotkeys During Session**: Allow pressing `+`/`-` during a running session to adjust playback speed live without restarting.

--------------------------------------------------------------------------------

## Detailed Implementation Plan

Work is partitioned into 5 incremental phases. Each phase leaves the repository compiling and passing `cargo test` and `cargo clippy`.

### Phase 1: Dead-Code Cleanup, Numeric `Speed(u8)`, and Single-Owner Pacing

#### 1. `src/transcript.rs` (Delete)

*   **Type / Scope**: Dead-code cleanup.
*   **Proposed Changes**: Delete this uncompiled duplicate of `src/engine.rs::transcript`.

#### 2. `src/types.rs` (Modify)

*   **Type / Scope**: Core numeric `Speed` type.
*   **Proposed Changes**:
    *   Replace `enum Speed` with `#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Debug)] pub struct Speed(u8);` representing tenths (`MIN = 2` -> `0.2`, `MAX = 50` -> `5.0`, `DEFAULT = 10` -> `1.0`). Implement `Default` returning `Speed(10)`.
    *   `Speed::parse(input: &str) -> Option<Speed>`: trim whitespace; match lowercase legacy aliases (`"slow"|"s" => Some(Speed(5))`, `"normal"|"norm"|"n" => Some(Speed(10))`, `"fast"|"f" => Some(Speed(20))`, `"turbo"|"t" => Some(Speed(40))`); otherwise strip optional trailing `'x'`/`'X'`, parse finite `f32`, reject values `< 0.2` or `> 5.0` or non-finite with `None`, and round `(v * 10.0).round() as u8`.
    *   Add `Speed::delay_factor(self) -> f32` (`10.0 / self.0 as f32`), `Speed::step(self, delta_tenths: i8) -> Speed` (saturating add clamped to `2..=50`), and `Speed::format(self) -> String` (`format!("{}.{}", self.0 / 10, self.0 % 10)`).
    *   Add unit tests covering float parsing, trailing `x`/`X`, out-of-range rejection (`0.0`, `0.1`, `5.1`, `-1.0`, `NaN`, `inf`), legacy aliases, `step` clamping, `format`, and `delay_factor` monotonicity.

#### 3. `src/cli.rs` (Modify)

*   **Type / Scope**: CLI parsing, help text, and existing speed test.
*   **Proposed Changes**:
    *   Replace `Speed::Normal` in `Args::default()` with `Speed::default()`.
    *   Update `--speed` parse error message and `HELP` text to document numeric `0.2..=5.0` (with legacy aliases `slow`/`normal`/`fast`/`turbo`) and distinguish `--speed <num>` from `--fast` (0ms sleep mode).
    *   Update existing unit test `tests::speed_parses_all_variants` (`src/cli.rs:221-227`) to assert against `Speed::parse("0.5")`, `Speed::parse("1.0")`, `Speed::parse("2.0")`, `Speed::parse("4.0")`, numeric inputs, and out-of-range rejections.

#### 4. `src/config.rs` (Modify)

*   **Type / Scope**: Config persistence.
*   **Proposed Changes**: Replace `Speed::Normal` with `Speed::default()`, serialize unquoted `speed = {}` via `cfg.speed.format()` in `Config::save()` (matching existing unquoted `style`/`dev_type` conventions), and add unit tests for `Config` round-trip with numeric (`1.5`) and legacy (`slow`, `normal`, `fast`, `turbo`) speed values.

#### 5. `src/setup.rs` (Modify)

*   **Type / Scope**: Non-TUI stdin setup questionnaire.
*   **Proposed Changes**: Update the speed prompt to `speed [0.2-5.0, 1.0 = normal] ({})` using `cfg.speed.format()`.

#### 6. `src/engine.rs` (Modify — Phase 1 Pacing Part) & `src/style/classic.rs`, `src/style/hollywood.rs` (Modify — Phase 1 Pacing Part)

*   **Type / Scope**: Single-owner speed scaling and jitter bug fix.
*   **Proposed Changes**:
    *   Extract pure helper `pub(crate) fn jittered_ms(rng: &mut Rng, base_ms: u64, jitter_pct: u8) -> u64`: if `base_ms == 0` return `0`; `let span = (base_ms * jitter_pct as u64 / 100).max(1); base_ms.saturating_sub(span) + rng.range(0, span * 2)`.
    *   Remove manual `speed_factor` multiplication from `pacing_pause()` in `src/engine.rs`, `src/style/classic.rs`, and `src/style/hollywood.rs` so `Ui` is the sole scaling owner.
    *   Define private `1.0x` base timing constants in `src/engine.rs`: `SPINNER_WARMUP_MS = (800, 1200)`, `SPINNER_MS = (2000, 3200)`, `PROMPT_CHAR_MS = 28`, `SUBMIT_PAUSE_MS = 250`, `ASSISTANT_LINE_MS = 140`, `STEP_GAP_MS = (350, 700)`, `DIFF_LINE_MS = 35`, `BASH_LINE_MS = 55`, `TURN_GAP_MS = (1200, 2000)`, `ALERT_PAUSE_MS = 420`, `JITTER_PCT = 30`.
    *   Add unit test verifying `jittered_ms` stays within `[base - span, base + span]` and returns `0` when `base_ms == 0`.

*   **Phase 1 Checkpoint**: `cargo test`, `cargo test --no-default-features`, `cargo clippy --all-targets -- -D warnings`.

---

### Phase 2: `src/ansi.rs` Terminal Host, OS `Termios` ABI, and Erasable Inline Dock

#### 7. `src/ansi.rs` (Modify)

*   **Type / Scope**: Terminal I/O, OS raw-input FFI, `SIGWINCH` resize, unified pacing/deadline, Erasable Inline Dock, and capture mode.
*   **Proposed Changes**:
    *   **OS-specific `Termios` ABI**:
        *   `#[cfg(target_os = "macos")]`: `#[repr(C)] struct Termios { c_iflag: u64, c_oflag: u64, c_cflag: u64, c_lflag: u64, c_cc: [u8; 20], c_ispeed: u64, c_ospeed: u64 }` (`ICANON = 0x100`, `ECHO = 0x8`, `VMIN = 16`, `VTIME = 17`, `TCSANOW = 0`), with `const _: () = assert!(std::mem::size_of::<Termios>() == 72);`.
        *   `#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64", target_arch = "x86", target_arch = "arm")))]`: existing Linux `Termios` (`u32` flags, `c_line: u8`, `c_cc: [u8; 32]`, `c_ispeed: u32`, `c_ospeed: u32`, `ICANON = 0o2`, `ECHO = 0o10`, `VMIN = 6`, `VTIME = 5`), with `const _: () = assert!(std::mem::size_of::<Termios>() == 60);`.
        *   Other Unix targets: safe no-op `RawModeGuard` and `check_esc() -> false`.
    *   **Standalone `Esc` detection**: Update Unix `check_esc()` to read into `[u8; 32]` and trigger exit only when `n == 1 && buf[0] == 0x1b` (discarding CSI/SS3 sequences). On Windows console input, ignore extended-key prefixes (`0x00`/`0xe0`) before checking `0x1b`. Extract pure helper `is_standalone_esc(bytes: &[u8]) -> bool` for unit testing.
    *   **Terminal size & `SIGWINCH`**: Replace `detect_terminal_width()` / `current_terminal_width()` with `detect_terminal_size() -> Option<(usize, usize)>` (Unix `ws_col`/`ws_row`, Windows `ConsoleScreenBufferInfo`, `COLUMNS`/`LINES` env fallback, default `(80, 24)`). Register a Unix `SIGWINCH` handler setting `static RESIZED: AtomicBool`. Expose `pub width: usize`, `pub height: usize`, and `Ui::refresh_size(&mut self)`.
    *   **Single-owner pacing & deadline**: Update `Ui::new(color: bool, animate: bool, theme: Theme, delay_factor: f32, deadline: Option<Instant>) -> Self`. Scale incoming durations by `self.delay_factor` (floor `1ms` when `ms > 0 && animate`, `0ms` when `!animate`) inside `pause`, `type_text`, `type_on_bg_lead`, and `spinner`, sleeping in `<= 80ms` slices checking `check_esc()` and `deadline`.
    *   **Erasable Inline Dock**:
        *   Add `dock_active: bool`, `dock_height: usize`, `dock_col_widths: Vec<usize>`, and `dock_buf: Vec<String>` on `Ui`.
        *   Implement `pub fn truncate_display_width(s: &str, max_cols: usize) -> (String, usize)` (skips CSI sequences, counts visible columns, clamps to `max_cols`, appends `\x1b[0m` if truncated).
        *   Implement `Ui::enable_dock(&mut self, supported: bool)` (enables only when `supported && self.animate && self.color && self.width >= 40 && self.height >= 12`), `Ui::set_dock(&mut self, lines: &[String])` (clamps each line to `self.width.saturating_sub(1)`, erases previous `dock_height` using `\x1b[{h-1}A\r\x1b[J` for `h > 1` or `\r\x1b[J` for `h == 1`, repaints inside `\x1b[?2026h`…`\x1b[?2026l`), and `Ui::clear_dock(&mut self)` (idempotent).
        *   Update `parts_inner`, `nl`, and `blank` to erase-append-repaint atomically when `dock_active` is true.
    *   **Capture mode for TUI preview**: Add `Ui::new_capture(width: usize, theme: Theme) -> Self` (`color = true`, `animate = false`, `dock_active = false`) and `Ui::into_captured_lines(self) -> Vec<String>` so `src/tui.rs` can render previews through real `Renderer` implementations.
    *   **TTY-guarded `cleanup_terminal()`**: Add `pub fn cleanup_terminal(emit_ansi: bool)` (restores raw mode via idempotent `AtomicBool`; emits `\x1b[?25h\x1b[0m\n` only when `emit_ansi && stdout_is_tty()`). `RawModeGuard::drop` calls `cleanup_terminal(false)`; `exit_by_esc()` and `ctrlc` call `cleanup_terminal(true)`.
    *   **Decouple `SpinnerKind` & style palettes**: Remove `PI_*` / `OC_PANEL_*` constants from `src/ansi.rs` (moved to `pi.rs` / `opencode.rs`) and replace `SpinnerKind` enum with `SpinnerSpec` formatting passed from `Renderer`.
    *   Add unit tests for `truncate_display_width`, `is_standalone_esc`, dock cursor-up math (`h = 1`, `h = 4`, transitions `3 -> 4 -> 3`), dock gating (`!animate`, `!color`, `width < 40`, `height < 12`), and `!animate`/expired-deadline `0ms` return.

#### 8. `src/main.rs` (Modify)

*   **Type / Scope**: Entrypoint wiring.
*   **Proposed Changes**: Pass `cfg.speed.delay_factor()` and `deadline` into `Ui::new(...)`, and update the `ctrlc` handler to call `ansi::cleanup_terminal(true)`.

*   **Phase 2 Checkpoint**: `cargo test`, `cargo test --no-default-features`, `cargo clippy --all-targets -- -D warnings`, `cargo clippy --target x86_64-pc-windows-gnu --all-targets -- -D warnings`.

---

### Phase 3: Modular 10-Domain Content Engine (`src/content/`)

#### 9. `src/content.rs` (Delete)

*   **Type / Scope**: Replaced by `src/content/` directory module.

#### 10. `src/content/mod.rs` (Create)

*   **Type / Scope**: Domain content schemas and dispatch.
*   **Proposed Changes**: Define:
    *   `#[derive(Copy, Clone, PartialEq, Eq)] pub struct TopicSlot { pub name: &'static str, pub component: &'static str, pub symptom: &'static str, pub metric: &'static str }`
    *   `#[derive(Copy, Clone, PartialEq, Eq)] pub struct AlertFixture { pub cmd: &'static str, pub error_lines: &'static [&'static str], pub file: &'static str, pub edit_note: &'static str, pub fix_diff: &'static [&'static str], pub fix_line: u64, pub ok_out: &'static str }`
    *   `pub struct DomainPack { pub project: &'static str, pub search_root: &'static str, pub files: &'static [&'static str], pub topics: &'static [TopicSlot], pub prompt_templates: &'static [&'static str], pub thought_templates: &'static [&'static str], pub todo_templates: &'static [&'static [&'static str]], pub searches: &'static [&'static str], pub changes: &'static [(&'static [&'static str], &'static str)], pub bash_runs: &'static [(&'static str, &'static [&'static str])], pub alerts: &'static [AlertFixture] }`
    *   Template placeholder syntax: `{component}`, `{symptom}`, `{metric}`, expanded via `pub fn expand_template(tpl: &str, topic: TopicSlot, buf: &mut String)`.
    *   Exhaustive lookup `pub fn domain(dev: DevelopmentType) -> &'static DomainPack`.
    *   Unit tests verifying all 10 `DevelopmentType`s have non-empty pools (`>= 10` topics, `>= 10` prompt templates, `>= 8` thought templates, `>= 12` changes, `>= 12` bash runs, `>= 2` alerts), clean placeholder expansion (zero remaining `{` or `}`), 90-turn zero-duplicate prompt simulation per domain, and zero forbidden cross-domain sentinels (`distributed-cluster`, `cargo clippy`, `src/api/handlers.rs`, `payment webhook`) in non-Backend domains.

#### 11. `src/content/shared.rs` (Create)

*   **Type / Scope**: Shared domain-neutral pools.
*   **Proposed Changes**: Export audited domain-neutral `INTENTS: &[&str]` and `VERBS: &[&str]`.

#### 12–21. Ten Domain Pack Modules (Create)

Create the following 10 files, each exporting `pub static PACK: DomainPack` with domain-specific `project`, `search_root`, `files`, `topics` (`>= 10`), `prompt_templates` (`>= 10`), `thought_templates` (`>= 8`), `todo_templates` (`>= 8`), `searches` (`>= 12`), `changes` (12–16 language-idiomatic diffs + summaries), `bash_runs` (12–16 domain-native CLI runs), and `alerts` (2–3 `AlertFixture`s):

*   `src/content/backend.rs` (Go/Rust/SQL services, `src`, `cargo test` / `sqlx`)
*   `src/content/frontend.rs` (React/TypeScript/CSS, `src`, `vitest` / `eslint` / `tsc`)
*   `src/content/fullstack.rs` (Next.js/tRPC/Prisma, `apps`, `pnpm test` / `prisma migrate`)
*   `src/content/data_science.rs` (Python/pandas/SQL/dbt, `pipelines`, `pytest` / `dbt run` / `ruff`)
*   `src/content/devops.rs` (Terraform/Helm/Kubernetes, `infra`, `terraform plan` / `helm lint`)
*   `src/content/blockchain.rs` (Solidity/Foundry, `contracts`, `forge test` / `slither`)
*   `src/content/machine_learning.rs` (PyTorch/CUDA/Triton, `train`, `pytest` / `torchrun` / `mypy`)
*   `src/content/systems.rs` (Rust/C/epoll/io_uring, `src`, `cargo miri` / `cargo bench`)
*   `src/content/game_dev.rs` (C++/WGSL/ECS/shaders, `engine`, `ctest` / `naga`)
*   `src/content/security.rs` (OAuth/TLS/SIEM/Semgrep, `src`, `semgrep` / `cargo audit`)

*   **Phase 3 Checkpoint**: `cargo test content::`, `cargo clippy --all-targets -- -D warnings`.

---

### Phase 4: `Renderer` Decoupling, 5 AI CLI Styles, Engine Orchestration, and Setup TUI

#### 22. `src/style/mod.rs` (Modify)

*   **Type / Scope**: `Renderer` trait, `SessionState`, `TurnPhase`, `SpinnerSpec`, and dock helpers.
*   **Proposed Changes**:
    *   Define:
        *   `#[derive(Copy, Clone, PartialEq, Eq, Debug)] pub enum TurnPhase { Idle, Typing, Thinking, Tooling }`
        *   `pub struct SessionState<'a> { pub model: &'a str, pub project: &'a str, pub tokens: u32, pub context_pct: u8, pub elapsed_secs: u64, pub phase: TurnPhase, pub composer_text: &'a str, pub spinner_line: &'a str }`
        *   `pub struct SpinnerSpec { pub frames: &'static [&'static str], pub label_prefix: &'static str }`
    *   Update `Renderer` trait signatures:
        *   `fn supports_dock(&self) -> bool { true }`
        *   `fn spinner_spec(&self) -> SpinnerSpec`
        *   `fn boot(&self, ui: &mut Ui, state: &SessionState, cfg: &Config, rng: &mut Rng)` (default calls `self.welcome(ui, state)`)
        *   `fn welcome(&self, ui: &mut Ui, state: &SessionState)`
        *   `fn prompt(&self, ui: &mut Ui, state: &SessionState, text: &str)`
        *   `fn intent(&self, ui: &mut Ui, text: &str)` and `fn summary(&self, ui: &mut Ui, text: &str)` (replacing `assistant`)
        *   `fn search(&self, ui: &mut Ui, root: &str, query: &str, found: &str)` and `fn grep(&self, ui: &mut Ui, root: &str, query: &str, found: &str)`
        *   `fn read(&self, ui: &mut Ui, state: &SessionState, file: &str, start: u64, len: u64)`
        *   `fn update(&self, ui: &mut Ui, state: &SessionState, file: &str, adds: usize, rems: usize)`
        *   `fn edit(&self, ui: &mut Ui, state: &SessionState, file: &str, note: &str)`
        *   `fn alert(&self, ui: &mut Ui, fixture: &AlertFixture)`
        *   `fn footer(&self, ui: &mut Ui, state: &SessionState)`
        *   `fn render_dock(&self, ui: &Ui, state: &SessionState, out: &mut Vec<String>)`
    *   Add reusable dock formatting helpers (`ruled_composer`, `split_status_bar`) that format through `Ui`'s theme mapping and clamp to `ui.width.saturating_sub(1)`.

#### 23. `src/style/claude.rs` (Modify)

*   **Type / Scope**: Claude Code style and pinned dock.
*   **Proposed Changes**: Implement `spinner_spec()` and `render_dock()` rendering optional `spinner_line`, top `─` rule, `❯ <composer_text or placeholder>`, bottom `─` rule, and `<model> · ~/code/<project> (main) · <ctx>% · >> accept edits on (shift+tab)` in dark and light themes; render `state.model` and `state.project` in `welcome`.

#### 24. `src/style/codex.rs` (Modify)

*   **Type / Scope**: OpenAI Codex CLI style and pinned dock.
*   **Proposed Changes**: Remove hardcoded `~/code/distributed-cluster` from `SKIN.footer`/`SKIN.hints`; render `state.model` and `~/code/{state.project}` in `welcome` and `footer`; update `search`/`grep` to use `root`; implement `render_dock()` with optional `spinner_line`, ruled `› <composer_text or placeholder>` frame, and `<model> · ~/code/<project> · <left>% context left · ? for shortcuts`.

#### 25. `src/style/opencode.rs` (Modify)

*   **Type / Scope**: OpenCode TUI style and pinned dock.
*   **Proposed Changes**: Move `OC_PANEL_*` dark/light SGR constants into a local `Palette` struct selected via `ui.theme`; remove `is_reasoning_opener` in favor of `intent`/`summary`; update `welcome`/`footer`/`search`/`grep`/`alert` to use `state.model`, `state.project`, `root`, and `fixture`; implement `render_dock()` with full-width `backgroundPanel` composer (`┃  <composer_text or placeholder>`), keybind/working row, and split `~/code/<project> (main)` / `• LSP  • MCP  1.2.14` footer.

#### 26. `src/style/pi.rs` (Modify)

*   **Type / Scope**: Pi coding agent style and pinned dock.
*   **Proposed Changes**: Move `PI_*` dark/light SGR constants into a local `Palette` struct selected via `ui.theme`; replace all `content::PROJECT` uses in `welcome`, `read`, `update`, `edit`, and `footer` with `state.project` and use `state.model`; update `alert` to use `fixture`; implement `render_dock()` with accent editor rule, `<composer_text or placeholder>`, and 2-line `FooterComponent` (`~/code/<project> (main)` + telemetry + `(provider) <model>`).

#### 27. `src/style/antigravity.rs` (Modify)

*   **Type / Scope**: Google Antigravity CLI (`agy`) style and pinned dock.
*   **Proposed Changes**: Use `state.model` and `state.project` in `welcome`/`footer`; update `search`/`grep`/`alert` to use `root` and `fixture`; implement `render_dock()` with `───`-framed `❯ <composer_text or placeholder>` box and 2-line `/statusline` HUD (10-block context bar, model, `~/code/<project>`, `>> accept-edits (shift+tab)`).

#### 28. `src/style/classic.rs` and `src/style/hollywood.rs` (Modify)

*   **Type / Scope**: Legacy streaming styles compatibility.
*   **Proposed Changes**: Override `supports_dock(&self) -> bool { false }`, adapt `boot`/`welcome`/`footer` to `&SessionState`, move `Classic::alert` and `Hollywood::alert` to inherent `render_alert(&self, ui: &mut Ui, rng: &mut Rng)` methods, and source project names from `content::domain(cfg.dev_type).project`.

#### 29. `src/engine.rs` (Modify)

*   **Type / Scope**: Canonical transcript engine, dock orchestration, and telemetry.
*   **Proposed Changes**:
    *   Update `ClassicSession` and `HollywoodSession` to call `render_alert` and pass `&SessionState` to `boot`.
    *   Replace `ui.refresh_width()` (`src/engine.rs:103`) with `ui.refresh_size()`.
    *   Wire `DomainPack` decks (`topics`, `prompt_templates`, `thought_templates`, `todo_templates`, `files`, `searches`, `changes`, `bash_runs`, `alerts`) and reusable scratch `String` buffer.
    *   Track `SessionState` with deterministic synthetic telemetry (`tokens` starting `380..=940`, `context_pct = ((tokens / 2000) as u8).min(95)`, simulated compaction reset when hitting `95%`).
    *   Orchestrate each turn:
        1.  Enable dock via `ui.enable_dock(renderer.supports_dock())` and paint initial dock after `boot`.
        2.  When `dock_active`: set `TurnPhase::Typing`, type prompt chars into `composer_text` (right-scrolling tail if wider than composer) at `PROMPT_CHAR_MS`, pause `SUBMIT_PAUSE_MS` (250ms), clear `composer_text`, switch to `TurnPhase::Thinking`, submit via `renderer.prompt`. When `!dock_active`: call `renderer.prompt` directly.
        3.  Emit `renderer.intent`, run thinking spinner (Turn 1: `800..=1200ms`, subsequent: `2000..=3200ms`) updating `state.spinner_line` in the dock every 80ms when `dock_active` (or inline spinner when `!dock_active`).
        4.  Execute tool steps (`TurnPhase::Tooling`), passing `domain.search_root`, `&state`, and `domain.alerts` (`--alerts`), refreshing dock telemetry after each step.
        5.  Emit `renderer.summary`, `renderer.footer` (suppressing `decks.hints` when `dock_active`), set `TurnPhase::Idle`, refresh dock, and pause `TURN_GAP_MS`.

#### 30. `src/tui.rs` (Modify)

*   **Type / Scope**: Interactive `ratatui` setup wizard (`#[cfg(feature = "tui")]`).
*   **Proposed Changes**:
    *   Expand `SETTINGS_FIELDS` from 6 to 7 in order: `Style`, `Domain`, `Model`, `Speed`, `Theme`, `Duration`, `Save`.
    *   Update mouse hitboxes (`src/tui.rs:291-315`) and form height constraints (`src/tui.rs:672, 686`) to accommodate the 7th field without clipping descriptions or misaligning the Save button.
    *   Replace `Speed::ALL` / `Speed::as_str()` (`src/tui.rs:330, 845-854`) with numeric stepping (`Left`/`Right`: `±1` tenth = `±0.1x`; `Shift+Left`/`Shift+Right` and `PageUp`/`PageDown`: `±5` tenths = `±0.5x`, clamped to `0.2..=5.0`, displayed as `"{}x"`). Add `Domain` cycling over `DevelopmentType::ALL` and update `field_description()`.
    *   Replace hardcoded `draw_preview` (`src/tui.rs:945-1393`) with a deterministic preview runner using `Ui::new_capture(preview_width, cfg.theme)`, `content::domain(cfg.dev_type)` index `0` fixtures, and a small (~50 LOC) SGR-to-`ratatui::Text` converter so the preview renders all 5 styles and their pinned bottom docks directly from `src/style/*.rs`.

*   **Phase 4 Checkpoint**: `cargo test`, `cargo test --no-default-features`, `cargo clippy --all-targets -- -D warnings`, `cargo clippy --all-targets --no-default-features -- -D warnings`, `cargo clippy --target x86_64-pc-windows-gnu --all-targets -- -D warnings`.

---

### Phase 5: Documentation & Final Verification

#### 31. `AGENTS.md` and `README.md` (Modify)

*   **Type / Scope**: Developer and user documentation.
*   **Proposed Changes**:
    *   `AGENTS.md`: Update Architecture section (`src/engine.rs`, `src/content/`, `src/style/classic.rs`, zero-dependency inline dock note).
    *   `README.md`: Document numeric `--speed` (`0.2`–`5.0` + legacy aliases), 10-domain content engine, TUI domain/speed controls, pinned bottom composer dock, and `--seed` stream changes. Retain original credit to `giacomo-b/rust-stakeholder`.

### Verification Plan

*   **Formatting & Static Analysis**:
    *   `cargo fmt --check`
    *   `cargo clippy --all-targets -- -D warnings`
    *   `cargo clippy --all-targets --no-default-features -- -D warnings`
    *   `cargo clippy --target x86_64-pc-windows-gnu --all-targets -- -D warnings`
*   **Automated Unit Tests (`cargo test` and `cargo test --no-default-features`)**:
    *   `Speed::parse` (floats, trailing `x`/`X`, out-of-range/NaN/negative rejection, legacy aliases), `Speed::step` clamping, `Speed::format`, and `delay_factor`.
    *   `Config::load` / `Config::save` round-trip with numeric (`1.5`) and legacy (`slow`, `normal`, `fast`, `turbo`) speeds.
    *   `jittered_ms` stays within `[base - span, base + span]` and returns `0` when `base_ms == 0`.
    *   All 10 `DomainPack`s: pool minimums, placeholder expansion without remaining `{`/`}`, 90-turn zero-duplicate prompt simulation, and zero forbidden cross-domain sentinels (`distributed-cluster`, `cargo clippy`, `src/api/handlers.rs`, `payment webhook`) in non-Backend domains.
    *   `truncate_display_width` preserves ANSI resets and never exceeds `max_cols`; all 5 styles' `render_dock` outputs have display width `<= 39` at `width = 40`.
    *   Dock gating (`!animate`, `!color`, `width < 40`, `height < 12`, `supports_dock() == false`) emits zero `\x1b[...A`, `\x1b[J`, or `\x1b[?2026h` sequences; `set_dock` height transitions (`3 -> 4 -> 3`) erase using previous `dock_height - 1`; `clear_dock` is idempotent.
    *   `is_standalone_esc` ignores CSI sequences (`\x1b[A`) and triggers only on `[0x1b]`.
    *   `!animate` (`--fast`) and already-expired `deadline` return in 0ms.
*   **Build & Binary Size Budget**:
    *   `cargo build --release`
    *   `cargo build --release --no-default-features` — verify stripped binary size is `<= 650 KB`.
*   **End-to-End / Manual Terminal Verification**:
    *   Run all 5 AI CLI styles (`claude`, `codex`, `opencode`, `pi`, `antigravity`) in dark and `--light` themes at speed `1.0` across `data-science`, `frontend`, `devops`, `blockchain`, and `game-dev`: verify composer typing/submission, 0.8–1.2s Turn 1 / 2.0–3.2s subsequent thinking spinners, native scrollback without ghost dock rows, arrow keys neither exiting nor corrupting the dock, resizing redrawing within the new width, and `Esc`/`Ctrl-C` exiting within 80ms with cursor visible, SGR reset, and cooked mode restored.
    *   Verify piped (`imposter --style codex --dev-type data-science --fast --duration 1 | head -n 40`) runs emit zero cursor-up/erase escapes and execute with 0ms inter-line sleeps.
    *   Run `imposter setup` (or `imposter -i`) to verify `Domain` selection, numeric `0.1`-step speed tuning (`±0.5` with Shift/PageUp/PageDown), live preview accuracy, and `config.toml` round-trip persistence.

--------------------------------------------------------------------------------

*Drafted with EGM*

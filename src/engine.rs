//! Unified session engine — shared pacing, deadline, RNG loop for all styles.
//!
//! Each style provides a `Session` implementation defining its phase sequence.
//! The engine handles timing, deadline checking, and UI flushing.

use crate::ansi::Ui;
use crate::cli::Args;
use crate::config::Config;
use crate::rng::Rng;
use crate::style::Renderer;
use std::time::Instant;

/// A session phase: a unit of work that renders something and returns whether to continue.
pub trait Phase {
    fn render(
        &mut self,
        ui: &mut Ui,
        cfg: &Config,
        args: &Args,
        rng: &mut Rng,
        deadline: Option<Instant>,
    ) -> bool;
}

/// Session definition: a sequence of phases that repeat until deadline.
pub trait Session {
    /// Returns the next phase to execute, or None to restart the cycle.
    fn next_phase(&mut self) -> Option<&mut dyn Phase>;
    fn setup(&mut self, ui: &mut Ui, cfg: &Config, rng: &mut Rng);
    fn teardown(&mut self, ui: &mut Ui);
}

/// Run a session with the given style's renderer.
pub fn run_session<S: Session>(
    ui: &mut Ui,
    cfg: &Config,
    args: &Args,
    rng: &mut Rng,
    deadline: Option<Instant>,
    mut session: S,
) {
    session.setup(ui, cfg, rng);

    'session: loop {
        if crate::expired(deadline) {
            break;
        }

        // Run phases in a cycle
        loop {
            if crate::expired(deadline) {
                break 'session;
            }
            let Some(phase) = session.next_phase() else {
                // Cycle complete, restart
                break;
            };
            if !phase.render(ui, cfg, args, rng, deadline) {
                break 'session;
            }
            ui.flush();
            pacing_pause(ui, 900, rng);
        }
    }

    session.teardown(ui);
}

pub(crate) fn jittered_ms(rng: &mut Rng, base_ms: u64, jitter_pct: u8) -> u64 {
    if base_ms == 0 {
        return 0;
    }
    let span = (base_ms * jitter_pct as u64 / 100).max(1);
    base_ms.saturating_sub(span) + rng.range(0, span * 2)
}

fn pacing_pause(ui: &mut Ui, base_ms: u64, rng: &mut Rng) {
    let final_ms = jittered_ms(rng, base_ms, 30).max(if base_ms == 0 { 0 } else { 15 });
    ui.pause(final_ms);
}

#[cfg(test)]
mod pacing_tests {
    use super::*;

    #[test]
    fn jittered_ms_stays_within_bounds_and_handles_zero() {
        let mut rng = Rng::new(Some(42));
        assert_eq!(jittered_ms(&mut rng, 0, 30), 0);
        for _ in 0..200 {
            let v = jittered_ms(&mut rng, 1000, 30);
            assert!((700..=1300).contains(&v), "out of bounds: {v}");
        }
        // Small base_ms does not underflow
        for _ in 0..50 {
            let v = jittered_ms(&mut rng, 1, 30);
            assert!(v <= 2);
        }
    }
}

// Re-export transcript engine for AI styles
pub mod transcript {
    use super::*;
    use crate::content::{self, AlertFixture, DomainPack};
    use crate::jargon;
    use crate::rng::Deck;
    use crate::style::{SessionState, TurnPhase};

    const PROMPT_CHAR_MS: u64 = 28;
    const SUBMIT_PAUSE_MS: u64 = 250;
    const STEP_GAP_MS: u64 = 480;
    const TURN_GAP_MS: u64 = 1500;

    fn context_pct(tokens: u32) -> u8 {
        ((tokens / 2000) as u8).clamp(4, 95)
    }

    fn refresh_dock(
        ui: &mut Ui,
        renderer: &dyn Renderer,
        state: &SessionState,
        dock_buf: &mut Vec<String>,
    ) {
        if ui.dock_active() {
            renderer.render_dock(ui, state, dock_buf);
            ui.set_dock(dock_buf);
        }
    }

    pub fn run(ui: &mut Ui, cfg: &Config, args: &Args, rng: &mut Rng, deadline: Option<Instant>) {
        let renderer = cfg.style.renderer();
        let skin = renderer.skin();
        let pack = content::domain(cfg.dev_type);
        let mut decks = Decks::new(pack, cfg, rng);

        let detected_model = if cfg.model.is_none() {
            Config::detect_default_model(cfg.style)
        } else {
            None
        };
        let effective_model = cfg
            .model
            .as_deref()
            .or(detected_model.as_deref())
            .unwrap_or(skin.model);
        let mut tokens: u32 = rng.range(380, 940) as u32;
        let mut turns: u32 = 0;
        let mut dock_buf: Vec<String> = Vec::with_capacity(6);
        let mut prompt_buf = String::with_capacity(128);
        let mut thought_buf = String::with_capacity(256);
        let mut composer_buf = String::with_capacity(128);
        let mut spinner_buf = String::with_capacity(128);

        let init_state = SessionState {
            model: effective_model,
            project: pack.project,
            tokens,
            context_pct: context_pct(tokens),
            elapsed_secs: 0,
            phase: TurnPhase::Idle,
            composer_text: "",
            spinner_line: "",
        };
        renderer.boot(ui, &init_state, cfg, rng);
        ui.enable_dock(renderer.supports_dock());
        refresh_dock(ui, renderer, &init_state, &mut dock_buf);

        'session: while !crate::expired(deadline) {
            ui.refresh_size();
            turns += 1;

            // Simulate context compaction on long sessions once context reaches 95%.
            if context_pct(tokens) >= 95 {
                tokens = rng.range(18_000, 32_000) as u32;
            }

            let (topic, prompt_tpl) = content::prompt_pair(pack, decks.prompt_pairs.next(rng));
            content::expand_template(prompt_tpl, topic, &mut prompt_buf);

            // Fake prompt typing inside pinned bottom composer box, then submit.
            if ui.dock_active() {
                composer_buf.clear();
                for ch in prompt_buf.chars() {
                    if crate::expired(deadline) {
                        break 'session;
                    }
                    composer_buf.push(ch);
                    let state = SessionState {
                        model: effective_model,
                        project: pack.project,
                        tokens,
                        context_pct: context_pct(tokens),
                        elapsed_secs: 0,
                        phase: TurnPhase::Typing,
                        composer_text: &composer_buf,
                        spinner_line: "",
                    };
                    refresh_dock(ui, renderer, &state, &mut dock_buf);
                    ui.pause(PROMPT_CHAR_MS);
                }
                ui.pause(SUBMIT_PAUSE_MS);
                composer_buf.clear();
            }

            let turn_start_state = SessionState {
                model: effective_model,
                project: pack.project,
                tokens,
                context_pct: context_pct(tokens),
                elapsed_secs: 0,
                phase: TurnPhase::Thinking,
                composer_text: "",
                spinner_line: "",
            };
            refresh_dock(ui, renderer, &turn_start_state, &mut dock_buf);
            renderer.prompt(ui, &turn_start_state, &prompt_buf);
            pacing_pause(ui, 220, rng);

            renderer.intent(ui, decks.intents.next(rng));
            pacing_pause(ui, 180, rng);

            let verb = if rng.chance(1, 3) {
                skin.thinking
            } else {
                decks.verbs.next(rng)
            };
            let spin_ms = if turns == 1 {
                rng.range(800, 1200)
            } else {
                rng.range(2000, 3200)
            };

            if ui.dock_active() {
                let spec = renderer.spinner_spec();
                let ticks = (spin_ms / 80).max(4);
                for tick in 0..ticks {
                    if crate::expired(deadline) {
                        break 'session;
                    }
                    let frame = spec.frames[(tick as usize) % spec.frames.len()];
                    let secs = (tick * 80) / 1000;
                    spinner_buf.clear();
                    spinner_buf.push_str(spec.lead);
                    spinner_buf.push_str(frame);
                    spinner_buf.push(' ');
                    spinner_buf.push_str(verb);
                    spinner_buf.push_str(&format!(
                        "\u{2026} ({secs}s \u{00b7} {} tokens \u{00b7} esc to interrupt)",
                        crate::ansi::tokens_label(tokens)
                    ));
                    let state = SessionState {
                        model: effective_model,
                        project: pack.project,
                        tokens,
                        context_pct: context_pct(tokens),
                        elapsed_secs: secs,
                        phase: TurnPhase::Thinking,
                        composer_text: "",
                        spinner_line: &spinner_buf,
                    };
                    refresh_dock(ui, renderer, &state, &mut dock_buf);
                    ui.pause(80);
                }
                spinner_buf.clear();
            } else {
                ui.blank();
                ui.spinner(
                    skin.accent,
                    verb,
                    spin_ms as f32 / 1000.0,
                    tokens,
                    renderer.spinner_kind(),
                    effective_model,
                );
                ui.flush();
            }

            if crate::expired(deadline) {
                break;
            }

            let thought_tpl = decks.thoughts.next(rng);
            content::expand_template(thought_tpl, topic, &mut thought_buf);
            renderer.thought(ui, &thought_buf);
            pacing_pause(ui, 260, rng);

            let plan = decks.plans.next(rng);
            let mut file = decks.files.next(rng);
            let mut summary = "";

            for step in plan {
                if crate::expired(deadline) {
                    break 'session;
                }
                let step_state = SessionState {
                    model: effective_model,
                    project: pack.project,
                    tokens,
                    context_pct: context_pct(tokens),
                    elapsed_secs: 0,
                    phase: TurnPhase::Tooling,
                    composer_text: "",
                    spinner_line: "",
                };
                match *step {
                    Step::Search => {
                        let query = decks.searches.next(rng);
                        let found = format!("Found {} files", rng.range(4, 41));
                        renderer.search(ui, pack.search_root, query, &found);
                        tokens += rng.range(80, 260) as u32;
                    }
                    Step::Grep => {
                        let query = decks.searches.next(rng);
                        let found =
                            format!("{} matches in {} files", rng.range(3, 40), rng.range(1, 9));
                        renderer.grep(ui, pack.search_root, query, &found);
                        tokens += rng.range(60, 200) as u32;
                    }
                    Step::Read => {
                        let start = rng.range(1, 380);
                        let len = rng.range(40, 220);
                        renderer.read(ui, &step_state, file, start, len);
                        tokens += rng.range(300, 1400) as u32;
                        file = decks.files.next(rng);
                    }
                    Step::Update => {
                        let (diff, text) = decks.changes.next(rng);
                        let adds = diff.iter().filter(|l| l.starts_with('+')).count();
                        let rems = diff.iter().filter(|l| l.starts_with('-')).count();
                        renderer.update(ui, &step_state, file, adds, rems);
                        renderer.patch(ui, diff, rng.range(18, 140));
                        summary = text;
                        tokens += rng.range(250, 800) as u32;
                        pacing_pause(ui, 280, rng);
                    }
                    Step::Test => {
                        let (cmd, out) = decks.bash.next(rng);
                        renderer.bash(ui, cmd, out);
                        tokens += rng.range(120, 420) as u32;
                    }
                    Step::Commit => {
                        let message = decks.insights.next(rng);
                        let cmd = format!("git commit -am \"{message}\"");
                        let out = format!("[main {:07x}] {message}", rng.next_u64() & 0xfff_ffff);
                        renderer.tool(ui, "Bash", &cmd, &out);
                        pacing_pause(ui, 350, rng);
                    }
                }
                let updated_state = SessionState {
                    model: effective_model,
                    project: pack.project,
                    tokens,
                    context_pct: context_pct(tokens),
                    elapsed_secs: 0,
                    phase: TurnPhase::Tooling,
                    composer_text: "",
                    spinner_line: "",
                };
                refresh_dock(ui, renderer, &updated_state, &mut dock_buf);
                pacing_pause(ui, STEP_GAP_MS, rng);
            }

            if cfg.complexity != crate::types::Complexity::Low && turns % 2 == 1 {
                let items = decks.todos.next(rng);
                renderer.todo(ui, items);
                pacing_pause(ui, 280, rng);
            }

            if args.alerts && rng.chance(1, 2) {
                ui.blank();
                let fixture = decks.alerts.next(rng);
                let alert_state = SessionState {
                    model: effective_model,
                    project: pack.project,
                    tokens,
                    context_pct: context_pct(tokens),
                    elapsed_secs: 0,
                    phase: TurnPhase::Tooling,
                    composer_text: "",
                    spinner_line: "",
                };
                renderer.alert(ui, &alert_state, &fixture);
            }

            if !summary.is_empty() {
                ui.blank();
                renderer.summary(ui, summary);
            }
            tokens += rng.range(300, 1100) as u32;
            let done_state = SessionState {
                model: effective_model,
                project: pack.project,
                tokens,
                context_pct: context_pct(tokens),
                elapsed_secs: rng.range(18, 95),
                phase: TurnPhase::Idle,
                composer_text: "",
                spinner_line: "",
            };
            renderer.footer(ui, &done_state);
            if !ui.dock_active() && renderer.hints() {
                ui.blank();
                ui.parts(&[
                    (crate::ansi::DIM, "  "),
                    (crate::ansi::DIM, decks.hints.next(rng)),
                ]);
            }
            ui.blank();
            refresh_dock(ui, renderer, &done_state, &mut dock_buf);
            ui.flush();
            pacing_pause(ui, TURN_GAP_MS, rng);
        }

        ui.clear_dock();
        ui.blank();
        renderer.ended(ui);
    }

    #[derive(Copy, Clone, PartialEq)]
    enum Step {
        Search,
        Grep,
        Read,
        Update,
        Test,
        Commit,
    }

    const PLANS: &[&[Step]] = &[
        &[Step::Search, Step::Read, Step::Update, Step::Test],
        &[Step::Read, Step::Update, Step::Test],
        &[
            Step::Grep,
            Step::Read,
            Step::Update,
            Step::Test,
            Step::Commit,
        ],
        &[Step::Read, Step::Read, Step::Update, Step::Test],
        &[Step::Search, Step::Read, Step::Test, Step::Update],
        &[
            Step::Read,
            Step::Search,
            Step::Update,
            Step::Test,
            Step::Commit,
        ],
    ];

    struct Decks {
        prompt_pairs: Deck<u8>,
        intents: Deck<&'static str>,
        thoughts: Deck<&'static str>,
        searches: Deck<&'static str>,
        verbs: Deck<&'static str>,
        todos: Deck<&'static [&'static str]>,
        changes: Deck<(&'static [&'static str], &'static str)>,
        bash: Deck<(&'static str, &'static [&'static str])>,
        files: Deck<&'static str>,
        alerts: Deck<AlertFixture>,
        insights: Deck<&'static str>,
        plans: Deck<&'static [Step]>,
        hints: Deck<&'static str>,
    }

    impl Decks {
        fn new(pack: &'static DomainPack, cfg: &Config, rng: &mut Rng) -> Self {
            Self {
                prompt_pairs: Deck::new(&content::PROMPT_PAIRS, rng),
                intents: Deck::new(content::INTENTS, rng),
                thoughts: Deck::new(pack.thought_templates, rng),
                searches: Deck::new(pack.searches, rng),
                verbs: Deck::new(content::VERBS, rng),
                todos: Deck::new(pack.todo_templates, rng),
                changes: Deck::new(pack.changes, rng),
                bash: Deck::new(pack.bash_runs, rng),
                files: Deck::new(pack.files, rng),
                alerts: Deck::new(pack.alerts, rng),
                insights: Deck::new(jargon::lines(cfg.jargon), rng),
                plans: Deck::new(PLANS, rng),
                hints: Deck::new(cfg.style.skin().hints, rng),
            }
        }
    }
}

// Hollywood Session implementation
pub mod hollywood_session {
    use super::*;
    use crate::style::hollywood::Hollywood;

    enum HollywoodPhase {
        SplitStream,
        FirewallBreach,
        MatrixWaterfall,
        AccessGranted,
        PacketSniff,
        BruteForceKeys,
        SatelliteScramble,
    }

    struct HollywoodPhaseImpl {
        phase: HollywoodPhase,
    }

    impl Phase for HollywoodPhaseImpl {
        fn render(
            &mut self,
            ui: &mut Ui,
            _cfg: &Config,
            _args: &Args,
            rng: &mut Rng,
            _deadline: Option<Instant>,
        ) -> bool {
            let renderer = &Hollywood;
            let speed_factor = 1.0f32;
            match self.phase {
                HollywoodPhase::SplitStream => renderer.render_split_stream(ui, rng, speed_factor),
                HollywoodPhase::FirewallBreach => {
                    renderer.render_firewall_breach(ui, rng, speed_factor)
                }
                HollywoodPhase::MatrixWaterfall => {
                    renderer.render_matrix_waterfall(ui, rng, speed_factor)
                }
                HollywoodPhase::AccessGranted => {
                    renderer.render_access_granted(ui, rng, speed_factor)
                }
                HollywoodPhase::PacketSniff => renderer.render_packet_sniff(ui, rng, speed_factor),
                HollywoodPhase::BruteForceKeys => {
                    renderer.render_brute_force_keys(ui, rng, speed_factor)
                }
                HollywoodPhase::SatelliteScramble => renderer.render_alert(ui, rng),
            }
            true
        }
    }

    pub struct HollywoodSession {
        phases: Vec<HollywoodPhaseImpl>,
        phase_idx: usize,
    }

    impl HollywoodSession {
        pub fn new() -> Self {
            use HollywoodPhase::*;
            Self {
                phases: vec![
                    HollywoodPhaseImpl { phase: SplitStream },
                    HollywoodPhaseImpl {
                        phase: FirewallBreach,
                    },
                    HollywoodPhaseImpl {
                        phase: MatrixWaterfall,
                    },
                    HollywoodPhaseImpl {
                        phase: AccessGranted,
                    },
                    HollywoodPhaseImpl { phase: PacketSniff },
                    HollywoodPhaseImpl {
                        phase: BruteForceKeys,
                    },
                    HollywoodPhaseImpl {
                        phase: SatelliteScramble,
                    },
                ],
                phase_idx: 0,
            }
        }
    }

    impl Session for HollywoodSession {
        fn next_phase(&mut self) -> Option<&mut dyn Phase> {
            if self.phase_idx >= self.phases.len() {
                self.phase_idx = 0;
                return None; // Signal cycle complete
            }
            let phase = &mut self.phases[self.phase_idx] as &mut dyn Phase;
            self.phase_idx += 1;
            Some(phase)
        }

        fn setup(&mut self, ui: &mut Ui, cfg: &Config, rng: &mut Rng) {
            let renderer = &Hollywood;
            let pack = crate::content::domain(cfg.dev_type);
            let state = crate::style::SessionState {
                model: cfg.model.as_deref().unwrap_or(renderer.skin().model),
                project: pack.project,
                tokens: 0,
                context_pct: 0,
                elapsed_secs: 0,
                phase: crate::style::TurnPhase::Idle,
                composer_text: "",
                spinner_line: "",
            };
            renderer.boot(ui, &state, cfg, rng);
        }

        fn teardown(&mut self, ui: &mut Ui) {
            let renderer = &Hollywood;
            renderer.ended(ui);
        }
    }
}

// Classic Session implementation
pub mod classic_session {
    use super::*;
    use crate::rng::Deck;
    use crate::style::classic::Classic;

    enum ClassicPhase {
        Analyze,
        Metrics,
        Network,
        System,
        Processing,
        Alert,
        TaskEvent,
    }

    struct ClassicPhaseImpl {
        phase: ClassicPhase,
    }

    impl Phase for ClassicPhaseImpl {
        fn render(
            &mut self,
            ui: &mut Ui,
            cfg: &Config,
            args: &Args,
            rng: &mut Rng,
            _deadline: Option<Instant>,
        ) -> bool {
            let renderer = &Classic;
            let speed_factor = 1.0f32;
            let budget = crate::jargon::line_budget(cfg.complexity);
            match self.phase {
                ClassicPhase::Analyze => renderer.render_analyze(ui, rng, self.services(), budget),
                ClassicPhase::Metrics => renderer.render_metrics(ui, rng, budget),
                ClassicPhase::Network => renderer.render_network(ui, rng, self.services(), budget),
                ClassicPhase::System => renderer.render_system(ui, rng, budget),
                ClassicPhase::Processing => {
                    renderer.render_processing(ui, rng, self.services(), budget)
                }
                ClassicPhase::Alert => {
                    if args.alerts && rng.chance(1, 3) {
                        renderer.render_alert(ui, rng);
                    }
                }
                ClassicPhase::TaskEvent => {
                    if rng.chance(2, 5) {
                        let task_type = rng.range(0, 3);
                        match task_type {
                            0 => renderer.render_task_progress_bar(
                                ui,
                                rng,
                                self.services(),
                                speed_factor,
                            ),
                            1 => renderer.render_task_counter_stream(
                                ui,
                                rng,
                                self.services(),
                                speed_factor,
                            ),
                            2 => renderer.render_task_spinner_job(
                                ui,
                                rng,
                                self.services(),
                                speed_factor,
                            ),
                            _ => renderer.render_task_multi_step_pipeline(
                                ui,
                                rng,
                                self.services(),
                                speed_factor,
                            ),
                        }
                    }
                }
            }
            true
        }
    }

    impl ClassicPhaseImpl {
        fn services(&mut self) -> Deck<&'static str> {
            Deck::new(
                crate::style::classic::SERVICES,
                &mut crate::rng::Rng::new(None),
            )
        }
    }

    pub struct ClassicSession {
        phases: Vec<ClassicPhaseImpl>,
        phase_idx: usize,
    }

    impl ClassicSession {
        pub fn new() -> Self {
            use ClassicPhase::*;
            Self {
                phases: vec![
                    ClassicPhaseImpl { phase: Analyze },
                    ClassicPhaseImpl { phase: Metrics },
                    ClassicPhaseImpl { phase: Network },
                    ClassicPhaseImpl { phase: System },
                    ClassicPhaseImpl { phase: Processing },
                    ClassicPhaseImpl { phase: Alert },
                    ClassicPhaseImpl { phase: TaskEvent },
                ],
                phase_idx: 0,
            }
        }
    }

    impl Session for ClassicSession {
        fn next_phase(&mut self) -> Option<&mut dyn Phase> {
            if self.phase_idx >= self.phases.len() {
                self.phase_idx = 0;
                return None; // Signal cycle complete
            }
            let phase = &mut self.phases[self.phase_idx] as &mut dyn Phase;
            self.phase_idx += 1;
            Some(phase)
        }

        fn setup(&mut self, ui: &mut Ui, cfg: &Config, rng: &mut Rng) {
            let renderer = &Classic;
            let pack = crate::content::domain(cfg.dev_type);
            let state = crate::style::SessionState {
                model: cfg.model.as_deref().unwrap_or(renderer.skin().model),
                project: pack.project,
                tokens: 0,
                context_pct: 0,
                elapsed_secs: 0,
                phase: crate::style::TurnPhase::Idle,
                composer_text: "",
                spinner_line: "",
            };
            renderer.boot(ui, &state, cfg, rng);
        }

        fn teardown(&mut self, ui: &mut Ui) {
            let renderer = &Classic;
            renderer.ended(ui);
        }
    }
}

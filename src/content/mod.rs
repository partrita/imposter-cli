//! 10-domain content engine.
//!
//! Keeps domain-neutral connective copy (`INTENTS`, `VERBS`) in `shared.rs`
//! and isolates all domain-revealing artifacts into 10 `DomainPack` modules.

use crate::types::DevelopmentType;

pub mod backend;
pub mod blockchain;
pub mod data_science;
pub mod devops;
pub mod frontend;
pub mod fullstack;
pub mod game_dev;
pub mod machine_learning;
pub mod security;
pub mod shared;
pub mod systems;

pub use shared::{INTENTS, VERBS};

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct TopicSlot {
    pub name: &'static str,
    pub component: &'static str,
    pub symptom: &'static str,
    pub metric: &'static str,
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct AlertFixture {
    pub cmd: &'static str,
    pub error_lines: &'static [&'static str],
    pub file: &'static str,
    pub edit_note: &'static str,
    pub fix_diff: &'static [&'static str],
    pub fix_line: u64,
    pub ok_out: &'static str,
}

pub struct DomainPack {
    pub project: &'static str,
    pub search_root: &'static str,
    pub files: &'static [&'static str],
    pub topics: &'static [TopicSlot],
    pub prompt_templates: &'static [&'static str],
    pub thought_templates: &'static [&'static str],
    pub todo_templates: &'static [&'static [&'static str]],
    pub searches: &'static [&'static str],
    pub changes: &'static [(&'static [&'static str], &'static str)],
    pub bash_runs: &'static [(&'static str, &'static [&'static str])],
    pub alerts: &'static [AlertFixture],
}

pub fn domain(dev: DevelopmentType) -> &'static DomainPack {
    match dev {
        DevelopmentType::Backend => &backend::PACK,
        DevelopmentType::Frontend => &frontend::PACK,
        DevelopmentType::Fullstack => &fullstack::PACK,
        DevelopmentType::DataScience => &data_science::PACK,
        DevelopmentType::DevOps => &devops::PACK,
        DevelopmentType::Blockchain => &blockchain::PACK,
        DevelopmentType::MachineLearning => &machine_learning::PACK,
        DevelopmentType::SystemsProgramming => &systems::PACK,
        DevelopmentType::GameDevelopment => &game_dev::PACK,
        DevelopmentType::Security => &security::PACK,
    }
}

/// Expands `{component}`, `{symptom}`, and `{metric}` placeholders into `buf`.
pub fn expand_template(tpl: &str, topic: TopicSlot, buf: &mut String) {
    buf.clear();
    let mut rest = tpl;
    while let Some(open) = rest.find('{') {
        buf.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else {
            buf.push('{');
            rest = after;
            continue;
        };
        let key = &after[..close];
        match key {
            "component" => buf.push_str(topic.component),
            "symptom" => buf.push_str(topic.symptom),
            "metric" => buf.push_str(topic.metric),
            "name" => buf.push_str(topic.name),
            other => {
                buf.push('{');
                buf.push_str(other);
                buf.push('}');
            }
        }
        rest = &after[close + 1..];
    }
    buf.push_str(rest);
}

/// Shuffled index pool for pairing 10 topics x 10 prompt templates = 100 unique prompts per cycle.
pub const PROMPT_PAIRS: [u8; 100] = {
    let mut arr = [0u8; 100];
    let mut i = 0;
    while i < 100 {
        arr[i] = i as u8;
        i += 1;
    }
    arr
};

/// Maps a pair index from `PROMPT_PAIRS` to a `(TopicSlot, prompt_template)` pair.
pub fn prompt_pair(pack: &DomainPack, pair_idx: u8) -> (TopicSlot, &'static str) {
    let idx = pair_idx as usize;
    let topic = pack.topics[(idx / pack.prompt_templates.len()) % pack.topics.len()];
    let tpl = pack.prompt_templates[idx % pack.prompt_templates.len()];
    (topic, tpl)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::{Deck, Rng};
    use std::collections::HashSet;

    #[test]
    fn all_ten_domains_meet_pool_minimums_and_expand_cleanly() {
        let mut buf = String::new();
        for dev in DevelopmentType::ALL {
            let pack = domain(dev);
            assert!(!pack.project.is_empty(), "{dev:?} project");
            assert!(!pack.search_root.is_empty(), "{dev:?} search_root");
            assert!(pack.files.len() >= 10, "{dev:?} files");
            assert!(pack.topics.len() >= 10, "{dev:?} topics");
            assert!(
                pack.prompt_templates.len() >= 10,
                "{dev:?} prompt_templates"
            );
            assert!(
                pack.thought_templates.len() >= 8,
                "{dev:?} thought_templates"
            );
            assert!(pack.todo_templates.len() >= 8, "{dev:?} todo_templates");
            assert!(pack.searches.len() >= 12, "{dev:?} searches");
            assert!(pack.changes.len() >= 12, "{dev:?} changes");
            assert!(pack.bash_runs.len() >= 12, "{dev:?} bash_runs");
            assert!(pack.alerts.len() >= 2, "{dev:?} alerts");

            for &topic in pack.topics {
                for &tpl in pack.prompt_templates {
                    expand_template(tpl, topic, &mut buf);
                    assert!(
                        !buf.contains('{') && !buf.contains('}'),
                        "unexpanded: {buf}"
                    );
                }
                for &tpl in pack.thought_templates {
                    expand_template(tpl, topic, &mut buf);
                    assert!(
                        !buf.contains('{') && !buf.contains('}'),
                        "unexpanded: {buf}"
                    );
                }
            }
        }
    }

    #[test]
    fn ninety_turn_prompt_simulation_has_zero_duplicates() {
        let mut buf = String::new();
        for dev in DevelopmentType::ALL {
            let pack = domain(dev);
            let mut rng = Rng::new(Some(1337));
            let mut pairs = Deck::new(&PROMPT_PAIRS, &mut rng);
            let mut seen = HashSet::new();
            for turn in 0..90 {
                let (topic, tpl) = prompt_pair(pack, pairs.next(&mut rng));
                expand_template(tpl, topic, &mut buf);
                assert!(
                    seen.insert(buf.clone()),
                    "duplicate prompt in {dev:?} at turn {turn}: {buf}"
                );
            }
        }
    }

    #[test]
    fn non_backend_domains_have_zero_backend_sentinel_leakage() {
        let sentinels = [
            "distributed-cluster",
            "cargo clippy",
            "src/api/handlers.rs",
            "payment webhook",
        ];
        for dev in DevelopmentType::ALL {
            if dev == DevelopmentType::Backend || dev == DevelopmentType::SystemsProgramming {
                continue;
            }
            let pack = domain(dev);
            for s in sentinels {
                assert!(!pack.project.contains(s), "{dev:?} project leaked {s}");
                for &f in pack.files {
                    assert!(!f.contains(s), "{dev:?} file leaked {s}");
                }
                for &(cmd, out) in pack.bash_runs {
                    assert!(!cmd.contains(s), "{dev:?} bash cmd leaked {s}");
                    for &line in out {
                        assert!(!line.contains(s), "{dev:?} bash out leaked {s}");
                    }
                }
                for a in pack.alerts {
                    assert!(!a.cmd.contains(s), "{dev:?} alert cmd leaked {s}");
                    assert!(!a.file.contains(s), "{dev:?} alert file leaked {s}");
                }
            }
        }
    }
}

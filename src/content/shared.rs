//! Domain-neutral connective copy shared across all 10 `DevelopmentType`s.

pub const INTENTS: &[&str] = &[
    "I'll start by reading the current implementation.",
    "Let me look at the failing path first.",
    "I'll trace where that regression comes from.",
    "First, let me see how this is wired up.",
    "Let me check the tests before changing anything.",
    "I'll map the call sites first.",
    "I found the relevant module. Reading it now.",
    "Let me reproduce that locally before touching anything.",
    "I'll follow the data flow from the entry point down.",
    "There are two code paths here; checking which one runs.",
    "Reading the implementation and its tests together.",
    "Let me locate the boundary where this state mutates.",
    "I want to inspect the recent diff before editing.",
    "I'll start with the smallest change that isolates the bug.",
    "Grabbing the relevant symbol definitions first.",
    "Let me check the validation rules before changing the logic.",
    "I'll verify the assumption with a quick search.",
    "The diagnostics point here; confirming it now.",
    "Let me see how the sibling module handles this case.",
    "I'll inspect the configuration precedence order.",
    "Tracing the value backwards from where it breaks.",
];

pub const VERBS: &[&str] = &[
    "Analyzing",
    "Reasoning",
    "Inspecting",
    "Tracing",
    "Evaluating",
    "Checking",
    "Synthesizing",
    "Verifying",
];

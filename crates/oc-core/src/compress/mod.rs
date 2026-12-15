//! Prompt compression (LLMLingua-inspired): a new, optional step that shrinks text before it goes
//! to the provider. Off by default; it never replaces the existing pruning/compaction/cache.
//!
//! Expected gains are modest on ordinary prose (about 1.5x to 4x); the 20x ceiling is only the
//! maximum for very redundant content (logs, repeated output) and is never promised.

pub mod heuristic;

pub use heuristic::Heuristic;

/// Bumped whenever the heuristic's output may change: part of the cache key.
pub const VERSION: &str = "h1";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Level {
    #[default]
    Light,
    Medium,
    Aggressive,
    Max,
}

impl Level {
    pub fn parse(v: Option<&str>) -> Level {
        match v {
            Some("medium") => Level::Medium,
            Some("aggressive") => Level::Aggressive,
            Some("max") => Level::Max,
            _ => Level::Light,
        }
    }
    /// The ratio the level aims for; the achieved one is always measured and reported.
    pub fn nominal_ratio(self) -> f64 {
        match self {
            Level::Light => 1.5,
            Level::Medium => 3.0,
            Level::Aggressive => 6.0,
            Level::Max => 20.0,
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Level::Light => "light",
            Level::Medium => "medium",
            Level::Aggressive => "aggressive",
            Level::Max => "max",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Ctx {
    pub level: Level,
    pub target_ratio: f64,
    pub max_ratio: f64,
    pub min_tokens: usize,
    /// Extra literal fragments that are never changed.
    pub protect_extra: Vec<String>,
    /// What to print in an omission marker, e.g. `rg "foo" src`.
    pub tool_hint: Option<String>,
}

impl Default for Ctx {
    fn default() -> Self {
        Ctx { level: Level::Light, target_ratio: 3.0, max_ratio: 20.0, min_tokens: 1500, protect_extra: Vec::new(), tool_hint: None }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Compressed {
    pub text: String,
    pub tokens_before: usize,
    pub tokens_after: usize,
    pub ratio: f64,
    pub backend: &'static str,
    pub version: &'static str,
    /// The quality guard rejected the result and the original was returned.
    pub dropped_protected_violation: bool,
}

impl Compressed {
    pub fn original(text: &str, backend: &'static str) -> Compressed {
        let n = estimate_tokens(text);
        Compressed { text: text.to_string(), tokens_before: n, tokens_after: n, ratio: 1.0, backend, version: VERSION, dropped_protected_violation: false }
    }
}

pub trait Compressor {
    fn compress(&self, input: &str, ctx: &Ctx) -> anyhow::Result<Compressed>;
}

/// Token estimate with the context estimator's prose convention (4 characters per token).
pub fn estimate_tokens(text: &str) -> usize {
    ((text.chars().count() as f64) / 4.0).ceil() as usize
}

pub fn ratio(before: usize, after: usize) -> f64 {
    if after == 0 {
        return if before == 0 { 1.0 } else { before as f64 };
    }
    (before as f64 / after as f64 * 10.0).round() / 10.0
}

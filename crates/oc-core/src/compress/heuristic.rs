//! Deterministic, model-free compressor: protected spans are never touched, negation and
//! quantity words are never removed, low-information words go until the level is reached.

use super::{Compressed, Compressor, Ctx, Level, VERSION, estimate_tokens, ratio};

pub const BACKEND: &str = "heuristic";

/// Words whose removal would change meaning: never dropped.
const KEEP: &[&str] = &[
    "não", "nao", "nunca", "jamais", "sem", "apenas", "somente", "só", "so", "deve", "devem", "precisa", "precisam",
    "obrigatório", "obrigatorio", "proibido", "not", "never", "without", "only", "must", "should", "always", "all",
    "any", "none", "except", "unless", "before", "after", "no", "yes",
];

/// Politeness and hedging: dropped first (whole phrases, then words).
const FILLER_WORDS: &[&str] = &[
    "por favor", "gostaria de", "basicamente", "simplesmente", "na verdade", "eu acho", "acho que", "just", "please",
    "kindly", "i think", "really", "actually", "basically", "simply",
];

/// Very common words: low information weight.
const COMMON: &[&str] = &[
    "de", "do", "da", "dos", "das", "em", "no", "na", "nos", "nas", "para", "pra", "com", "por", "que", "se", "o", "a",
    "os", "as", "um", "uma", "e", "ou", "é", "eh", "ser", "foi", "the", "of", "to", "and", "or", "is", "are", "in", "on",
    "for", "with", "that", "this", "it",
];

/// Weight of a token: higher means more information.
fn weight(word: &str) -> u8 {
    let w = word.trim_matches(|c: char| !c.is_alphanumeric() && c != '_' && c != '-' && c != '.' && c != '/').to_lowercase();
    if w.is_empty() {
        return 0;
    }
    if KEEP.contains(&w.as_str()) || protected_token(word) {
        return u8::MAX;
    }
    if COMMON.contains(&w.as_str()) {
        return 1;
    }
    // Rare/long words carry more; digits already count as protected.
    (2 + (w.chars().count().min(8) as u8) / 2).min(6)
}

/// Tokens that must survive verbatim inside prose: URLs, paths, identifiers, numbers, hashes,
/// quoted strings and inline code.
pub fn protected_token(tok: &str) -> bool {
    if tok.chars().any(|c| c.is_ascii_digit()) {
        return true;
    }
    if tok.contains("://") || tok.contains("::") || tok.contains('/') || tok.contains('\\') || tok.contains('_') {
        return true;
    }
    if tok.starts_with('`') || tok.starts_with('"') || tok.starts_with('\'') {
        return true;
    }
    // CamelCase with two humps: FooBar.
    let uppers = tok.chars().filter(|c| c.is_uppercase()).count();
    uppers >= 2 && tok.chars().next().is_some_and(|c| c.is_uppercase())
}

/// A whole line that is never changed: fenced code, error text, stack frames, shell commands.
fn protected_line(line: &str) -> bool {
    let l = line.trim_start();
    l.starts_with("```") || l.starts_with("$ ") || l.starts_with("> ")
        || l.starts_with("error") || l.starts_with("Error") || l.contains("Error:") || l.contains("panicked at")
        || l.starts_with("at ") || l.starts_with("Traceback") || l.contains(" at ") && l.contains(":\\")
        || l.starts_with("remote:") || l.starts_with("#") && l.len() > 2 && l.as_bytes()[1].is_ascii_digit()
        || l.starts_with("thread '") || l.starts_with("warning:")
}

fn protect_line(line: &str, ctx: &Ctx) -> bool {
    ctx.protect_extra.iter().any(|p| !p.is_empty() && line.contains(p.as_str())) || protected_line(line)
}

/// One pass: protected lines verbatim, prose lines compressed, then repeated-line folding.
fn compress_once(input: &str, ctx: &Ctx) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut in_fence = false;
    for line in input.split_inclusive('\n') {
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
            out.push(line.to_string());
        } else if in_fence || protect_line(line, ctx) {
            out.push(line.to_string());
        } else {
            out.push(compress_prose(line, ctx));
        }
    }
    fold_repeats(&out, ctx).join("")
}

/// Drop the lowest-weight words until the level's threshold, keeping order and punctuation.
fn compress_prose(line: &str, ctx: &Ctx) -> String {
    let indent: String = line.chars().take_while(|c| *c == ' ' || *c == '\t').collect();
    let body = &line[indent.len()..];
    if body.trim().is_empty() {
        return "\n".to_string();
    }
    let end = if body.ends_with('\n') { "\n" } else { "" };
    let words: Vec<&str> = body.trim_end().split_whitespace().collect();
    let threshold: u8 = match ctx.level {
        Level::Light => 1,
        Level::Medium => 2,
        Level::Aggressive => 3,
        Level::Max => 4,
    };
    let mut kept: Vec<&str> = Vec::with_capacity(words.len());
    for w in &words {
        let filler = FILLER_WORDS.iter().any(|f| w.to_lowercase().trim_matches(|c: char| !c.is_alphanumeric()) == f.trim_matches(|c: char| !c.is_alphanumeric()) || w.to_lowercase().contains(f));
        let wt = if filler { 0 } else { weight(w) };
        if wt > threshold {
            kept.push(w);
        }
    }
    // Never empty a line that had text.
    if kept.is_empty() {
        kept = words.iter().filter(|w| weight(w) == u8::MAX).copied().collect();
        if kept.is_empty() {
            return line.to_string();
        }
    }
    format!("{indent}{}{end}", kept.join(" "))
}

/// Consecutive identical lines collapse to one with `[×N]`; long runs keep head and tail.
fn fold_repeats(lines: &[String], ctx: &Ctx) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let mut j = i + 1;
        while j < lines.len() && lines[j] == lines[i] {
            j += 1;
        }
        let n = j - i;
        if n > 1 {
            let line = lines[i].trim_end_matches('\n');
            out.push(format!("{line} [×{n}]\n"));
        } else {
            out.push(lines[i].clone());
        }
        i = j;
    }
    let _ = ctx;
    out
}

/// The quality guard: protected lines, the numbers multiset and every KEEP word survive.
fn guard(original: &str, compressed: &str, ctx: &Ctx) -> Option<String> {
    if compressed.trim().is_empty() {
        return None;
    }
    for line in original.split_inclusive('\n') {
        if protect_line(line, ctx) && !compressed.contains(line.trim_end_matches('\n')) {
            return None;
        }
    }
    let numbers = |s: &str| -> Vec<String> {
        // The repeat marker's own count is not content: it is not compared.
        let s: String = s.split("[×").enumerate().map(|(i, part)| if i == 0 { part.to_string() } else { part.split_once(']').map(|x| x.1).unwrap_or("").to_string() }).collect();
        let mut v: Vec<String> = s.split(|c: char| !c.is_ascii_digit()).filter(|p| !p.is_empty()).map(str::to_string).collect();
        v.sort();
        v
    };
    if numbers(original) != numbers(compressed) {
        return None;
    }
    let low = original.to_lowercase();
    let lowc = compressed.to_lowercase();
    for k in KEEP {
        if low.split(|c: char| !c.is_alphanumeric()).any(|w| w == *k) && !lowc.split(|c: char| !c.is_alphanumeric()).any(|w| w == *k) {
            return None;
        }
    }
    Some(compressed.to_string())
}

pub struct Heuristic;

impl Compressor for Heuristic {
    fn compress(&self, input: &str, ctx: &Ctx) -> anyhow::Result<Compressed> {
        let before = estimate_tokens(input);
        if input.trim().is_empty() || before < ctx.min_tokens {
            return Ok(Compressed::original(input, BACKEND));
        }
        // Fixed point: the result compresses to itself, so compress(compress(x)) == compress(x).
        let mut text = compress_once(input, ctx);
        for _ in 0..4 {
            let next = compress_once(&text, ctx);
            if next == text {
                break;
            }
            text = next;
        }
        let (text, dropped) = match guard(input, &text, ctx) {
            Some(t) => (t, false),
            None => (input.to_string(), true),
        };
        let after = estimate_tokens(&text);
        Ok(Compressed { text, tokens_before: before, tokens_after: after, ratio: ratio(before, after), backend: BACKEND, version: VERSION, dropped_protected_violation: dropped })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx(level: Level) -> Ctx {
        Ctx { level, min_tokens: 1, ..Ctx::default() }
    }

    fn big() -> String {
        let mut s = String::from("Por favor, gostaria de explicar basicamente a configuração do projeto.\n```\nfn main() { println!(\"hi\"); }\n```\n");
        for i in 0..40 {
            s.push_str(&format!("O servidor local escuta em http://127.0.0.1:{} e grava em C:\\dev\\app\\config.json sem sobrescrever nada.\n", 4000 + i));
        }
        s.push_str("Nunca remova o arquivo de configuração antes de rodar o teste.\n");
        s
    }

    #[test]
    fn protected_content_negations_and_numbers_survive() {
        let input = big();
        for level in [Level::Light, Level::Medium, Level::Aggressive, Level::Max] {
            let c = Heuristic.compress(&input, &ctx(level)).unwrap();
            assert!(!c.dropped_protected_violation, "{level:?}");
            assert!(c.text.contains("fn main() { println!(\"hi\"); }"), "{level:?}");
            assert!(c.text.to_lowercase().contains("nunca"), "{level:?}");
            assert!(c.text.contains("sem "), "{level:?}");
            assert!(c.text.contains("127.0.0.1"), "{level:?}");
            assert!(c.text.contains("config.json"), "{level:?}");
            assert!(c.tokens_after <= c.tokens_before, "{level:?}");
        }
    }

    #[test]
    fn deterministic_and_idempotent() {
        let input = big();
        let c1 = Heuristic.compress(&input, &ctx(Level::Medium)).unwrap();
        let c2 = Heuristic.compress(&input, &ctx(Level::Medium)).unwrap();
        assert_eq!(c1.text, c2.text);
        let again = Heuristic.compress(&c1.text, &Ctx { min_tokens: 0, ..ctx(Level::Medium) }).unwrap();
        assert_eq!(again.text, c1.text);
    }

    #[test]
    fn repeats_fold() {
        let input = "same line here\n".repeat(30);
        let c = Heuristic.compress(&input, &ctx(Level::Light)).unwrap();
        assert!(c.text.contains("[×30]"), "{}", c.text);
    }

    #[test]
    fn unicode_empty_and_huge_inputs_do_not_panic() {
        let emoji = "😀 漢字 ção ".repeat(50);
        let c = Heuristic.compress(&emoji, &ctx(Level::Aggressive)).unwrap();
        assert!(!c.text.is_empty());
        let empty = Heuristic.compress("", &ctx(Level::Max)).unwrap();
        assert_eq!(empty.tokens_after, 0);
        let huge = "palavra comum ".repeat(20_000);
        let h = Heuristic.compress(&huge, &ctx(Level::Medium)).unwrap();
        assert!(h.tokens_after <= h.tokens_before);
    }
}

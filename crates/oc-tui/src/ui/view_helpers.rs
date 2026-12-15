//! Logo data (`src/logo.ts`, verbatim), logo rendering and the exit epilogue
//! (`src/util/presentation.ts`).

use super::text::{SLine, Seg};
use crate::theme::{Theme, tint};
use ratatui::style::{Modifier, Style};

/// "TSUR" half of the tsurugi wordmark (same 4-wide block font as upstream's logo).
pub const LOGO_LEFT: [&str; 4] = ["                   ", "████ █▀▀▀ █__█ █▀▀█", "▀██▀ ▀███ █__█ ████", "▀██▀ ▀▀▀█ ▀▀▀▀ █▀██"];
/// "UGI" half.
pub const LOGO_RIGHT: [&str; 4] = [
    "              ",
    "█▀▀▀ █__█ █▀▀█",
    "█__▀ █__█ ▀██▀",
    "█▄▄█ ▀▀▀▀ █▀▀█",
];
pub const GO_LEFT: [&str; 4] = ["", "", "剣", ""];
pub const GO_RIGHT: [&str; 4] = ["", "", "剣", ""];

/// Tsurugi home wordmark: 6-row pixel glyphs halved into 4 terminal lines (`▀`/`▄`),
/// "tsu" grey + "rugi" crimson, each lit pixel casting a shadow one pixel down-right.
const TSURUGI_GLYPHS: &[(&str, [&str; 6])] = &[
    ("t", ["001100", "111111", "111111", "001100", "001111", "001111"]),
    ("s", ["011111", "110000", "011110", "000011", "000011", "111110"]),
    ("u", ["110011", "110011", "110011", "110011", "110011", "011111"]),
    ("r", ["111110", "110011", "110011", "111110", "110011", "110011"]),
    ("g", ["011110", "110011", "110000", "110111", "110011", "011110"]),
    ("i", ["11", "00", "11", "11", "11", "11"]),
];
const TSURUGI_WORD: &str = "tsurugi";
const TSURUGI_SPLIT: usize = 3;
const TSURUGI_SPACING: i32 = 2;
const TSURUGI_LETTER: [crate::theme::Rgba; 2] = [crate::theme::Rgba::rgb(0x8b, 0x93, 0xa1), crate::theme::Rgba::rgb(0xe0, 0x24, 0x3c)];
const TSURUGI_SHADOW: [crate::theme::Rgba; 2] = [crate::theme::Rgba::rgb(0x2d, 0x34, 0x42), crate::theme::Rgba::rgb(0x6b, 0x14, 0x24)];

fn tsurugi_logo_lines() -> Vec<SLine> {
    use std::collections::HashMap;
    let mut lit: HashMap<(i32, i32), usize> = HashMap::new();
    let mut cx: i32 = 0;
    // Drive the drawing from the word itself (7 letters: the second `u` is crimson, by index).
    for (i, ch) in TSURUGI_WORD.chars().enumerate() {
        let rows = TSURUGI_GLYPHS.iter().find(|(k, _)| k.chars().next() == Some(ch)).map(|(_, rows)| rows).expect("glyph");
        let group = usize::from(i >= TSURUGI_SPLIT);
        for (y, row) in rows.iter().enumerate() {
            for (x, v) in row.chars().enumerate() {
                if v == '1' {
                    lit.insert((cx + x as i32, y as i32), group);
                }
            }
        }
        cx += rows[0].len() as i32 + TSURUGI_SPACING;
    }
    let mut grid: HashMap<(i32, i32), crate::theme::Rgba> = lit.iter().map(|(k, g)| (*k, TSURUGI_LETTER[*g])).collect();
    for ((x, y), g) in &lit {
        let key = (x + 1, y + 1);
        if !lit.contains_key(&key) && !grid.contains_key(&key) {
            grid.insert(key, TSURUGI_SHADOW[*g]);
        }
    }
    let width = cx - TSURUGI_SPACING + 1;
    (0..4)
        .map(|line| {
            let mut segs = Vec::with_capacity(width as usize);
            for x in 0..width {
                let top = grid.get(&(x, line * 2));
                let bot = grid.get(&(x, line * 2 + 1));
                let seg = match (top, bot) {
                    (Some(t), Some(b)) => Seg::new("▀", Style::default().fg(t.tui()).bg(b.tui())),
                    (Some(t), None) => Seg::new("▀", Style::default().fg(t.tui())),
                    (None, Some(b)) => Seg::new("▄", Style::default().fg(b.tui())),
                    (None, None) => Seg::new(" ", Style::default()),
                };
                segs.push(seg);
            }
            SLine::new(segs)
        })
        .collect()
}

pub fn logo_line(text: &str, t: &Theme, fg: crate::theme::Rgba, bold: bool) -> Vec<Seg> {
    let shadow = tint(t.background.base, fg, 0.25);
    let mut base = Style::default().fg(fg.tui());
    if bold {
        base = base.add_modifier(Modifier::BOLD);
    }
    text.chars()
        .map(|c| match c {
            '_' => Seg::new(" ", base.bg(shadow.tui())),
            '^' => Seg::new("▀", base.bg(shadow.tui())),
            '~' => Seg::new("▀", Style::default().fg(shadow.tui())),
            ',' => Seg::new("▄", Style::default().fg(shadow.tui())),
            other => Seg::new(other.to_string(), base),
        })
        .collect()
}

/// Logo lines for the terminal size (`src/component/logo.tsx` breakpoints).
pub fn logo(t: &Theme, w: u16, h: u16) -> Vec<SLine> {
    if h < 12 {
        return vec![];
    }
    if w < 19 {
        return GO_RIGHT[1..].iter().map(|l| SLine::new(logo_line(l, t, t.text.base, true))).collect();
    }
    if w < 52 {
        let mut out: Vec<SLine> = LOGO_LEFT[1..].iter().map(|l| SLine::new(logo_line(l, t, t.text.muted, false))).collect();
        out.extend(LOGO_RIGHT.iter().map(|l| SLine::new(logo_line(l, t, t.text.base, true))));
        return out;
    }
    tsurugi_logo_lines()
}

fn ansi_logo_half(line: &str, fg: &str, shadow: &str, bg: &str) -> String {
    let reset = "\x1b[0m";
    let mut out = String::new();
    for c in line.chars() {
        match c {
            '_' => out.push_str(&format!("{bg} {reset}")),
            '^' => out.push_str(&format!("{fg}{bg}▀{reset}")),
            '~' => out.push_str(&format!("{shadow}▀{reset}")),
            ' ' => out.push(' '),
            other => out.push_str(&format!("{fg}{other}{reset}")),
        }
    }
    out
}

/// `sessionEpilogue({title, sessionID})`.
pub fn session_epilogue(title: &str, session_id: &str) -> String {
    epilogue(Some((title, session_id)), None)
}

/// `epilogue({session, updatedVersion})`: the wordmark, "Run tsurugi to use <version>" after an install, then the
/// session and how to continue it.
pub fn epilogue(session: Option<(&str, &str)>, updated_version: Option<&str>) -> String {
    let reset = "\x1b[0m";
    let bold = "\x1b[1m";
    let dim = "\x1b[90m";
    let mut lines = Vec::new();
    for i in 0..4 {
        let left = ansi_logo_half(LOGO_LEFT[i], "\x1b[90m", "\x1b[38;5;235m", "\x1b[48;5;235m");
        let right = ansi_logo_half(LOGO_RIGHT[i], reset, "\x1b[38;5;238m", "\x1b[48;5;238m");
        lines.push(format!("  {left} {right}"));
    }
    lines.push(String::new());
    if let Some(v) = updated_version {
        lines.push(format!("  {dim}Execute {reset}{bold}tsurugi{reset}{dim} para usar a versão {reset}{bold}{v}{reset}"));
        lines.push(String::new());
    }
    if let Some((title, session_id)) = session {
        lines.push(format!("  {dim}{:<10}{reset}{bold}{title}{reset}", "Session"));
        lines.push(format!("  {dim}{:<10}{reset}{bold}tsurugi -s {session_id}{reset}", "Continue"));
        lines.push(String::new());
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    #[test]
    fn tsurugi_logo_is_the_word_tsurugi_at_51_wide() {
        assert_eq!(super::TSURUGI_WORD, "tsurugi");
        assert_eq!(super::TSURUGI_WORD.chars().count(), 7);
        for ch in super::TSURUGI_WORD.chars() {
            assert!(super::TSURUGI_GLYPHS.iter().any(|(k, _)| k.chars().next() == Some(ch)), "no glyph for {ch}");
        }
        let lines = super::tsurugi_logo_lines();
        assert_eq!(lines.len(), 4);
        for line in &lines {
            assert_eq!(line.width(), 51);
        }
    }

    #[test]
    fn epilogue_format() {
        let e = super::session_epilogue("Fix bug", "ses_1");
        assert!(e.contains("\x1b[90mSession   \x1b[0m\x1b[1mFix bug\x1b[0m"));
        assert!(e.contains("Continue  \x1b[0m\x1b[1mtsurugi -s ses_1"));
        assert_eq!(e.lines().count(), 7);
    }
}

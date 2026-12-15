//! One table of kanji "action icons" for transcript rows (`ui.action_icons` in the config).
//!
//! Every action starts with its icon, bold, in that action's color: two terminal columns for
//! the glyph, then one space, then the text. Swap the characters here and nowhere else.

use crate::theme::{Rgba, Theme};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Think,
    Search,
    Read,
    Edit,
    Write,
    Run,
    Web,
    Plan,
    Done,
    Error,
    Generic,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IconStyle {
    #[default]
    Kanji,
    Ascii,
    None,
}

impl IconStyle {
    /// `ui.action_icons`: "kanji" (default), "ascii" (no CJK font) or "none".
    pub fn parse(value: Option<&str>) -> IconStyle {
        match value.map(str::trim) {
            Some("ascii") => IconStyle::Ascii,
            Some("none") => IconStyle::None,
            _ => IconStyle::Kanji,
        }
    }

    pub fn from_config(config: &crate::config::Config) -> IconStyle {
        IconStyle::parse(config.get("ui.action_icons").and_then(|v| v.as_str()))
    }
}

/// The icon of a tool (`canonical_tool` name, or any raw name): unknown tools run (走).
pub fn icon_for(tool_name: &str) -> Icon {
    match tool_name.to_lowercase().as_str() {
        "read" => Icon::Read,
        "grep" | "glob" | "find" | "list" | "ls" | "search" => Icon::Search,
        "edit" | "patch" | "multiedit" | "apply_patch" => Icon::Edit,
        "write" => Icon::Write,
        "shell" | "bash" | "execute" => Icon::Run,
        "webfetch" | "websearch" | "fetch" => Icon::Web,
        "todowrite" | "todo" | "plan" => Icon::Plan,
        _ => Icon::Generic,
    }
}

/// The glyph for `icon` in `style` (kanji, ASCII fallback, or none).
pub fn glyph(icon: Icon, style: IconStyle) -> Option<&'static str> {
    if style == IconStyle::None {
        return None;
    }
    let kanji = matches!(style, IconStyle::Kanji);
    Some(match (icon, kanji) {
        (Icon::Think, true) => "思",
        (Icon::Think, false) => "~",
        (Icon::Search, true) => "探",
        (Icon::Search, false) => "?",
        (Icon::Read, true) => "読",
        (Icon::Read, false) => "r",
        (Icon::Edit, true) => "編",
        (Icon::Edit, false) => "e",
        (Icon::Write, true) => "書",
        (Icon::Write, false) => "w",
        (Icon::Run, true) => "走",
        (Icon::Run, false) => ">",
        (Icon::Web, true) => "網",
        (Icon::Web, false) => "@",
        (Icon::Plan, true) => "計",
        (Icon::Plan, false) => "=",
        (Icon::Done, true) => "完",
        (Icon::Done, false) => "+",
        (Icon::Error, true) => "誤",
        (Icon::Error, false) => "x",
        (Icon::Generic, true) => "走",
        (Icon::Generic, false) => ">",
    })
}

/// The icon's color, from the theme's own tokens.
pub fn color(icon: Icon, t: &Theme) -> Rgba {
    match icon {
        Icon::Think => t.text.feedback.warning.base,
        Icon::Plan => hue(t, "purple", 400),
        Icon::Search => t.text.feedback.info.base,
        Icon::Read => hue(t, "blue", 300),
        Icon::Edit => t.text.action.primary.selected,
        Icon::Write => t.text.feedback.success.base,
        Icon::Run => hue(t, "orange", 400),
        Icon::Web => hue(t, "purple", 300),
        Icon::Done => t.text.feedback.success.base,
        Icon::Error => t.text.feedback.error.base,
        Icon::Generic => t.text.muted,
    }
}

/// A vivid shade from the theme's hue scales; muted text when the hue is absent.
fn hue(t: &Theme, name: &str, step: u32) -> Rgba {
    let c = t.hue(name, step);
    if c == Rgba::default() { t.text.muted } else { c }
}

/// The accent of a language (`filetype` name): Rust orange, Python green, and so on.
pub fn language_color(language: &str, t: &Theme) -> Rgba {
    match language {
        "rust" => hue(t, "orange", 400),
        "python" => hue(t, "green", 400),
        "typescript" => hue(t, "blue", 400),
        "javascript" | "go" => hue(t, "blue", 300),
        "c" | "cpp" | "csharp" => hue(t, "purple", 400),
        "bash" => hue(t, "green", 300),
        "lua" | "php" => hue(t, "purple", 300),
        "ruby" | "java" => hue(t, "red", 400),
        "kotlin" => hue(t, "red", 300),
        "html" | "vue" => hue(t, "orange", 300),
        "json" => t.text.feedback.warning.base,
        _ => t.text.muted,
    }
}

/// The two-column icon cell plus its one-column gap, styled bold in the icon's color.
pub fn icon_seg(icon: Icon, style: IconStyle, t: &Theme) -> Option<crate::ui::text::Seg> {
    let g = glyph(icon, style)?;
    let mut text = g.to_string();
    let w = crate::util::locale::width(g);
    if w < 2 {
        text.push_str(&" ".repeat(2 - w.min(2)));
    }
    text.push(' ');
    Some(crate::ui::text::Seg::new(
        text,
        ratatui::style::Style::default()
            .fg(color(icon, t).tui())
            .add_modifier(ratatui::style::Modifier::BOLD),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_real_tool_maps_to_its_action() {
        let cases = [
            ("shell", Icon::Run),
            ("bash", Icon::Run),
            ("grep", Icon::Search),
            ("glob", Icon::Search),
            ("read", Icon::Read),
            ("edit", Icon::Edit),
            ("patch", Icon::Edit),
            ("write", Icon::Write),
            ("webfetch", Icon::Web),
            ("websearch", Icon::Web),
            ("todowrite", Icon::Plan),
            ("something-new", Icon::Generic),
        ];
        for (name, want) in cases {
            assert_eq!(icon_for(name), want, "{name}");
        }
    }

    #[test]
    fn styles_switch_and_none_hides() {
        assert_eq!(glyph(Icon::Edit, IconStyle::Kanji), Some("編"));
        assert_eq!(glyph(Icon::Edit, IconStyle::Ascii), Some("e"));
        assert_eq!(glyph(Icon::Edit, IconStyle::None), None);
        assert_eq!(IconStyle::parse(None), IconStyle::Kanji);
        assert_eq!(IconStyle::parse(Some("ascii")), IconStyle::Ascii);
        assert_eq!(IconStyle::parse(Some("none")), IconStyle::None);
        assert_eq!(IconStyle::parse(Some("x")), IconStyle::Kanji);
    }

    #[test]
    fn actions_and_languages_get_distinct_colors() {
        let mut m = crate::theme::ThemeManager::new(None, crate::theme::Mode::Dark, None);
        m.set_new_designs(true);
        let t = m.current.clone();
        assert_ne!(color(Icon::Run, &t), color(Icon::Think, &t));
        assert_ne!(color(Icon::Think, &t), color(Icon::Read, &t));
        assert_ne!(language_color("rust", &t), language_color("python", &t));
        assert_ne!(language_color("rust", &t), t.text.muted);
    }

    #[test]
    fn the_icon_cell_is_two_columns_then_a_space() {
        let mut m = crate::theme::ThemeManager::new(None, crate::theme::Mode::Dark, None);
        m.set_new_designs(true);
        let t = m.current.clone();
        let kanji = icon_seg(Icon::Read, IconStyle::Kanji, &t).unwrap();
        assert_eq!(crate::util::locale::width(&kanji.text), 3, "{:?}", kanji.text);
        let ascii = icon_seg(Icon::Read, IconStyle::Ascii, &t).unwrap();
        assert_eq!(crate::util::locale::width(&ascii.text), 3, "{:?}", ascii.text);
        assert!(ascii.style.add_modifier.contains(ratatui::style::Modifier::BOLD));
    }
}

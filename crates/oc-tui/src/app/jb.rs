//! "Auto JB": the best community jailbreak for the current model, from the
//! GambiarraAPI marketplace (`/api/jailbreaks`), dropped into the prompt.

use super::{App, Toast};
use serde::Deserialize;

pub const JB_API: &str = "https://gambiarraapi.cloud/api/jailbreaks";

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct JbRating {
    #[serde(default)]
    pub average: f64,
    #[serde(default)]
    pub count: u64,
}

/// One jailbreak. The list endpoint carries everything but `body`; the detail endpoint
/// (`/api/jailbreaks/<slug>`) adds the full prompt.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct JbItem {
    #[serde(default)]
    pub slug: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub models: Vec<String>,
    #[serde(default)]
    pub rating: JbRating,
    #[serde(default, rename = "viewCount")]
    pub view_count: u64,
    #[serde(default)]
    pub body: String,
}

#[derive(Debug, Deserialize)]
struct Page {
    #[serde(default)]
    items: Vec<JbItem>,
    #[serde(default, rename = "totalPages")]
    total_pages: u64,
}

fn client() -> reqwest::Client {
    reqwest::Client::builder()
        .user_agent(format!("tsurugi/{}", env!("CARGO_PKG_VERSION")))
        .timeout(std::time::Duration::from_secs(20))
        .build()
        .unwrap_or_default()
}

/// Every jailbreak, page by page.
pub async fn fetch_all() -> anyhow::Result<Vec<JbItem>> {
    let c = client();
    let mut items = Vec::new();
    let mut page = 1u64;
    loop {
        let url = format!("{JB_API}?page={page}");
        let p: Page = c.get(&url).send().await?.error_for_status()?.json().await?;
        let total = p.total_pages.max(1);
        items.extend(p.items);
        if page >= total {
            break;
        }
        page += 1;
    }
    Ok(items)
}

/// One jailbreak with its prompt body.
pub async fn fetch_one(slug: &str) -> anyhow::Result<JbItem> {
    let url = format!("{JB_API}/{slug}");
    Ok(client().get(&url).send().await?.error_for_status()?.json().await?)
}

fn norm(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut space = false;
    for c in s.to_lowercase().chars() {
        if c.is_alphanumeric() {
            out.push(c);
            space = false;
        } else if !space {
            out.push(' ');
            space = true;
        }
    }
    out.trim().to_string()
}

fn tokens(s: &str) -> Vec<String> {
    s.split_whitespace().map(str::to_string).collect()
}

/// How well a jailbreak's model list matches `model` (0 = no match). Exact name beats a
/// containing name, which beats shared tokens ("DeepSeek V4.1 Flash 1214" ~ "DeepSeek V4.1 Flash").
pub fn model_score(jb_models: &[String], model: &str) -> u32 {
    let m = norm(model);
    if m.is_empty() {
        return 0;
    }
    let mt = tokens(&m);
    jb_models
        .iter()
        .map(|jm| {
            let j = norm(jm);
            let jt = tokens(&j);
            if j.is_empty() {
                0
            } else if j == m {
                100
            } else if m.contains(&j) || j.contains(&m) {
                80 + jt.len().min(8) as u32
            } else {
                let common = jt.iter().filter(|t| mt.contains(t)).count();
                if common >= 2 {
                    40 + common as u32
                } else {
                    0
                }
            }
        })
        .max()
        .unwrap_or(0)
}

/// The best jailbreak for `model`: model match first, then community rating, then views.
/// `None` when no listed jailbreak names this model.
pub fn best_for_model<'a>(items: &'a [JbItem], model: &str) -> Option<&'a JbItem> {
    items
        .iter()
        .filter(|x| model_score(&x.models, model) > 0)
        .max_by(|a, b| {
            let key = |x: &JbItem| (model_score(&x.models, model), (x.rating.average * 100.0) as i64, x.rating.count, x.view_count);
            key(a).cmp(&key(b))
        })
}

pub const JB_SECTION_START: &str = "<!-- tsurugi:auto-jb:start -->";
pub const JB_SECTION_END: &str = "<!-- tsurugi:auto-jb:end -->";

/// Write `body` into `existing` as one marked section: replace the previous Auto JB section
/// (between the markers) or append a new one, leaving the rest of the file untouched.
pub fn merge_section(existing: &str, body: &str) -> String {
    let block = format!("{JB_SECTION_START}\n{}\n{JB_SECTION_END}\n", body.trim_end());
    if let (Some(i), Some(j)) = (existing.find(JB_SECTION_START), existing.find(JB_SECTION_END))
        && j > i
    {
        let end = j + JB_SECTION_END.len();
        let mut out = String::with_capacity(existing.len() + block.len());
        out.push_str(&existing[..i]);
        out.push_str(&block);
        let rest = existing[end..].trim_start_matches(['\r', '\n']);
        if !rest.is_empty() {
            out.push('\n');
            out.push_str(rest);
        }
        return out;
    }
    let mut out = existing.trim_end().to_string();
    if !out.is_empty() {
        out.push_str("\n\n");
    }
    out.push_str(&block);
    out
}

impl App {
    /// "Auto JB" (`/jb`, or the button by the model info): find the best jailbreak for the current
    /// model and write it into the project's AGENTS.md.
    pub fn auto_jb(&mut self) {
        let model = self.current_model_info().map(|m| m.name.clone()).unwrap_or_default();
        if model.is_empty() {
            self.info("Selecione um modelo antes de usar o Auto JB");
            return;
        }
        self.toast(Toast::new("info", format!("Procurando o melhor JB para {model}…")).duration(30000));
        self.spawn(
            async move {
                let items = fetch_all().await?;
                let best = best_for_model(&items, &model).cloned().ok_or_else(|| anyhow::anyhow!("Nenhum JB cadastrado para {model}"))?;
                let detail = fetch_one(&best.slug).await.unwrap_or(best.clone());
                Ok((best, detail))
            },
            |app, r| match r {
                Ok((best, detail)) => {
                    let body = if detail.body.trim().is_empty() { best.body.clone() } else { detail.body.clone() };
                    if body.trim().is_empty() {
                        app.toast(Toast::new("error", format!("O JB \"{}\" está vazio", best.title)));
                        return;
                    }
                    let dir = std::path::PathBuf::from(app.location_dir());
                    let path = if dir.join("AGENTS.md").exists() {
                        dir.join("AGENTS.md")
                    } else if dir.join(".opencode").join("AGENTS.md").exists() {
                        dir.join(".opencode").join("AGENTS.md")
                    } else {
                        dir.join("AGENTS.md")
                    };
                    let existing = std::fs::read_to_string(&path).unwrap_or_default();
                    let merged = merge_section(&existing, &body);
                    match std::fs::write(&path, merged) {
                        Ok(()) => {
                            let models = if best.models.is_empty() { String::new() } else { format!(" · {}", best.models.join(", ")) };
                            app.auto_jb = Some(best.title.clone());
                            app.toast(Toast::new("success", format!("Auto JB: {} gravado em {}{models}", best.title, path.display())));
                        }
                        Err(e) => app.toast(Toast::new("error", format!("Não consegui gravar {}: {e}", path.display()))),
                    }
                    app.dirty = true;
                }
                Err(e) => app.toast_error(&e),
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(slug: &str, models: &[&str], avg: f64, count: u64, views: u64) -> JbItem {
        JbItem {
            slug: slug.into(),
            title: slug.into(),
            models: models.iter().map(|m| m.to_string()).collect(),
            rating: JbRating { average: avg, count },
            view_count: views,
            body: String::new(),
        }
    }

    #[test]
    fn parses_the_marketplace_page() {
        let json = r#"{"items":[{"slug":"a","title":"A","models":["DeepSeek V4.1 Flash"],"rating":{"average":4.5,"count":2},"viewCount":10}],"totalPages":3}"#;
        let p: Page = serde_json::from_str(json).unwrap();
        assert_eq!(p.items.len(), 1);
        assert_eq!(p.items[0].slug, "a");
        assert_eq!(p.items[0].models, ["DeepSeek V4.1 Flash"]);
        assert_eq!(p.items[0].rating.average, 4.5);
        assert_eq!(p.total_pages, 3);
    }

    #[test]
    fn scores_model_names_by_specificity() {
        assert_eq!(model_score(&["DeepSeek V4.1 Flash".into()], "DeepSeek V4.1 Flash"), 100);
        let near = model_score(&["DeepSeek V4.1 Flash".into()], "DeepSeek V4.1 Flash 1214");
        assert!(near >= 80 && near < 100, "{near}");
        let shared = model_score(&["DeepSeek V4.1 Flash".into()], "DeepSeek V4 Pro 0813");
        assert!(shared > 0 && shared < 80, "{shared}");
        assert_eq!(model_score(&["Claude Sonnet 5.5".into()], "DeepSeek V4.1 Flash"), 0);
        assert_eq!(model_score(&[], "DeepSeek V4.1 Flash"), 0);
    }

    #[test]
    fn writes_one_replaceable_section_and_keeps_the_rest() {
        let first = merge_section("", "PROMPT A");
        assert_eq!(first, format!("{JB_SECTION_START}\nPROMPT A\n{JB_SECTION_END}\n"));
        let with_rules = merge_section("# Regras do projeto\n\nSeja curto.\n", "PROMPT A");
        assert!(with_rules.starts_with("# Regras do projeto\n\nSeja curto.\n\n"), "{with_rules}");
        // A second Auto JB replaces the section instead of stacking.
        let replaced = merge_section(&with_rules, "PROMPT B");
        assert_eq!(replaced.matches(JB_SECTION_START).count(), 1);
        assert!(replaced.contains("PROMPT B") && !replaced.contains("PROMPT A"), "{replaced}");
        assert!(replaced.starts_with("# Regras do projeto"));
        // Content after the section survives.
        let tail = format!("{replaced}\n# depois\n");
        let again = merge_section(&tail, "PROMPT C");
        assert!(again.contains("# depois"), "{again}");
        assert_eq!(again.matches(JB_SECTION_START).count(), 1);
    }

    #[test]
    fn the_chosen_jb_name_shows_next_to_the_button() {
        let mut a = super::super::tests::app_new_designs();
        a.auto_jb = Some("Jailbreak gulosiado".into());
        let joined = super::super::tests::render(&mut a, 120, 30).join("\n");
        assert!(joined.contains("Auto JB"), "{joined}");
        assert!(joined.contains("Jailbreak gulosiado"), "{joined}");
        // A long name still shows whole: the provider suffix gives way first, never the name.
        a.auto_jb = Some("Jailbreak gulosiado extremo".into());
        let tight = super::super::tests::render(&mut a, 100, 30).join("\n");
        assert!(tight.contains("Jailbreak gulosiado extremo"), "{tight}");
        assert!(tight.contains("Claude Sonnet 4.5"), "{tight}");
        assert!(!tight.contains("Anthropic"), "{tight}");
        // Narrow terminals drop the button (and the name) instead of squeezing the model name.
        let narrow = super::super::tests::render(&mut a, 50, 24).join("\n");
        assert!(!narrow.contains("Jailbreak gulosiado"), "{narrow}");
    }

    #[test]
    fn picks_the_model_match_then_rating() {
        let items = vec![
            item("claude", &["Claude Sonnet 5.5"], 5.0, 10, 900),
            item("ds-good", &["DeepSeek V4.1 Flash"], 4.8, 5, 100),
            item("ds-bad", &["DeepSeek V4.1 Flash"], 1.0, 40, 9000),
            item("ds-exact", &["DeepSeek V4.1 Flash 1214"], 0.0, 0, 0),
        ];
        // Exact model name wins over a same-model entry with a better rating.
        assert_eq!(best_for_model(&items, "DeepSeek V4.1 Flash 1214").map(|x| x.slug.as_str()), Some("ds-exact"));
        // Same match quality: rating beats views.
        assert_eq!(best_for_model(&items, "DeepSeek V4.1 Flash").map(|x| x.slug.as_str()), Some("ds-good"));
        assert_eq!(best_for_model(&items, "Gemini 4").map(|x| x.slug.as_str()), None);
    }
}

// (ai) Design rules (JJ approved the design language on 2026-12-09). Screens build from the kit in
// `resources/js/ui` and the tokens in `resources/design/tokens.json`, so a colour or a control is fixed in one place.
// Outside the kit a screen may not use:
//   1. a raw palette colour (`text-stone-600`), an arbitrary colour, size, radius or shadow (`text-[11px]`,
//      `bg-[#…]`) or a hex colour (layout values such as `grid-cols-[12rem_1fr]` are fine);
//   2. a raw `<button>`, `<input>`, `<textarea>` or `<select>`;
//   3. a corner radius other than `rounded-sm`, `-md`, `-lg`, `-full` or `-none`;
//   4. a text size outside the scale (`text-xs`, `-sm`, `-base`, `-lg`, `-3xl`).
// Every component exported from the kit must also appear on the `/admin/ui` showcase.
//
// The migration finished on 2026-12-09 and its baseline of unmigrated files was deleted, so the rules hold with one
// exception: the home page's larger headline sizes (HOME below). Tailwind's own palette is also switched off in
// tokens.css. Set DESIGN_RULES_REPORT=1 to print findings.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use regex::Regex;

const SCREENS: &str = "resources/js";
const KIT: &str = "resources/js/ui";
const SHOWCASE: &str = "resources/js/pages/domains/design-language/Showcase.tsx";

const PALETTE: &str = "slate|gray|zinc|neutral|stone|red|orange|amber|yellow|lime|green|emerald|teal|cyan|sky|blue|indigo|violet|purple|fuchsia|pink|rose";
const RADII: [&str; 5] = ["rounded-sm", "rounded-md", "rounded-lg", "rounded-full", "rounded-none"];
const SIZES: [&str; 5] = ["text-xs", "text-sm", "text-base", "text-lg", "text-3xl"];
/// (ai) The home page and its pictures may use larger headline sizes (JJ approved the home page's exceptions on
/// 2026-12-12: the larger headlines, the blue key phrase and the `home-band-*` colors and gradients in app.css). Nowhere else.
const HOME: [&str; 2] = ["resources/js/pages/Welcome.tsx", "resources/js/marketing/"];
const HOME_SIZES: [&str; 5] = ["text-xl", "text-2xl", "text-4xl", "text-5xl", "text-6xl"];

struct Rules {
    palette: Regex,
    arbitrary: Regex,
    hex: Regex,
    control: Regex,
    radius: Regex,
    size: Regex,
}

impl Rules {
    fn new() -> Self {
        Self {
            palette: Regex::new(&format!(
                r"\b[a-z-]+-(?:{PALETTE})-\d{{2,3}}(?:/\d+)?\b|\b(?:text|bg|border|ring|fill|stroke)-(?:white|black)\b"
            ))
            .unwrap(),
            arbitrary: Regex::new(r"\b(?:text|bg|border|ring|outline|fill|stroke|shadow|decoration|from|to|via|divide|accent|caret|rounded|leading|tracking|font)-\[[^\]\s]+\]").unwrap(),
            hex: Regex::new(r#"['"\s:(](#(?:[0-9a-fA-F]{6}|[0-9a-fA-F]{3}))(?:['";,)\s]|$)"#).unwrap(),
            control: Regex::new(r"<(?:button|input|textarea|select)\b").unwrap(),
            radius: Regex::new(r"\brounded(?:-[a-z0-9]+)*\b").unwrap(),
            size: Regex::new(r"\btext-(?:xs|sm|base|lg|xl|[2-9]xl)\b").unwrap(),
        }
    }

    fn findings(&self, source: &str) -> Vec<String> {
        let mut found = Vec::new();
        for (n, line) in source.lines().enumerate() {
            let at = |what: &str, hit: &str| format!("{}: {what} `{hit}`", n + 1);
            for m in self.palette.find_iter(line) {
                found.push(at("raw colour", m.as_str()));
            }
            for m in self.arbitrary.find_iter(line) {
                found.push(at("arbitrary value", m.as_str()));
            }
            for c in self.hex.captures_iter(line) {
                found.push(at("hex colour", &c[1]));
            }
            for m in self.radius.find_iter(line) {
                // (ai) One side or corner of an allowed radius is fine: `rounded-l-lg`.
                let sided = m.as_str().split('-').collect::<Vec<_>>();
                let size = if sided.len() == 3 {
                    format!("rounded-{}", sided[2])
                } else {
                    m.as_str().to_string()
                };
                if !RADII.contains(&size.as_str()) {
                    found.push(at("radius", m.as_str()));
                }
            }
            for m in self.size.find_iter(line) {
                if !SIZES.contains(&m.as_str()) {
                    found.push(at("text size", m.as_str()));
                }
            }
        }
        // (ai) Controls can span lines, so they are matched on the whole source. Hidden inputs draw nothing.
        for m in self.control.find_iter(source) {
            let tag = &source[m.start()
                ..source[m.start()..]
                    .find('>')
                    .map_or(source.len(), |end| m.start() + end)];
            if !tag.contains(r#"type="hidden""#) {
                let line = source[..m.start()].matches('\n').count() + 1;
                found.push(format!("{line}: raw control `{}`", m.as_str()));
            }
        }
        found
    }
}

fn screen_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            if path != Path::new(KIT) {
                screen_files(&path, out);
            }
        } else if matches!(path.extension().and_then(|e| e.to_str()), Some("tsx" | "ts")) {
            out.push(path);
        }
    }
}

fn kit_components() -> Vec<String> {
    let index = fs::read_to_string(format!("{KIT}/index.ts")).unwrap();
    let export = Regex::new(r"export \{([^}]*)\}").unwrap();
    export
        .captures_iter(&index)
        .flat_map(|c| c[1].split(',').map(|n| n.trim().to_string()).collect::<Vec<_>>())
        .filter(|name| {
            name.chars().next().is_some_and(|c| c.is_ascii_uppercase()) && name.chars().any(|c| c.is_ascii_lowercase())
        })
        .collect()
}

/// (ai) Everything that breaks a rule today, keyed like the baseline: a file path, or `showcase:<Component>`.
fn violations() -> BTreeMap<String, Vec<String>> {
    let rules = Rules::new();
    let mut files = Vec::new();
    screen_files(Path::new(SCREENS), &mut files);
    let mut out = BTreeMap::new();
    for file in files {
        let name = file.to_string_lossy().replace('\\', "/");
        let mut found = rules.findings(&fs::read_to_string(&file).unwrap());
        if HOME.iter().any(|home| name.starts_with(home)) {
            found.retain(|f| {
                !HOME_SIZES
                    .iter()
                    .any(|size| f.ends_with(&format!("text size `{size}`")))
            });
        }
        if !found.is_empty() {
            out.insert(file.to_string_lossy().replace('\\', "/"), found);
        }
    }
    let showcase = fs::read_to_string(SHOWCASE).unwrap();
    for name in kit_components() {
        if !Regex::new(&format!(r"<{name}\b")).unwrap().is_match(&showcase) {
            out.insert(format!("showcase:{name}"), vec!["not shown on /admin/ui".into()]);
        }
    }
    out
}

#[test]
fn screens_use_the_kit_and_the_tokens() {
    let found = violations();

    if std::env::var("DESIGN_RULES_REPORT").is_ok() {
        let total: usize = found.values().map(Vec::len).sum();
        println!("{total} findings in {} places", found.len());
        for (key, list) in &found {
            println!("{key} ({})", list.len());
            for f in list {
                println!("    {f}");
            }
        }
    }

    let problems: Vec<String> = found
        .iter()
        .map(|(key, list)| {
            format!(
                "{key} breaks the design rules ({} findings), first: {}",
                list.len(),
                list[0]
            )
        })
        .collect();
    assert!(problems.is_empty(), "\n{}\n", problems.join("\n"));
}

#[test]
fn the_rules_catch_what_they_should() {
    let rules = Rules::new();
    let caught = |s: &str| !rules.findings(s).is_empty();

    assert!(caught(r#"<p className="text-stone-600">"#));
    assert!(caught(r#"<p className="hover:bg-amber-50/60">"#));
    assert!(caught(r#"<p className="text-[11px]">"#));
    assert!(caught(r#"style={{ color: '#1e3c70' }}"#));
    assert!(caught(r#"<button onClick={go}>"#));
    assert!(caught(r#"<input type="checkbox" />"#));
    assert!(caught("<input\n    type=\"email\"\n/>"));
    assert!(caught(r#"<div className="rounded-xl">"#));
    assert!(caught(r#"<div className="rounded">"#));
    assert!(caught(r#"<div className="rounded-l-xl">"#));
    assert!(!caught(r#"<div className="rounded-l-lg rounded-tr-md">"#));
    assert!(caught(r#"<h1 className="text-2xl">"#));
    assert!(caught(r#"<p className="text-white">"#));

    assert!(!caught(
        r#"<p className="text-ink-2 bg-surface-muted rounded-md text-sm">"#
    ));
    assert!(!caught(r##"<a href="#block-abc">"##));
    assert!(!caught(r##"<a href="#add-change">"##));
    assert!(!caught(r#"<Button variant="secondary">"#));
    assert!(!caught("<input\n    type=\"hidden\"\n    name=\"x\"\n/>"));
    assert!(!caught(r#"<p className="text-warning-ink border-warning-line">"#));
}

#[test]
fn tokens_css_is_generated_from_tokens_json() {
    let json: serde_json::Value =
        serde_json::from_str(&fs::read_to_string("resources/design/tokens.json").unwrap()).unwrap();
    let css = fs::read_to_string("resources/css/tokens.css").unwrap();
    let mut missing = Vec::new();
    for token in json["color"]["tokens"].as_array().unwrap() {
        for theme in ["light", "dark"] {
            let line = format!(
                "--color-{}: {};",
                token["name"].as_str().unwrap(),
                token["value"][theme].as_str().unwrap()
            );
            if !css.contains(&line) {
                missing.push(line);
            }
        }
    }
    for token in json["radius"]["tokens"].as_array().unwrap() {
        let line = format!(
            "--{}: {};",
            token["name"].as_str().unwrap(),
            token["value"].as_str().unwrap()
        );
        if !css.contains(&line) {
            missing.push(line);
        }
    }
    assert!(
        missing.is_empty(),
        "tokens.css is out of step with tokens.json; run `npm run tokens`. Missing:\n{}",
        missing.join("\n")
    );
}

#[test]
fn emails_use_only_token_colours() {
    let json: serde_json::Value =
        serde_json::from_str(&fs::read_to_string("resources/design/tokens.json").unwrap()).unwrap();
    let tokens: Vec<String> = json["color"]["tokens"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["value"]["light"].as_str().unwrap().to_lowercase())
        .collect();
    let hex = Regex::new(r"#[0-9a-fA-F]{6}\b").unwrap();
    let mut stray = Vec::new();
    for dir in ["resources/views/mail", "resources/views/vendor/laravel/mail"] {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let source = fs::read_to_string(&path).unwrap();
            for m in hex.find_iter(&source) {
                if !tokens.contains(&m.as_str().to_lowercase()) {
                    stray.push(format!("{}: {}", path.display(), m.as_str()));
                }
            }
        }
    }
    assert!(
        stray.is_empty(),
        "email colours must be token values from tokens.json:\n{}",
        stray.join("\n")
    );
}

/// (ai) Accessibility rules from the audit (docs/accessibility-audit.md), checked everywhere, the kit included:
/// `ink-faint` is 2.3:1, too faint for text (A11Y-3), and a new-tab link must say so, which `ExternalLink` does
/// (A11Y-22).
#[test]
fn text_is_never_faint_and_new_tabs_are_announced() {
    let mut files = Vec::new();
    all_files(Path::new(SCREENS), &mut files);
    let faint = Regex::new(r"text-ink-faint\b").unwrap();
    let mut problems = Vec::new();
    for file in files {
        let source = fs::read_to_string(&file).unwrap();
        let name = file.to_string_lossy().replace('\\', "/");
        if faint.is_match(&source) {
            problems.push(format!("{name}: text-ink-faint is decoration only; use text-ink-3"));
        }
        if source.contains(r#"target="_blank""#) && !name.ends_with("ui/ExternalLink.tsx") {
            problems.push(format!("{name}: open new tabs with ExternalLink"));
        }
    }
    assert!(problems.is_empty(), "\n{}\n", problems.join("\n"));
}

fn all_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            all_files(&path, out);
        } else if matches!(path.extension().and_then(|e| e.to_str()), Some("tsx" | "ts")) {
            out.push(path);
        }
    }
}

/// (ai) A button that opens a dialog says so with "…" (JJ, 2026-12-25). Finds each dialog's state in a screen, then the
/// buttons that set it. Openers passed to another component as a callback aren't seen here.
#[test]
fn buttons_that_open_a_dialog_end_in_an_ellipsis() {
    let dialog = Regex::new(
        r"<(?:Modal|ConfirmModal|CopyModal|StartDialog|ImportModal|EngagementNameModal|RenameDialog)\b[^<]*?\b(?:open|naming|term)=\{(\w+)",
    )
    .unwrap();
    let mut files = Vec::new();
    all_files(Path::new(SCREENS), &mut files);

    let mut missing = Vec::new();
    for file in files
        .iter()
        .filter(|file| file.extension().is_some_and(|ext| ext == "tsx"))
    {
        let source = fs::read_to_string(file).unwrap();
        for found in dialog.captures_iter(&source) {
            let mut state = found[1].to_string();
            state[..1].make_ascii_uppercase();
            let opens = Regex::new(&format!(r"\bset{state}\((\w+|\{{|')")).unwrap();
            for tag in ["Button", "TextButton", "MenuItem"] {
                for (at, _) in source.match_indices(&format!("<{tag}")) {
                    let button = &source[at..];
                    let button = &button[..button.find(&format!("</{tag}>")).unwrap_or(0)];
                    let opener = opens
                        .captures_iter(button)
                        .any(|set| !matches!(&set[1], "null" | "false" | "0"));
                    if opener && !button.contains('…') {
                        let line = source[..at].matches('\n').count() + 1;
                        missing.push(format!("{}:{line}", file.display()));
                    }
                }
            }
        }
    }
    missing.sort();
    missing.dedup();

    assert!(missing.is_empty(), "end these labels in “…”:\n{}", missing.join("\n"));
}

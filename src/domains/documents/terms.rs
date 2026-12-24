//! (ai) Defined-term checks over a compiled agreement. A defined term is a quoted phrase that is defined where it
//! appears (`"Purpose" means …`, `"Train" or "Training" means …`, `(the "Effective Date")`) or a Cover Page field's
//! name. Three things are flagged: a term defined but never used, a multi-word term written in lowercase (which
//! reads as ordinary words, not the defined term), and a Title Case phrase used as if defined but defined nowhere.
//! These are warnings, never refusals: legal drafting has good reasons to break each rule now and then.

use std::collections::{BTreeMap, HashSet};
use std::sync::LazyLock;

use regex::Regex;
use serde::Serialize;

use super::blocks::{Block, BlockKind, ResolvedSpan, SectionDto, Span};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TermIssueKind {
    Undefined,
    Lowercase,
    Unused,
    /// (ai) "Section 4" typed as words: it looks like a reference but won't follow if clauses move (ED-8).
    Unlinked,
}

use super::blocks::TYPED_REFERENCE;

/// (ai) Every section number typed as words in the sections' own text (never inside a link), once per section.
fn unlinked(sections: &[SectionDto]) -> Vec<TermIssueDto> {
    let mut issues = Vec::new();
    for section in sections {
        let mut seen = HashSet::new();
        for span in &section.spans {
            let ResolvedSpan::Text { text } = span else {
                continue;
            };
            for found in TYPED_REFERENCE.find_iter(text) {
                let words = found.as_str().to_string();
                if !seen.insert(words.to_lowercase()) {
                    continue;
                }
                let reference = place(section);
                // (ai) Cover Page values are plain text: they can't hold a link, so the advice differs there.
                let message = if section.kind == BlockKind::Field {
                    format!(
                        "\"{words}\"{} is typed as words, not a link. Cover Page fields can't link to a section, so check this number if clauses move.",
                        at(&reference)
                    )
                } else {
                    format!(
                        "\"{words}\"{} is typed as words, so it won't follow if clauses move. Type @ and pick the section to link it.",
                        at(&reference)
                    )
                };
                issues.push(TermIssueDto {
                    kind: TermIssueKind::Unlinked,
                    message,
                    term: words,
                    section_id: section.id.clone(),
                    reference,
                });
            }
        }
    }
    issues
}

/// (ai) One defined-term warning, at the section it is about.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TermIssueDto {
    pub kind: TermIssueKind,
    pub term: String,
    pub section_id: String,
    pub reference: Option<String>,
    pub message: String,
}

/// (ai) A term the agreement defines in its own text, where, and how often it is used besides its definition.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DefinedTermDto {
    pub term: String,
    pub section_id: String,
    pub reference: Option<String>,
    pub uses: usize,
}

static QUOTED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#""([^"\n]{1,80})""#).unwrap());
static URL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"https?://\S+").unwrap());
static TITLE_CASE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b[A-Z][A-Za-z\-]*(?:[ \t]+[A-Z][A-Za-z\-]*)+\b").unwrap());

/// (ai) Parts of every agreement here, named by the app rather than defined in the text.
const BUILT_IN: [&str; 3] = ["Cover Page", "Standard Terms", "Changes"];

/// (ai) Words that mark a proper name (a country, a law, a body) rather than a defined term.
const NAME_WORDS: [&str; 14] = [
    "Act",
    "Commission",
    "Convention",
    "Council",
    "Court",
    "Department",
    "European",
    "Kingdom",
    "Nations",
    "Office",
    "Regulation",
    "States",
    "Union",
    "United",
];

pub fn check(sections: &[SectionDto]) -> Vec<TermIssueDto> {
    let texts: Vec<String> = sections.iter().map(|section| plain_quotes(&section.text)).collect();
    let where_is = |index: usize| (sections[index].id.clone(), place(&sections[index]));

    // (ai) Every definition, in document order; the first one wins where a term is defined twice.
    let mut defined: BTreeMap<String, usize> = BTreeMap::new();
    let mut definitions: BTreeMap<String, usize> = BTreeMap::new();
    for (index, section) in sections.iter().enumerate() {
        if section.kind == BlockKind::Field
            && let Some(name) = &section.heading
        {
            defined.entry(name.clone()).or_insert(index);
            continue;
        }
        for term in definitions_in(&texts[index]) {
            *definitions.entry(term.clone()).or_default() += 1;
            defined.entry(term).or_insert(index);
        }
    }

    let mut issues = Vec::new();
    let everything: String = sections
        .iter()
        .zip(&texts)
        .map(|(section, text)| format!("{}\n{text}\n", section.heading.as_deref().unwrap_or("")))
        .collect();

    for (term, &index) in &defined {
        if sections[index].kind == BlockKind::Field {
            continue;
        }
        let all: Vec<&str> = defined.keys().map(String::as_str).collect();
        let uses = count_uses(term, &everything, &all);
        if uses <= definitions.get(term).copied().unwrap_or(0) {
            let (section_id, reference) = where_is(index);
            issues.push(TermIssueDto {
                kind: TermIssueKind::Unused,
                message: format!("\"{term}\" is defined{} but never used.", at(&reference)),
                term: term.clone(),
                section_id,
                reference,
            });
        }
    }

    for (term, _) in defined.iter().filter(|(term, _)| term.contains(' ')) {
        let lower = term.to_lowercase();
        if lower == *term {
            continue;
        }
        let pattern = Regex::new(&format!(r"\b{}s?\b", regex::escape(&lower))).unwrap();
        for (index, text) in texts.iter().enumerate() {
            // (ai) The clause that defines a term often describes it in plain words first ("each statement of work (a
            // "Statement of Work")"), so it isn't a slip there.
            if index != defined[term] && pattern.is_match(text) {
                let (section_id, reference) = where_is(index);
                issues.push(TermIssueDto {
                    kind: TermIssueKind::Lowercase,
                    message: format!(
                        "{} says \"{lower}\" in lowercase; the defined term is \"{term}\".",
                        reference.as_deref().unwrap_or("This section")
                    ),
                    term: term.clone(),
                    section_id,
                    reference,
                });
            }
        }
    }

    let mut known: HashSet<&str> = defined.keys().map(String::as_str).collect();
    known.extend(BUILT_IN);
    let title = sections
        .iter()
        .find(|section| section.kind == BlockKind::Title)
        .map(|section| section.text.clone())
        .unwrap_or_default();
    // (ai) What the Cover Page says (party names, places, products): names the parties chose, never terms to define.
    let cover_values: Vec<&str> = sections
        .iter()
        .zip(&texts)
        .filter(|(section, _)| section.kind == BlockKind::Field)
        .map(|(_, text)| text.as_str())
        .collect();
    let on_cover = |phrase: &str| cover_values.iter().any(|value| value.contains(phrase));

    // (ai) A Title Case phrase is flagged only when it is used the way a defined term is: after "the", "such", "any"…,
    // or again in another section. A name written once ("Acme Widgets", "Microsoft Azure") is just a name.
    let mut candidates: BTreeMap<String, (usize, usize, bool, HashSet<usize>)> = BTreeMap::new();
    for (index, text) in texts.iter().enumerate() {
        if matches!(
            sections[index].kind,
            BlockKind::Title | BlockKind::Field | BlockKind::Table
        ) {
            continue;
        }
        for (phrase, determined) in title_case_phrases(text) {
            if is_known(&phrase, &known) || is_name(&phrase) || title.contains(&phrase) || on_cover(&phrase) {
                continue;
            }
            let entry = candidates.entry(phrase).or_insert((index, 0, false, HashSet::new()));
            entry.1 += 1;
            entry.2 |= determined;
            entry.3.insert(index);
        }
    }
    let mut undefined: BTreeMap<String, (usize, usize)> = candidates
        .iter()
        .filter(|(_, (_, _, determined, places))| *determined || places.len() > 1)
        .map(|(phrase, (index, count, _, _))| (phrase.clone(), (*index, *count)))
        .collect();
    // (ai) How many sections a phrase appears in, so the message doesn't pin every use on the first (ED-12).
    let spread: BTreeMap<String, usize> = candidates
        .into_iter()
        .map(|(phrase, (_, _, _, places))| (phrase, places.len()))
        .collect();
    // (ai) Single words slip past the Title Case rule (sentences start with capitals), but in text people write
    // themselves, a Change, "the Employee" or "the Company" reads as a defined term. Flag it unless something defines
    // it, a quoted definition or a Cover Page value that names it in parentheses ("Lumen Labs, Inc. (the Company)").
    let mut cover_names: HashSet<String> = HashSet::new();
    for (index, section) in sections.iter().enumerate() {
        if section.kind == BlockKind::Field {
            for found in COVER_NAME.captures_iter(&texts[index]) {
                cover_names.insert(found[1].to_string());
            }
        }
    }
    for (index, text) in texts.iter().enumerate() {
        if sections[index].kind != BlockKind::Change {
            continue;
        }
        for found in THE_WORD.captures_iter(text) {
            let word = &found[1];
            // (ai) The first word of a longer Title Case phrase ("the Service Levels") is that phrase's business.
            let rest = text[found.get(0).unwrap().end()..].trim_start_matches([' ', '\t']);
            if rest.starts_with(|next: char| next.is_uppercase()) {
                continue;
            }
            if known.contains(word)
                || cover_names.contains(word)
                || on_cover(word)
                || is_name(word)
                || title.contains(word)
            {
                continue;
            }
            undefined.entry(word.to_string()).or_insert((index, 0)).1 += 1;
        }
    }
    for (term, (index, count)) in undefined {
        let (section_id, reference) = where_is(index);
        let places = spread.get(&term).copied().unwrap_or(1);
        let times = if count > 1 {
            format!(" ({count} times)")
        } else {
            String::new()
        };
        let place_words = if places > 1 {
            format!(
                "{} and {} other section{}",
                at(&reference),
                places - 1,
                if places == 2 { "" } else { "s" }
            )
        } else {
            at(&reference)
        };
        issues.push(TermIssueDto {
            kind: TermIssueKind::Undefined,
            message: format!(
                "\"{term}\" reads like a defined term{place_words}{times} but isn't defined in this agreement. Define it, or ignore this if it's a name.",
            ),
            term,
            section_id,
            reference,
        });
    }

    issues.extend(unlinked(sections));
    issues.sort_by(|a, b| a.kind.cmp(&b.kind).then_with(|| a.term.cmp(&b.term)));
    issues
}

/// (ai) "the Employee", "the Company": a capitalised word right after "the", the usual way a defined term is used.
static THE_WORD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b[Tt]he ([A-Z][a-z]{2,})\b").unwrap());

/// (ai) A name a Cover Page value gives in parentheses: "(the Company)", "(Employee)", "(\"Discloser\")".
static COVER_NAME: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"\((?:the )?"?([A-Z][A-Za-z]+)"?\)"#).unwrap());

/// (ai) The terms a section defines: quoted phrases followed by "means" (or by another quoted phrase that is, as in
/// `"Train" or "Training" means`), or quoted inside parentheses (`(the "Effective Date")`).
fn definitions_in(text: &str) -> Vec<String> {
    let quoted: Vec<_> = QUOTED.captures_iter(text).collect();
    let mut terms = Vec::new();
    for (position, capture) in quoted.iter().enumerate() {
        let whole = capture.get(0).unwrap();
        let term = capture[1].trim();
        if !term.starts_with(|first: char| first.is_uppercase()) {
            continue;
        }
        let after = text[whole.end()..].trim_start();
        let before = &text[..whole.start()];
        let means = after.starts_with("means");
        let chained = (after.starts_with("or \"") || after.starts_with("and \""))
            && quoted
                .get(position + 1)
                .is_some_and(|next| text[next.get(0).unwrap().end()..].trim_start().starts_with("means"));
        let parenthetical = before.rfind('(') > before.rfind(')');
        if means || chained || parenthetical {
            terms.push(term.to_string());
        }
    }
    terms
}

/// (ai) A term as used: whole words, also as a plural or possessive ("Models", "Model's", "Model(s)",
/// "Activities").
fn use_pattern(term: &str) -> Regex {
    let plural = term
        .strip_suffix('y')
        .map(|stem| format!(r"|\b{}ies\b", regex::escape(stem)))
        .unwrap_or_default();
    // (ai) A plural term used in the singular ("Shoot Days" → "a Shoot Day") is still that term (ED-12).
    let singular = if let Some(stem) = term.strip_suffix("ies") {
        format!(r"|\b{}y(?:'s)?\b", regex::escape(stem))
    } else if let Some(stem) = term.strip_suffix('s').filter(|_| !term.ends_with("ss")) {
        format!(r"|\b{}(?:'s)?\b", regex::escape(stem))
    } else {
        String::new()
    };
    Regex::new(&format!(
        r"\b{}(?:s\b|'s\b|\(s\)|\b){plural}{singular}",
        regex::escape(term)
    ))
    .unwrap()
}

/// (ai) How often a term is used, not counting where it's only part of a longer defined term: "Production" inside
/// "Production Company" is a use of "Production Company" (ED-13).
fn count_uses(term: &str, everything: &str, terms: &[&str]) -> usize {
    let mut text = everything.to_string();
    for longer in terms
        .iter()
        .filter(|other| other.len() > term.len() && use_pattern(term).is_match(other))
    {
        text = use_pattern(longer).replace_all(&text, "\u{0}").into_owned();
    }
    use_pattern(term).find_iter(&text).count()
}

/// (ai) Words before a noun that mark it as a particular thing, the way defined terms are used ("the Order Form",
/// "any Confidential Information").
const DETERMINERS: [&str; 20] = [
    "the", "such", "any", "each", "all", "this", "that", "these", "those", "its", "their", "his", "her", "our", "your",
    "a", "an", "no", "every", "other",
];

/// (ai) Title Case phrases of two words or more, outside quotes and links, each with whether a determiner comes
/// before it. A sentence's first word is capitalised anyway, so it is dropped there ("Each Party" is just "Party";
/// "The Order Form" is "Order Form" after "the").
fn title_case_phrases(text: &str) -> Vec<(String, bool)> {
    let cleared = URL.replace_all(text, |caps: &regex::Captures| " ".repeat(caps[0].len()));
    let cleared = QUOTED.replace_all(&cleared, |caps: &regex::Captures| " ".repeat(caps[0].len()));

    TITLE_CASE
        .find_iter(&cleared)
        .filter_map(|found| {
            let before = cleared[..found.start()].trim_end();
            let starts_sentence =
                before.is_empty() || before.ends_with(['.', ':', ';', '?', '!', '(']) || before.ends_with("\u{2014}");
            if is_name(found.as_str()) {
                return None;
            }
            let mut words: Vec<&str> = found.as_str().split_whitespace().collect();
            let determined = if starts_sentence {
                DETERMINERS.contains(&words.remove(0).to_lowercase().as_str())
            } else {
                before
                    .rsplit(|each: char| !each.is_alphabetic())
                    .next()
                    .is_some_and(|word| DETERMINERS.contains(&word.to_lowercase().as_str()))
            };
            (words.len() >= 2).then(|| (words.join(" "), determined))
        })
        .collect()
}

/// (ai) Whether a Title Case phrase is a defined term (or its plural), or is made only of defined terms one after
/// another, as in "Customer Affiliate" (the Cover Page's Customer, and Affiliate) or "Provider Feedback".
fn is_known(phrase: &str, known: &HashSet<&str>) -> bool {
    let words: Vec<&str> = phrase.split_whitespace().collect();
    // (ai) covered[i]: the first i words split into defined terms.
    let mut covered = vec![false; words.len() + 1];
    covered[0] = true;
    for end in 1..=words.len() {
        covered[end] = (0..end).any(|start| covered[start] && is_term(&words[start..end].join(" "), known));
    }
    covered[words.len()]
}

fn is_term(words: &str, known: &HashSet<&str>) -> bool {
    let singulars = [
        Some(words.to_string()),
        words.strip_suffix('s').map(str::to_string),
        words.strip_suffix("ies").map(|stem| format!("{stem}y")),
        // (ai) "Shoot Day" when the agreement defines "Shoot Days" (ED-12).
        Some(format!("{words}s")),
        words.strip_suffix('y').map(|stem| format!("{stem}ies")),
    ];
    singulars
        .into_iter()
        .flatten()
        .any(|each| known.contains(each.as_str()))
}

/// (ai) Names the checks shouldn't chase: shouting capitals ("AS IS"), credits ("Common Paper …", "Creative
/// Commons …") and proper names of places, laws and bodies.
fn is_name(phrase: &str) -> bool {
    phrase
        .split_whitespace()
        .all(|word| !word.chars().any(char::is_lowercase))
        || phrase.starts_with("Common Paper")
        || phrase.starts_with("Creative Commons")
        || phrase.split_whitespace().any(|word| NAME_WORDS.contains(&word))
}

fn plain_quotes(text: &str) -> String {
    text.replace(['\u{201c}', '\u{201d}'], "\"")
}

fn place(section: &SectionDto) -> Option<String> {
    section.reference.clone().or_else(|| match section.kind {
        BlockKind::Field => section.heading.as_ref().map(|name| format!("Cover Page: {name}")),
        BlockKind::Change => section.label.clone(),
        _ => None,
    })
}

fn at(reference: &Option<String>) -> String {
    reference
        .as_ref()
        .map(|reference| format!(" in {reference}"))
        .unwrap_or_default()
}

/// (ai) The terms defined in the agreement's text (not Cover Page fields, which the terms refer to by name), in
/// order of definition.
pub fn defined(sections: &[SectionDto]) -> Vec<DefinedTermDto> {
    let texts: Vec<String> = sections.iter().map(|section| plain_quotes(&section.text)).collect();
    let everything: String = sections
        .iter()
        .zip(&texts)
        .map(|(section, text)| format!("{}\n{text}\n", section.heading.as_deref().unwrap_or("")))
        .collect();

    let mut seen = HashSet::new();
    let mut terms = Vec::new();
    let every_term: Vec<String> = sections
        .iter()
        .zip(&texts)
        .flat_map(|(section, text)| match (section.kind, &section.heading) {
            (BlockKind::Field, Some(name)) => vec![name.clone()],
            _ => definitions_in(text),
        })
        .collect();
    let every_term: Vec<&str> = every_term.iter().map(String::as_str).collect();
    for (index, section) in sections.iter().enumerate() {
        if section.kind == BlockKind::Field {
            continue;
        }
        for term in definitions_in(&texts[index]) {
            if !seen.insert(term.clone()) {
                continue;
            }
            let definitions = texts
                .iter()
                .map(|text| definitions_in(text).iter().filter(|each| **each == term).count())
                .sum::<usize>();
            terms.push(DefinedTermDto {
                uses: count_uses(&term, &everything, &every_term).saturating_sub(definitions),
                section_id: section.id.clone(),
                reference: place(section),
                term,
            });
        }
    }
    terms
}

/// (ai) Why a term can't be renamed in this agreement.
#[derive(Clone, Debug, PartialEq, thiserror::Error)]
pub enum RenameProblem {
    #[error("\"{0}\" isn't a term this agreement defines, so there is nothing to rename.")]
    NotDefined(String),
    #[error("\"{0}\" is already defined here. Pick a name that isn't in use.")]
    Taken(String),
    #[error("A new name starts with a capital letter and has no quotation marks.")]
    BadName,
}

/// (ai) Checks a rename against the compiled agreement: the term must be defined in its text, and the new name must
/// be a well-formed term that isn't already defined (or a Cover Page field's name).
pub fn check_rename(sections: &[SectionDto], from: &str, to: &str) -> Result<(), RenameProblem> {
    if !to.starts_with(char::is_uppercase) || to.contains(['"', '\u{201c}', '\u{201d}']) || to.contains('\n') {
        return Err(RenameProblem::BadName);
    }
    let defined = defined(sections);
    if !defined.iter().any(|each| each.term == from) {
        return Err(RenameProblem::NotDefined(from.to_string()));
    }
    let field = sections
        .iter()
        .any(|section| section.kind == BlockKind::Field && section.heading.as_deref() == Some(to));
    if field || defined.iter().any(|each| each.term == to) {
        return Err(RenameProblem::Taken(to.to_string()));
    }
    Ok(())
}

/// (ai) The tree with a defined term renamed everywhere it is used as that term: its definition, headings and text,
/// keeping plurals and possessives ("Models" becomes "Systems", "Activity's" becomes "Event's"). Lowercase words
/// are left alone: they aren't the term. Returns the new tree and how many places changed.
pub fn rename(blocks: &[Block], from: &str, to: &str) -> (Vec<Block>, usize) {
    let pattern = use_pattern(from);
    let mut count = 0;
    let rewrite = |text: &str, count: &mut usize| -> String {
        pattern
            .replace_all(text, |found: &regex::Captures| {
                *count += 1;
                let matched = &found[0];
                match matched.strip_prefix(from) {
                    Some("s") | Some("(s)") if matched.ends_with("(s)") => format!("{to}(s)"),
                    Some("s") => plural(to),
                    Some(rest) => format!("{to}{rest}"),
                    // (ai) The singular of a plural term ("a Shoot Day" for "Shoot Days") becomes the new singular.
                    None => match singular_of(from)
                        .and_then(|stem| matched.strip_prefix(stem.as_str()).map(str::to_string))
                    {
                        Some(rest) => format!("{}{rest}", singular_of(to).unwrap_or_else(|| to.to_string())),
                        None => plural(to),
                    },
                }
            })
            .into_owned()
    };

    fn walk(blocks: &[Block], rewrite: &dyn Fn(&str, &mut usize) -> String, count: &mut usize) -> Vec<Block> {
        blocks
            .iter()
            .map(|block| Block {
                heading: block.heading.as_deref().map(|heading| rewrite(heading, count)),
                content: block
                    .content
                    .iter()
                    .map(|span| match span {
                        Span::Text { text } => Span::Text {
                            text: rewrite(text, count),
                        },
                        other => other.clone(),
                    })
                    .collect(),
                children: walk(&block.children, rewrite, count),
                ..block.clone()
            })
            .collect()
    }

    let renamed = walk(blocks, &rewrite, &mut count);
    (renamed, count)
}

fn plural(term: &str) -> String {
    match term.strip_suffix('y') {
        Some(stem) if !stem.ends_with(['a', 'e', 'i', 'o', 'u']) => format!("{stem}ies"),
        _ => format!("{term}s"),
    }
}

/// (ai) "Shoot Day" for "Shoot Days", "Party" for "Parties"; None for a term that isn't plural.
fn singular_of(term: &str) -> Option<String> {
    if let Some(stem) = term.strip_suffix("ies") {
        return Some(format!("{stem}y"));
    }
    term.strip_suffix('s')
        .filter(|_| !term.ends_with("ss"))
        .map(str::to_string)
}

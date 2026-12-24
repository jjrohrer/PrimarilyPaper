use laravel::prelude::ToSpan;
use laravel::str::Uuid;
use laravel::time::Dates;

use super::blocks::{self, Block, BlockKind, SectionDto};
use super::changes;
use super::models::{Document, EditorPresence, WorkingCopy};
use super::terms;
use super::{
    ComparisonDto, DocumentSummaryDto, DocumentViewDto, EditingDto, EditorDto, ElsewhereDto, PendingDto,
    PublicationDto, PublicationsDto, RedlineDto, SectionRevisionDto, SourceComparisonDto, redline, versionable,
};
use crate::domains::versioning::{self, PublishedDto, VersionDto, VersionStatus};
use crate::models::User;

/// (ai) The team's agreements, newest first, without archived ones.
pub async fn list_for_team(team_id: Uuid) -> laravel::Result<Vec<DocumentSummaryDto>> {
    summaries(
        Document::query()
            .filter(Document::team_id.eq(team_id))
            .filter(Document::archived_at.is_null())
            .order_by(Document::created_at.desc())
            .get()
            .await?,
    )
    .await
}

/// (ai) The team's archived agreements, most recently archived first.
pub async fn archived_for_team(team_id: Uuid) -> laravel::Result<Vec<DocumentSummaryDto>> {
    summaries(
        Document::query()
            .filter(Document::team_id.eq(team_id))
            .filter(!Document::archived_at.is_null())
            .order_by(Document::archived_at.desc())
            .get()
            .await?,
    )
    .await
}

async fn summaries(documents: Vec<Document>) -> laravel::Result<Vec<DocumentSummaryDto>> {
    let mut summaries = Vec::with_capacity(documents.len());
    for document in documents {
        let Some(version) = versioning::status::latest(versionable(document.id)).await? else {
            continue;
        };
        let published = versioning::status::latest_published(versionable(document.id)).await?;
        let copied_from = match (document.source_document_id, document.source_version_id) {
            (Some(source), Some(version)) => {
                match (Document::find(source).await?, versioning::status::find(version).await?) {
                    (Some(source), Some(version)) => Some(format!("{} {}", source.title, short(&version.number))),
                    _ => None,
                }
            }
            _ => None,
        };
        summaries.push(DocumentSummaryDto {
            id: document.id,
            team_id: document.team_id,
            kind: document.kind,
            title: document.title,
            version: version.number,
            content_hash: version.content_hash,
            published: published.map(|version| short(&version.number)),
            engagement_id: document.engagement_id,
            copied_from,
        });
    }

    Ok(summaries)
}

/// (ai) The newest version of one of the team's documents; None when it is missing or another team's.
pub async fn current_in_team(team_id: Uuid, id: Uuid) -> laravel::Result<Option<DocumentViewDto>> {
    let document = Document::query()
        .filter(Document::id.eq(id))
        .filter(Document::team_id.eq(team_id))
        .first()
        .await?;

    match document {
        Some(document) => view_of_latest(document).await,
        None => Ok(None),
    }
}

pub(super) async fn view_of_latest(document: Document) -> laravel::Result<Option<DocumentViewDto>> {
    match versioning::status::latest(versionable(document.id)).await? {
        Some(version) => Ok(Some(view(document, version)?)),
        None => Ok(None),
    }
}

pub(super) fn view(document: Document, version: VersionDto) -> laravel::Result<DocumentViewDto> {
    let blocks: Vec<Block> = serde_json::from_value(version.snapshot)?;
    let compiled = blocks::compile(&blocks)?;

    if compiled.content_hash != version.content_hash {
        return Err(laravel::Error::msg(
            "(ai) stored version no longer compiles to its recorded hash",
        ));
    }

    // (ai) A version is titled by its own text's title line: an unpublished rename mustn't relabel a published or
    // signed version (it once put the new name into a signature on text with the old one).
    let own_title = blocks::parts(&compiled.canonical_text).title;
    let mut sections = compiled.sections;
    if document.standard.is_some() {
        blocks::recognise_typed_references(&mut sections);
    }
    Ok(DocumentViewDto {
        id: document.id,
        team_id: document.team_id,
        kind: document.kind,
        title: if own_title.is_empty() {
            document.title
        } else {
            own_title
        },
        version_id: version.id,
        version: version.number,
        status: version.status,
        sections,
        canonical_text: compiled.canonical_text,
        content_hash: compiled.content_hash,
        standard: document.standard,
    })
}

/// (ai) The newest published version of one of the team's documents, as it reads; None when it is missing, another
/// team's, or nothing is published yet. This is what gets sent for signature.
pub async fn published_in_team(team_id: Uuid, id: Uuid) -> laravel::Result<Option<DocumentViewDto>> {
    let Some(document) = Document::query()
        .filter(Document::id.eq(id))
        .filter(Document::team_id.eq(team_id))
        .first()
        .await?
    else {
        return Ok(None);
    };

    match versioning::status::latest_published(versionable(document.id)).await? {
        Some(version) => Ok(Some(view(document, version)?)),
        None => Ok(None),
    }
}

/// (ai) A document as it read at one of its versions (a signed or out-for-signature version); None when the version
/// isn't this document's. Refuses, like every view, if the stored version no longer compiles to its hash.
pub async fn view_at(id: Uuid, version_id: Uuid) -> laravel::Result<Option<DocumentViewDto>> {
    let (Some(document), Some(version)) = (Document::find(id).await?, version_of(id, version_id).await?) else {
        return Ok(None);
    };

    Ok(Some(view(document, version)?))
}

/// (ai) The block tree saved in one version, for editing and for applying suggested edits.
pub async fn blocks_at(version_id: Uuid) -> laravel::Result<Option<Vec<Block>>> {
    match versioning::status::find(version_id).await? {
        Some(version) => Ok(Some(serde_json::from_value(version.snapshot)?)),
        None => Ok(None),
    }
}

/// (ai) One of the team's agreements against the agreement it was copied from. None when it isn't a copy, or isn't
/// the team's.
pub async fn source_comparison(team_id: Uuid, id: Uuid) -> laravel::Result<Option<SourceComparisonDto>> {
    let Some(pair) = with_source(team_id, id).await? else {
        return Ok(None);
    };

    Ok(Some(SourceComparisonDto {
        source_id: pair.source.id,
        source_title: pair.source.title,
        source_version: short(&pair.copied.number),
        version: pair.latest.number.clone(),
        changes: changes::between(&blocks_of(Some(&pair.copied))?, &blocks_of(Some(&pair.latest))?),
    }))
}

/// (ai) The same comparison as the whole agreement marked up.
pub async fn source_redline(team_id: Uuid, id: Uuid) -> laravel::Result<Option<RedlineDto>> {
    let Some(pair) = with_source(team_id, id).await? else {
        return Ok(None);
    };

    Ok(Some(RedlineDto {
        title: pair.document.title,
        version: short(&pair.latest.number),
        published: pair.latest.status == VersionStatus::Published,
        at: pair.latest.created_at,
        source_title: pair.source.title,
        source_version: short(&pair.copied.number),
        sections: redline::between(&blocks_of(Some(&pair.copied))?, &blocks_of(Some(&pair.latest))?),
    }))
}

struct WithSource {
    document: Document,
    latest: VersionDto,
    source: Document,
    copied: VersionDto,
}

async fn with_source(team_id: Uuid, id: Uuid) -> laravel::Result<Option<WithSource>> {
    let Some(document) = Document::query()
        .filter(Document::id.eq(id))
        .filter(Document::team_id.eq(team_id))
        .first()
        .await?
    else {
        return Ok(None);
    };
    let (Some(source_id), Some(source_version)) = (document.source_document_id, document.source_version_id) else {
        return Ok(None);
    };
    let Some(source) = Document::find(source_id).await? else {
        return Ok(None);
    };
    let Some(copied) = versioning::status::find(source_version).await? else {
        return Ok(None);
    };
    let Some(latest) = versioning::status::latest(versionable(document.id)).await? else {
        return Ok(None);
    };

    Ok(Some(WithSource {
        document,
        latest,
        source,
        copied,
    }))
}

/// (ai) Which team owns a document, so a page can check membership before showing it.
pub async fn team_of_document(id: Uuid) -> laravel::Result<Option<Uuid>> {
    Ok(Document::find(id).await?.and_then(|document| document.team_id))
}

/// (ai) The team a document belongs to and the engagement it's filed in.
pub async fn placement(id: Uuid) -> laravel::Result<Option<(Option<Uuid>, Option<Uuid>)>> {
    Ok(Document::find(id)
        .await?
        .map(|document| (document.team_id, document.engagement_id)))
}

/// (ai) The publishing page for one of the team's documents: pending drafts and every published version.
pub async fn publications(team_id: Uuid, id: Uuid, compare: Option<&str>) -> laravel::Result<Option<PublicationsDto>> {
    let Some(document) = Document::query()
        .filter(Document::id.eq(id))
        .filter(Document::team_id.eq(team_id))
        .first()
        .await?
    else {
        return Ok(None);
    };
    let thing = versionable(document.id);

    let mut published = Vec::new();
    let mut snapshots = Vec::new();
    for entry in versioning::status::published_history(thing).await? {
        snapshots.push((short(&entry.version.number), blocks_of(Some(&entry.version))?));
        published.push(publication(entry).await?);
    }
    let comparison = comparison(&snapshots, compare);

    let (drafts, changed) = versioning::status::unpublished(thing).await?;
    let latest = versioning::status::latest(thing).await?;
    let pending = match &latest {
        Some(latest) if drafts > 0 && changed => {
            let previous = versioning::status::latest_published(thing).await?;
            Some(PendingDto {
                drafts,
                since: previous.as_ref().map(|version| short(&version.number)),
                latest_draft: latest.number.clone(),
                changes: changes::between(&blocks_of(previous.as_ref())?, &blocks_of(Some(latest))?),
            })
        }
        _ => None,
    };

    Ok(Some(PublicationsDto {
        id: document.id,
        title: document.title,
        pending,
        published,
        comparison,
        current_version_id: latest.as_ref().map(|version| version.id),
        current_content_hash: latest.map(|version| version.content_hash),
    }))
}

/// (ai) The newest published version against `compare` ("1.0"), or by default against the last major version (x.0)
/// when that is at least two versions back; `snapshots` is newest first.
fn comparison(snapshots: &[(String, Vec<Block>)], compare: Option<&str>) -> Option<ComparisonDto> {
    let (newest, newest_blocks) = snapshots.first()?;
    let base = match compare {
        Some(number) => snapshots
            .iter()
            .skip(1)
            .position(|(each, _)| each == number)
            .map(|at| at + 1)?,
        None => {
            let at = snapshots.iter().skip(1).position(|(each, _)| each.ends_with(".0"))? + 1;
            if at < 2 {
                return None;
            }
            at
        }
    };
    let (from, from_blocks) = &snapshots[base];
    Some(ComparisonDto {
        from: from.clone(),
        to: newest.clone(),
        changes: changes::between(from_blocks, newest_blocks),
    })
}

pub(super) async fn publication(entry: PublishedDto) -> laravel::Result<PublicationDto> {
    let published_by = match entry.published_by {
        Some(id) => User::find(id).await?.map(|user| user.name),
        None => None,
    };

    Ok(PublicationDto {
        version_id: entry.version.id,
        changes: changes::between(&blocks_of(entry.previous.as_ref())?, &blocks_of(Some(&entry.version))?),
        major: short(&entry.version.number).ends_with(".0"),
        number: short(&entry.version.number),
        previous: entry.previous.as_ref().map(|version| short(&version.number)),
        collapses_from: entry.collapses_from,
        collapses_to: entry.collapses_to,
        collapsed_count: entry.collapsed_count,
        published_by,
        published_at: entry.version.created_at,
        note: entry.version.note,
        content_hash: entry.version.content_hash,
    })
}

/// (ai) The notes on the versions published after `older`, up to and including `newer`, oldest first: the
/// publisher's reasons, beside the redline of the same span.
pub async fn version_notes_between(
    document_id: Uuid,
    older: Uuid,
    newer: Uuid,
) -> laravel::Result<Vec<super::VersionNoteDto>> {
    let history = versioning::status::published_history(versionable(document_id)).await?;
    let at = |id: Uuid| history.iter().position(|entry| entry.version.id == id);
    let (Some(newest), Some(oldest)) = (at(newer), at(older)) else {
        return Ok(Vec::new());
    };
    // (ai) History is newest first, so the span is newest..oldest, excluding the version they already saw.
    Ok(history[newest..oldest]
        .iter()
        .rev()
        .filter_map(|entry| {
            entry.version.note.clone().map(|note| super::VersionNoteDto {
                version: short(&entry.version.number),
                note,
            })
        })
        .collect())
}

fn blocks_of(version: Option<&VersionDto>) -> laravel::Result<Vec<Block>> {
    match version {
        Some(version) => Ok(serde_json::from_value(version.snapshot.clone())?),
        None => Ok(Vec::new()),
    }
}

/// (ai) The newest published version's top-level blocks, which is all `changes::keep_published` needs to put back
/// a published Change a draft dropped. None before anything is published.
pub async fn published_top_level(id: Uuid) -> laravel::Result<Option<Vec<Block>>> {
    let Some(published) = versioning::status::latest_published(versionable(id)).await? else {
        return Ok(None);
    };
    let mut tree: Vec<Block> = serde_json::from_value(published.snapshot)?;
    for block in &mut tree {
        block.children.clear();
    }
    Ok(Some(tree))
}

/// (ai) Published versions read as "1.0", "1.1", "2.0"; drafts keep all three parts.
fn short(number: &str) -> String {
    number.strip_suffix(".0").unwrap_or(number).to_string()
}

/// (ai) What the editor opens with: the newest draft's block tree and the version it is, so a save can say what it
/// started from. None when the document is missing or another team's.
pub async fn editor(team_id: Uuid, id: Uuid) -> laravel::Result<Option<EditorDto>> {
    let Some(view) = current_in_team(team_id, id).await? else {
        return Ok(None);
    };
    let blocks = blocks_at(view.version_id).await?.unwrap_or_default();
    let published = versioning::status::latest_published(versionable(id)).await?;
    let published_changes = match &published {
        Some(version) => serde_json::from_value::<Vec<Block>>(version.snapshot.clone())?
            .into_iter()
            .filter(|block| block.kind == BlockKind::Change)
            .map(|block| block.id)
            .collect(),
        None => Vec::new(),
    };
    let term_issues = term_issues(&view.sections, view.standard.is_some());
    let defined_terms = terms::defined(&view.sections);

    Ok(Some(EditorDto {
        id: view.id,
        title: view.title,
        version_id: view.version_id,
        version: view.version,
        content_hash: view.content_hash,
        published: published.map(|version| short(&version.number)),
        published_changes,
        blocks,
        sections: view.sections,
        standard: view.standard,
        term_issues,
        defined_terms,
    }))
}

/// (ai) Defined-term warnings for the editor. On standard terms only the parts people write (Cover Page and
/// Changes) are theirs to fix, so warnings about the locked text itself are left out.
pub fn term_issues(sections: &[SectionDto], on_standard: bool) -> Vec<terms::TermIssueDto> {
    terms::check(sections)
        .into_iter()
        // (ai) On standard terms a typed "Section 5" that exists is already a reference (the sections never move), so
        // only a number the standard doesn't have is still flagged, as that (ED-19).
        .map(|mut issue| {
            if on_standard && issue.kind == terms::TermIssueKind::Unlinked {
                issue.message = format!(
                    "\"{}\" doesn't match a section of the standard terms. Check the number.",
                    issue.term
                );
            }
            issue
        })
        .filter(|issue| {
            !on_standard
                || sections
                    .iter()
                    .find(|section| section.id == issue.section_id)
                    .is_some_and(|section| matches!(section.kind, BlockKind::Field | BlockKind::Change))
        })
        .collect()
}

/// (ai) One of this document's versions, or None when the id belongs to something else.
pub async fn version_of(document_id: Uuid, version_id: Uuid) -> laravel::Result<Option<VersionDto>> {
    Ok(versioning::status::all(versionable(document_id))
        .await?
        .into_iter()
        .find(|version| version.id == version_id))
}

/// (ai) Every version that changed one section, newest first: who, when, what (with a word diff), and the section's
/// content at that version so it can be restored. Built by comparing each version with the one before it.
/// (ai) Saves further apart than this start a new entry in a section's history.
const SITTING_GAP_SECONDS: i64 = 10 * 60;

/// (ai) Deliberate actions keep their own entry rather than joining a run of typing.
const STANDALONE: [&str; 4] = ["Restored", "Renamed", "Recovered", "Accepted"];

/// (ai) A section's history, newest first. One person's run of saves (each within ten minutes of the last) is one
/// entry showing the run's net change ("JJ · 4 saves"), not one entry per save; published versions and changes an AI
/// proposed stand alone.
pub async fn section_history(
    team_id: Uuid,
    id: Uuid,
    section: &str,
) -> laravel::Result<Option<Vec<SectionRevisionDto>>> {
    if team_of_document(id).await? != Some(team_id) {
        return Ok(None);
    }
    let mut names: std::collections::HashMap<i64, String> = std::collections::HashMap::new();
    let mut previous: Vec<Block> = Vec::new();
    let mut history: Vec<SectionRevisionDto> = Vec::new();
    // (ai) The open run: whose it is, its last save, the text from before it began, and whether it has an entry yet.
    struct Run {
        author: i64,
        last: laravel::time::Timestamp,
        before: Vec<Block>,
        started: laravel::time::Timestamp,
        entry: bool,
    }
    let mut run: Option<Run> = None;

    for (index, version) in versioning::status::all(versionable(id)).await?.into_iter().enumerate() {
        let current: Vec<Block> = serde_json::from_value(version.snapshot.clone())?;
        let published = version.status == versioning::VersionStatus::Published;
        // (ai) The first version (created, or started from a template) is its own entry too.
        let deliberate = index == 0
            || version
                .summary
                .as_deref()
                .is_some_and(|summary| STANDALONE.iter().any(|word| summary.starts_with(word)));
        let solo = published || version.proposed_by.is_some() || deliberate;
        let continues = match (&run, version.author_id) {
            (Some(open), Some(by)) => {
                !solo
                    && open.author == by
                    && version.created_at.diff_in_seconds(&open.last).abs() <= SITTING_GAP_SECONDS
            }
            _ => false,
        };
        if !continues {
            run = match version.author_id {
                Some(by) if !solo => Some(Run {
                    author: by,
                    last: version.created_at,
                    before: previous.clone(),
                    started: version.created_at,
                    entry: false,
                }),
                _ => None,
            };
        }
        let from = match &run {
            Some(open) if !solo => &open.before,
            _ => &previous,
        };
        let touched: Vec<_> = changes::between(from, &current)
            .into_iter()
            .filter(|change| change.section_id == section)
            .collect();
        let saves = match &run {
            Some(open) if continues => history.last().filter(|_| open.entry).map_or(1, |entry| entry.saves + 1),
            _ => usize::from(!published),
        };

        // (ai) A run's entry is replaced as the run goes on; typed and then undone within it, it disappears.
        if let Some(open) = run.as_mut().filter(|open| open.entry && continues) {
            history.pop();
            open.entry = false;
        }
        if !touched.is_empty() || (published && super::edits::find(&current, section).is_some()) {
            let author = match version.author_id {
                Some(user) => match names.get(&user) {
                    Some(name) => Some(name.clone()),
                    None => {
                        let name = User::find(user).await?.map(|found| found.name);
                        if let Some(name) = &name {
                            names.insert(user, name.clone());
                        }
                        name
                    }
                },
                None => None,
            };
            let block = super::edits::find(&current, section);
            let numbering = blocks::compile(&current).ok();
            history.push(SectionRevisionDto {
                version_id: version.id,
                number: if published {
                    short(&version.number)
                } else {
                    version.number.clone()
                },
                published,
                author,
                summary: if saves > 1 {
                    Some(format!("{saves} saves"))
                } else {
                    version.summary.clone()
                },
                proposed_by: version.proposed_by.clone(),
                at: version.created_at,
                kinds: touched.iter().map(|change| change.kind).collect(),
                words: touched.iter().flat_map(|change| change.words.clone()).collect(),
                content: block.map(|block| block.content.clone()),
                heading: block.and_then(|block| block.heading.clone()),
                started_at: run
                    .as_ref()
                    .filter(|_| !solo)
                    .map_or(version.created_at, |open| open.started),
                saves,
                reference: numbering
                    .as_ref()
                    .and_then(|compiled| compiled.find(section))
                    .and_then(|found| found.reference.clone()),
            });
            if let Some(open) = run.as_mut().filter(|_| !solo) {
                open.entry = true;
            }
        }
        if let Some(open) = run.as_mut() {
            open.last = version.created_at;
        }
        previous = current;
    }
    history.reverse();

    Ok(Some(history))
}

/// (ai) The standard an agreement started on and the fingerprint to lock, for agreements made before the lock
/// existed: (name, fingerprint) when its first version says "Started from the <standard> (<licence>)" and its
/// standard terms are still exactly as they started. None for agreements written from scratch, and for ones whose
/// terms were edited before the lock, so altered text is never locked in as the standard.
pub fn standard_to_lock(first_summary: &str, first: &[Block], latest: &[Block]) -> Option<(String, String)> {
    let (name, _licence) = first_summary.strip_prefix("Started from the ")?.rsplit_once(" (")?;
    let fingerprint = blocks::standard_fingerprint(first);

    (fingerprint == blocks::standard_fingerprint(latest)).then(|| (name.to_string(), fingerprint))
}

/// (ai) Every published version of an agreement whose canonical text hashes to `hash`: (agreement id, title,
/// version number, version id, when it was published). Anyone holding the text can compute the hash, so this
/// confirms what they hold; it never returns the text itself.
/// (ai) Published versions of any agreement whose title line is this one, newest first, as (document id, version
/// number, version id, canonical text).
pub async fn published_titled(title: &str) -> laravel::Result<Vec<(Uuid, String, Uuid, String)>> {
    published_starting(&format!("# {title}\n")).await
}

/// (ai) Published versions of any agreement whose text starts with `start`, newest first, as in `published_titled`.
pub async fn published_starting(start: &str) -> laravel::Result<Vec<(Uuid, String, Uuid, String)>> {
    Ok(versioning::status::published_starting(super::VERSIONABLE_ALIAS, start)
        .await?
        .into_iter()
        .map(|(id, version)| (id, short(&version.number), version.id, version.canonical_text))
        .collect())
}

pub async fn published_with_hash(
    hash: &str,
) -> laravel::Result<Vec<(Uuid, String, String, Uuid, laravel::time::Timestamp)>> {
    let mut found = Vec::new();
    for (id, version) in versioning::status::published_with_hash(super::VERSIONABLE_ALIAS, hash).await? {
        if let Some(document) = Document::find(id).await? {
            // (ai) Titled as that version's own text is, like every view of a version.
            let own = blocks::parts(&version.canonical_text).title;
            found.push((
                id,
                if own.is_empty() { document.title } else { own },
                short(&version.number),
                version.id,
                version.created_at,
            ));
        }
    }
    Ok(found)
}

/// (ai) Someone's uncommitted typing in this document, if any was kept, described against the current draft.
pub async fn working_copy(team_id: Uuid, id: Uuid, user: &User) -> laravel::Result<Option<super::WorkingCopyDto>> {
    let Some(view) = current_in_team(team_id, id).await? else {
        return Ok(None);
    };
    let Some(kept) = WorkingCopy::query()
        .filter(WorkingCopy::document_id.eq(id))
        .filter(WorkingCopy::user_id.eq(user.id))
        .first()
        .await?
    else {
        return Ok(None);
    };
    let section = view.sections.iter().find(|section| section.id == kept.block_id);
    let reference = section
        .and_then(|section| {
            section.reference.clone().or_else(|| match section.kind {
                BlockKind::Field => section.heading.as_ref().map(|name| format!("Cover Page: {name}")),
                _ => section.label.clone().or_else(|| section.heading.clone()),
            })
        })
        // (ai) An unnumbered paragraph: by its first words.
        .or_else(|| {
            section.map(|section| {
                let words: Vec<&str> = section.text.split_whitespace().take(5).collect();
                format!("the paragraph beginning \"{}…\"", words.join(" "))
            })
        })
        .unwrap_or_else(|| "a section".to_string());
    let edit = kept.edit.0;
    let mut text = match (&edit.has_heading, &edit.heading) {
        (true, Some(heading)) => format!("{} ", blocks::titled(heading)),
        _ => String::new(),
    };
    for span in &edit.content {
        match span {
            blocks::Span::Text { text: words } => text.push_str(words),
            blocks::Span::Ref { target } => {
                let cited = view
                    .sections
                    .iter()
                    .find(|section| &section.id == target)
                    .and_then(|section| section.reference.clone().or_else(|| section.label.clone()))
                    .unwrap_or_else(|| "a removed section".to_string());
                text.push_str(&cited);
            }
        }
    }

    Ok(Some(super::WorkingCopyDto {
        block_id: kept.block_id,
        reference,
        base_version_id: kept.base_version_id,
        edit,
        text,
        saved_at: kept.updated_at,
    }))
}

/// (ai) An editor tab not heard from for this long is taken as closed. Tabs report every few seconds.
pub(super) const PRESENT_SECONDS: i32 = 30;

/// (ai) The other editor tabs open on this document right now, first come first.
pub async fn others_editing(id: Uuid, user: &User, tab: Uuid) -> laravel::Result<Vec<EditingDto>> {
    let here = EditorPresence::query()
        .filter(EditorPresence::document_id.eq(id))
        .filter(EditorPresence::updated_at.gt(laravel::now().minus(PRESENT_SECONDS.seconds())))
        .order_by(EditorPresence::created_at.asc())
        .get()
        .await?;
    let mut people = Vec::new();

    for each in here {
        let you = each.user_id == user.id;
        if you && each.tab == tab {
            continue;
        }
        if let Some(person) = User::find(each.user_id).await? {
            people.push(EditingDto {
                tab: each.tab,
                name: person.name,
                you,
                block_id: each.block_id,
            });
        }
    }

    Ok(people)
}

/// (ai) What was saved to this document after `base`, and by whom. None when `base` is still the newest version (or
/// isn't one of this document's).
pub async fn changed_since(id: Uuid, user: &User, base: Uuid) -> laravel::Result<Option<ElsewhereDto>> {
    let latest = versioning::status::latest(versionable(id)).await?;
    if latest.is_none_or(|latest| latest.id == base) {
        return Ok(None);
    }
    let versions = versioning::status::all(versionable(id)).await?;
    let Some(at) = versions.iter().position(|version| version.id == base) else {
        return Ok(None);
    };
    let (Some(from), Some(latest)) = (versions.get(at), versions.last()) else {
        return Ok(None);
    };
    let mut names = Vec::new();
    let mut you = false;
    for version in &versions[at + 1..] {
        match version.author_id {
            Some(author) if author == user.id => you = true,
            Some(author) => {
                if let Some(person) = User::find(author).await?
                    && !names.contains(&person.name)
                {
                    names.push(person.name);
                }
            }
            None => {}
        }
    }
    let (before, after) = (blocks_of(Some(from))?, blocks_of(Some(latest))?);

    Ok(Some(ElsewhereDto {
        version_id: latest.id,
        names,
        you,
        same: before == after,
        changes: changes::between(&before, &after),
    }))
}

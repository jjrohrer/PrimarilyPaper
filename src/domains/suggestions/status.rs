use laravel::str::Uuid;

use super::models::{ClusterComment, Suggestion, SuggestionCluster};
use super::{ClusterViewDto, SuggestionStatus, SuggestionViewDto};
use crate::domains::documents::blocks::{self, Block, BlockKind, CompiledDto, Effect};
use crate::domains::documents::edits::{self, Edit};
use crate::domains::documents::{self, DocumentViewDto};
use crate::domains::documents::{diff, terms};
use crate::domains::versioning;

/// (ai) Every cluster on one of the team's agreements, newest first. Open suggestions are shown against the
/// agreement as it reads now (with a conflict when they no longer apply); decided ones against the version they
/// were written for, so the record of what was proposed never changes.
pub async fn for_document(
    team_id: Uuid,
    document_id: Uuid,
) -> laravel::Result<Option<(DocumentViewDto, Vec<ClusterViewDto>)>> {
    let Some(current) = documents::status::current_in_team(team_id, document_id).await? else {
        return Ok(None);
    };
    let current_blocks = documents::status::blocks_at(current.version_id)
        .await?
        .unwrap_or_default();

    let all = on_document(document_id).await?;
    // (ai) Every open proposal by who made it and what it's about, so clashing ones can name each other.
    let open: Vec<(Uuid, String, String)> = all
        .iter()
        .flat_map(|(cluster, suggestions)| {
            suggestions
                .iter()
                .filter(|suggestion| suggestion.status == SuggestionStatus::Open)
                .map(|suggestion| {
                    (
                        suggestion.id,
                        cluster.reviewer.clone(),
                        super::clash_key(&suggestion.edit.0).to_string(),
                    )
                })
        })
        .collect();
    let competing = |suggestion: &Suggestion| -> Vec<String> {
        if suggestion.status != SuggestionStatus::Open {
            return Vec::new();
        }
        let key = super::clash_key(&suggestion.edit.0);
        let mut names: Vec<String> = open
            .iter()
            .filter(|(id, _, other)| *id != suggestion.id && other == key)
            .map(|(_, reviewer, _)| reviewer.clone())
            .collect();
        names.dedup();
        names
    };

    let mut views = Vec::new();
    for (cluster, suggestions) in all.into_iter().rev() {
        let base_blocks = documents::status::blocks_at(cluster.base_version_id)
            .await?
            .unwrap_or_default();
        let base_version = versioning::status::find(cluster.base_version_id)
            .await?
            .map(|version| version.number)
            .unwrap_or_default();

        let suggestions: Vec<SuggestionViewDto> = suggestions
            .into_iter()
            .map(|suggestion| {
                let open = suggestion.status == SuggestionStatus::Open;
                let changed_since = open
                    && cluster.base_version_id != current.version_id
                    && edits::find(&base_blocks, suggestion.edit.0.section_id())
                        != edits::find(&current_blocks, suggestion.edit.0.section_id());
                let against = if open { &current_blocks } else { &base_blocks };
                let competing = competing(&suggestion);
                SuggestionViewDto {
                    competing,
                    ..view(suggestion, against, changed_since)
                }
            })
            .collect();

        let comments = ClusterComment::query()
            .filter(ClusterComment::suggestion_cluster_id.eq(cluster.id))
            .order_by(ClusterComment::created_at.asc())
            .get()
            .await?
            .into_iter()
            .map(ClusterComment::into_dto)
            .collect();

        views.push(ClusterViewDto {
            id: cluster.id,
            reviewer: cluster.reviewer,
            client: cluster.client,
            summary: cluster.summary,
            base_version,
            created_at: cluster.created_at,
            open_count: suggestions
                .iter()
                .filter(|suggestion| suggestion.status == SuggestionStatus::Open)
                .count(),
            suggestions,
            comments,
        });
    }

    Ok(Some((current, views)))
}

/// (ai) Ids of the open suggestions in one cluster, for accepting or rejecting the whole cluster at once.
pub async fn open_in_cluster(document_id: Uuid, cluster_id: Uuid) -> laravel::Result<Vec<Uuid>> {
    Ok(on_document(document_id)
        .await?
        .into_iter()
        .filter(|(cluster, _)| cluster.id == cluster_id)
        .flat_map(|(_, suggestions)| suggestions)
        .filter(|suggestion| suggestion.status == SuggestionStatus::Open)
        .map(|suggestion| suggestion.id)
        .collect())
}

pub(super) async fn on_document(document_id: Uuid) -> laravel::Result<Vec<(SuggestionCluster, Vec<Suggestion>)>> {
    let clusters = SuggestionCluster::query()
        .filter(SuggestionCluster::document_id.eq(document_id))
        .order_by(SuggestionCluster::created_at.asc())
        .get()
        .await?;

    let mut grouped = Vec::with_capacity(clusters.len());
    for cluster in clusters {
        let suggestions = Suggestion::query()
            .filter(Suggestion::suggestion_cluster_id.eq(cluster.id))
            .order_by(Suggestion::position.asc())
            .get()
            .await?;
        grouped.push((cluster, suggestions));
    }

    Ok(grouped)
}

fn view(suggestion: Suggestion, against: &[Block], changed_since: bool) -> SuggestionViewDto {
    let edit = suggestion.edit.0;
    let before = blocks::compile(against).ok();
    let reference = |compiled: &CompiledDto, id: &str| compiled.find(id).and_then(|section| section.reference.clone());
    let section = match &edit {
        Edit::AddChange { target, effect, .. } => before
            .as_ref()
            .and_then(|compiled| reference(compiled, target))
            .map(|target| format!("A new Change ({} {target})", effect.words())),
        Edit::RenameTerm { from, to, .. } => Some(format!("\u{201c}{from}\u{201d} \u{2192} \u{201c}{to}\u{201d}")),
        // (ai) Cover Page fields have no number; they are named by the field instead.
        _ => before.as_ref().and_then(|compiled| {
            compiled.find(edit.section_id()).and_then(|section| {
                section.reference.clone().or_else(|| match section.kind {
                    BlockKind::Field => Some(format!(
                        "Cover Page: {}",
                        section.heading.as_deref().unwrap_or("a field")
                    )),
                    // (ai) A Change is named by its number and what it amends, never its id ("change-0de22a7e"),
                    // which outsiders saw on their review and sign pages (lawyer round 4, item 8).
                    BlockKind::Change => section.label.clone().map(|label| match &section.amends {
                        Some(amends) => format!("{label} ({} {})", amends.effect.words(), amends.reference),
                        None => label,
                    }),
                    _ => None,
                })
            })
        }),
    };

    let mut words = Vec::new();
    let mut moves_to = None;
    let mut removes = Vec::new();
    let mut renames = None;
    let mut conflict =
        changed_since.then(|| "The section changed after this was suggested; accepting it is blocked.".to_string());

    match edits::apply(against, &edit) {
        Ok(after) => {
            let after = blocks::compile(&after).ok();
            let text = |compiled: &Option<CompiledDto>| {
                compiled
                    .as_ref()
                    .and_then(|compiled| compiled.find(edit.section_id()))
                    .map(|section| section.text.clone())
                    .unwrap_or_default()
            };
            match &edit {
                Edit::Reword { .. } => words = diff::words(&text(&before), &text(&after)),
                Edit::Move { .. } => {
                    moves_to = after
                        .as_ref()
                        .and_then(|compiled| reference(compiled, edit.section_id()));
                }
                // (ai) A Change that replaces a section is redlined against that section's text, so a lawyer sees
                // "1x → 2x Fees", not a whole clause marked new (lawyer round 4, item 5).
                Edit::AddChange {
                    target,
                    effect: Effect::Replaces,
                    ..
                } => {
                    let replaced = before
                        .as_ref()
                        .and_then(|compiled| compiled.find(target))
                        .map(|section| section.text.clone())
                        .unwrap_or_default();
                    words = diff::words(&replaced, &text(&after));
                }
                Edit::AddChange { .. } => words = diff::words("", &text(&after)),
                Edit::RenameTerm { from, to, .. } => {
                    words = diff::words(&text(&before), &text(&after));
                    let places = terms::rename(against, from, to).1;
                    renames = Some(format!(
                        "Renames \u{201c}{from}\u{201d} to \u{201c}{to}\u{201d} in {places} place{}: its definition and every use.",
                        if places == 1 { "" } else { "s" }
                    ));
                }
                Edit::Delete { section_id } => {
                    if let Some(compiled) = &before {
                        removes = compiled
                            .subtree(section_id)
                            .iter()
                            .map(|section| section.reference.clone().unwrap_or_else(|| section.text.clone()))
                            .collect();
                    }
                }
            }
        }
        Err(problem) => conflict = conflict.or(Some(problem.to_string())),
    }

    SuggestionViewDto {
        id: suggestion.id,
        position: suggestion.position,
        kind: match edit {
            Edit::Reword { .. } => "reword",
            Edit::Move { .. } => "move",
            Edit::Delete { .. } => "delete",
            Edit::AddChange { .. } => "add_change",
            Edit::RenameTerm { .. } => "rename_term",
        },
        section_id: edit.section_id().to_string(),
        section,
        rationale: suggestion.rationale,
        status: suggestion.status,
        words,
        moves_to,
        removes,
        renames,
        conflict,
        decision_reason: suggestion.decision_reason,
        competing: Vec::new(),
    }
}

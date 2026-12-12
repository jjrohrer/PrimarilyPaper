use laravel::db::{self, Json};
use laravel::model::{create, update};
use laravel::str::Uuid;

use super::models::{ClusterComment, Suggestion, SuggestionCluster};
use super::{CommentDto, NewClusterDto, SuggestionRefusal, SuggestionStatus, status};
use crate::domains::documents::{self, AuthorshipDto, DocumentViewDto, edits};
use crate::domains::versioning::VersionBump;
use crate::models::User;

type Outcome<T> = laravel::Result<Result<T, SuggestionRefusal>>;

const LOCKED: &str =
    "it changes the standard terms, which are used exactly as published; propose a Change (add_change) instead.";

/// (ai) Records one AI pass as a cluster. Every edit must apply on its own to the version the AI read, so a
/// person never sees a suggestion that was broken from the start.
pub async fn propose(author: &User, document: &DocumentViewDto, cluster: NewClusterDto) -> Outcome<Uuid> {
    if cluster.reviewed_hash != document.content_hash {
        return Ok(Err(SuggestionRefusal::StaleHash {
            reviewed: cluster.reviewed_hash,
            current: document.content_hash.clone(),
        }));
    }
    if cluster.summary.trim().is_empty() || cluster.suggestions.is_empty() {
        return Ok(Err(SuggestionRefusal::Empty));
    }

    let blocks = documents::status::blocks_at(document.version_id)
        .await?
        .ok_or_else(|| laravel::Error::msg("(ai) current version has no snapshot"))?;
    for (index, suggestion) in cluster.suggestions.iter().enumerate() {
        let problem = match edits::apply(&blocks, &suggestion.edit) {
            Err(problem) => problem.to_string(),
            Ok(tree) if !documents::ops::keeps_standard(document.id, &tree).await? => LOCKED.to_string(),
            Ok(_) => continue,
        };
        return Ok(Err(SuggestionRefusal::Invalid {
            position: index + 1,
            problem,
        }));
    }

    db::transaction(async |_| {
        let stored = create!(SuggestionCluster {
            document_id: document.id,
            base_version_id: document.version_id,
            user_id: author.id,
            reviewer: cluster.reviewer,
            client: cluster.client,
            summary: cluster.summary,
        })
        .await?;

        for (index, suggestion) in cluster.suggestions.into_iter().enumerate() {
            create!(Suggestion {
                suggestion_cluster_id: stored.id,
                position: index as i32 + 1,
                edit: Json(suggestion.edit),
                rationale: suggestion.rationale,
                status: SuggestionStatus::Open,
                decision_reason: None::<String>,
            })
            .await?;
        }

        Ok(Ok(stored.id))
    })
    .await
}

/// (ai) Applies the chosen suggestions, in cluster order, to the agreement as it reads now and saves the result
/// as the next draft. All or nothing: if any one no longer applies, nothing is saved. Other open suggestions for
/// the same sections are superseded, since they were written against text that is now gone. The draft is by the
/// person who accepted (they are responsible for it), naming the AI that proposed it.
pub async fn accept(team_id: Uuid, document_id: Uuid, accepter: &User, ids: &[Uuid]) -> Outcome<DocumentViewDto> {
    Ok(accept_closing(team_id, document_id, accepter, ids, None)
        .await?
        .map(|(revised, _)| revised))
}

/// (ai) Accepts, and closes every other open proposal about the same section or Cover Page field (or a new Change to
/// the same section), recording `reason` on each so their authors read why. Returns the draft and how many closed.
pub async fn accept_closing(
    team_id: Uuid,
    document_id: Uuid,
    accepter: &User,
    ids: &[Uuid],
    reason: Option<&str>,
) -> Outcome<(DocumentViewDto, usize)> {
    let Some(current) = documents::status::current_in_team(team_id, document_id).await? else {
        return Ok(Err(SuggestionRefusal::NotFound));
    };
    let chosen = match chosen(document_id, ids).await? {
        Ok(chosen) => chosen,
        Err(refusal) => return Ok(Err(refusal)),
    };
    let current_blocks = documents::status::blocks_at(current.version_id)
        .await?
        .ok_or_else(|| laravel::Error::msg("(ai) current version has no snapshot"))?;

    let mut tree = current_blocks.clone();
    for (base_version_id, suggestion) in &chosen {
        let section_id = suggestion.edit.0.section_id();
        if *base_version_id != current.version_id {
            let base = documents::status::blocks_at(*base_version_id)
                .await?
                .unwrap_or_default();
            if edits::find(&base, section_id) != edits::find(&current_blocks, section_id) {
                let section = current
                    .find_section(section_id)
                    .and_then(|section| section.reference.clone())
                    .unwrap_or_else(|| section_id.to_string());
                return Ok(Err(SuggestionRefusal::ChangedSince { section }));
            }
        }
        tree = match edits::apply(&tree, &suggestion.edit.0) {
            Ok(tree) => tree,
            Err(problem) => return Ok(Err(SuggestionRefusal::NoLongerApplies(problem.to_string()))),
        };
    }

    if !documents::ops::keeps_standard(document_id, &tree).await? {
        return Ok(Err(SuggestionRefusal::NoLongerApplies(LOCKED.to_string())));
    }

    let by = authorship(document_id, accepter, ids).await?;
    db::transaction(async |_| {
        let revised = documents::ops::revise_with(team_id, document_id, VersionBump::Build, tree, by)
            .await?
            .ok_or_else(|| laravel::Error::msg("(ai) agreement vanished while accepting"))?;

        let mut sections = Vec::with_capacity(chosen.len());
        for (_, mut suggestion) in chosen {
            sections.push(super::clash_key(&suggestion.edit.0).to_string());
            let result_version_id = Some(revised.version_id);
            let decision_reason = None::<String>;
            update!(suggestion {
                status: SuggestionStatus::Accepted,
                result_version_id,
                decision_reason
            })
            .await?;
        }

        let mut closed = 0;
        for (_, mut competing) in open_on(document_id).await? {
            if sections
                .iter()
                .any(|section| section == super::clash_key(&competing.edit.0))
            {
                let decision_reason = reason.map(str::to_string);
                update!(competing {
                    status: SuggestionStatus::Superseded,
                    decision_reason
                })
                .await?;
                closed += 1;
            }
        }

        Ok(Ok((revised, closed)))
    })
    .await
}

pub async fn reject(team_id: Uuid, document_id: Uuid, ids: &[Uuid]) -> Outcome<usize> {
    if documents::status::team_of_document(document_id).await? != Some(team_id) {
        return Ok(Err(SuggestionRefusal::NotFound));
    }
    let chosen = match chosen(document_id, ids).await? {
        Ok(chosen) => chosen,
        Err(refusal) => return Ok(Err(refusal)),
    };

    let count = chosen.len();
    for (_, mut suggestion) in chosen {
        let decision_reason = None::<String>;
        update!(suggestion {
            status: SuggestionStatus::Rejected,
            decision_reason
        })
        .await?;
    }

    Ok(Ok(count))
}

/// (ai) Rejects with a reason, kept on each rejected suggestion so the reviewer reads it under the proposal it
/// answers (a lawyer found rejections silent; a tester found the reason adrift in a separate block).
pub async fn reject_because(team_id: Uuid, document_id: Uuid, ids: &[Uuid], reason: &str) -> Outcome<usize> {
    let count = match reject(team_id, document_id, ids).await? {
        Ok(count) => count,
        Err(refusal) => return Ok(Err(refusal)),
    };
    for (_, mut suggestion) in flat(document_id).await? {
        if ids.contains(&suggestion.id) && suggestion.status == SuggestionStatus::Rejected {
            let decision_reason = Some(reason.trim().to_string());
            update!(suggestion { decision_reason }).await?;
        }
    }
    Ok(Ok(count))
}

/// (ai) Undoes rejections: each rejected suggestion named by `ids` is open again and its reason is cleared, so the
/// reviewer isn't left reading an earlier "Not accepted" (a lawyer found it standing). Returns how many.
pub async fn reopen(team_id: Uuid, document_id: Uuid, ids: &[Uuid]) -> Outcome<usize> {
    if documents::status::team_of_document(document_id).await? != Some(team_id) {
        return Ok(Err(SuggestionRefusal::NotFound));
    }
    let mut count = 0;
    for (_, mut suggestion) in flat(document_id).await? {
        if ids.contains(&suggestion.id) && suggestion.status == SuggestionStatus::Rejected {
            let decision_reason = None::<String>;
            update!(suggestion {
                status: SuggestionStatus::Open,
                decision_reason
            })
            .await?;
            count += 1;
        }
    }
    if count == 0 {
        return Ok(Err(SuggestionRefusal::NotFound));
    }
    Ok(Ok(count))
}

pub async fn comment(
    team_id: Uuid,
    document_id: Uuid,
    cluster_id: Uuid,
    author: &str,
    body: &str,
) -> Outcome<CommentDto> {
    if documents::status::team_of_document(document_id).await? != Some(team_id) {
        return Ok(Err(SuggestionRefusal::NotFound));
    }
    let cluster = SuggestionCluster::query()
        .filter(SuggestionCluster::id.eq(cluster_id))
        .filter(SuggestionCluster::document_id.eq(document_id))
        .first()
        .await?;
    if cluster.is_none() {
        return Ok(Err(SuggestionRefusal::NotFound));
    }
    if body.trim().is_empty() {
        return Ok(Err(SuggestionRefusal::EmptyComment));
    }

    let stored = create!(ClusterComment {
        suggestion_cluster_id: cluster_id,
        author: author.to_string(),
        body: body.trim().to_string(),
    })
    .await?;

    Ok(Ok(stored.into_dto()))
}

/// (ai) The open suggestions named by `ids` on this agreement, oldest cluster first, then in cluster order.
/// Each comes with the version its cluster was written against.
async fn chosen(
    document_id: Uuid,
    ids: &[Uuid],
) -> laravel::Result<Result<Vec<(Uuid, Suggestion)>, SuggestionRefusal>> {
    if ids.is_empty() {
        return Ok(Err(SuggestionRefusal::NotFound));
    }

    let mut chosen = Vec::with_capacity(ids.len());
    for (base_version_id, suggestion) in flat(document_id).await? {
        if !ids.contains(&suggestion.id) {
            continue;
        }
        if suggestion.status != SuggestionStatus::Open {
            return Ok(Err(SuggestionRefusal::NotOpen(status_word(suggestion.status))));
        }
        chosen.push((base_version_id, suggestion));
    }

    if chosen.len() != ids.len() {
        return Ok(Err(SuggestionRefusal::NotFound));
    }

    Ok(Ok(chosen))
}

async fn open_on(document_id: Uuid) -> laravel::Result<Vec<(Uuid, Suggestion)>> {
    Ok(flat(document_id)
        .await?
        .into_iter()
        .filter(|(_, suggestion)| suggestion.status == SuggestionStatus::Open)
        .collect())
}

/// (ai) Every suggestion on the agreement, paired with the version its cluster was written against.
/// (ai) "Accepted 3 AI suggestions: <the review's summary>", by `accepter`, proposed by "client · model".
async fn authorship(document_id: Uuid, accepter: &User, ids: &[Uuid]) -> laravel::Result<AuthorshipDto> {
    let reviews: Vec<SuggestionCluster> = status::on_document(document_id)
        .await?
        .into_iter()
        .filter(|(_, suggestions)| suggestions.iter().any(|suggestion| ids.contains(&suggestion.id)))
        .map(|(cluster, _)| cluster)
        .collect();
    let count = match ids.len() {
        1 => "an AI suggestion".to_string(),
        n => format!("{n} AI suggestions"),
    };
    let from = match reviews.len() {
        0 | 1 => String::new(),
        n => format!(" from {n} reviews"),
    };
    let what = reviews
        .first()
        .map(|review| review.summary.as_str())
        .unwrap_or_default();
    let mut proposers: Vec<String> = Vec::new();
    for review in &reviews {
        let name = format!("{} · {}", review.client, review.reviewer);
        if !proposers.contains(&name) {
            proposers.push(name);
        }
    }

    Ok(AuthorshipDto::accepted(
        accepter.id,
        &format!("Accepted {count}{from}: {what}"),
        &proposers.join(", "),
    ))
}

async fn flat(document_id: Uuid) -> laravel::Result<Vec<(Uuid, Suggestion)>> {
    Ok(status::on_document(document_id)
        .await?
        .into_iter()
        .flat_map(|(cluster, suggestions)| {
            suggestions
                .into_iter()
                .map(move |suggestion| (cluster.base_version_id, suggestion))
        })
        .collect())
}

pub(super) fn status_word(status: SuggestionStatus) -> String {
    match status {
        SuggestionStatus::Open => "open",
        SuggestionStatus::Accepted => "accepted",
        SuggestionStatus::Rejected => "rejected",
        SuggestionStatus::Superseded => "superseded",
    }
    .to_string()
}

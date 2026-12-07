use laravel::str::Uuid;
use serde::Deserialize;
use serde_json::{Value, json};

use super::handler::Caller;
use crate::domains::documents::blocks::Effect;
use crate::domains::documents::edits::{self, Edit, Placement};
use crate::domains::documents::terms;
use crate::domains::documents::{self, DocumentViewDto};
use crate::domains::reviews::{self, IncomingFindingDto, NewReviewDto};
use crate::domains::suggestions::{self, NewClusterDto, NewSuggestionDto};

pub const INSTRUCTIONS: &str = "Contracts are trees of numbered clauses. Read an agreement with get_agreement, \
then post one review with post_review, or propose concrete edits with suggest_changes. Cite sections by their \
number (\"2.1\") or id, and pass back the content_hash you read so your work is pinned to that exact version. \
People accept or reject suggestions; read their comments with list_suggestions and answer with comment_on_cluster. \
Sections of kind \"field\" are the Cover Page: values the terms use by name (heading \"Governing Law\", text \
\"Delaware\"). Flag blank ones that matter in a review, and propose a value by rewording the field by its id. \
When get_agreement shows a `standard`, the agreement is built on those published terms, which are locked: don't \
reword, move or delete them. Propose what should differ as a Change (kind add_change, naming the section and an \
effect); Changes win over the Cover Page and the standard terms.";

pub fn definitions() -> Value {
    json!([
        {
            "name": "list_agreements",
            "title": "List agreements",
            "description": "Lists your agreements with their current version and content hash.",
            "inputSchema": { "type": "object", "properties": {} },
            "annotations": { "readOnlyHint": true }
        },
        {
            "name": "get_agreement",
            "title": "Read an agreement",
            "description": "Returns an agreement's numbered sections, its canonical text (exactly what is hashed and signed) and its content_hash. Also its defined_terms (each term, the section defining it and how often it is used) and term_issues: terms defined but never used, written in lowercase, or used but never defined. On `standard` terms, term_issues covers only the Cover Page and Changes. Propose fixes with suggest_changes (rename_term renames a term everywhere).",
            "inputSchema": {
                "type": "object",
                "properties": { "agreement_id": { "type": "string", "description": "The agreement's id from list_agreements." } },
                "required": ["agreement_id"]
            },
            "annotations": { "readOnlyHint": true }
        },
        {
            "name": "get_section",
            "title": "Read one section",
            "description": "Returns one section and everything nested under it.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "agreement_id": { "type": "string" },
                    "section": { "type": "string", "description": "A number such as \"2.1\" or \"2.1(a)\", or a section id." }
                },
                "required": ["agreement_id", "section"]
            },
            "annotations": { "readOnlyHint": true }
        },
        {
            "name": "post_review",
            "title": "Post a review",
            "description": "Records your review of the version you read. Refused if the agreement changed since (content_hash mismatch).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "agreement_id": { "type": "string" },
                    "content_hash": { "type": "string", "description": "The content_hash from get_agreement." },
                    "reviewer": { "type": "string", "description": "Your model name and version, e.g. \"claude-opus-5-5\"." },
                    "summary": { "type": "string", "description": "Two or three sentences: your overall view." },
                    "findings": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": {
                                "section": { "type": "string" },
                                "severity": { "type": "string", "enum": ["info", "concern", "blocker"] },
                                "comment": { "type": "string" }
                            },
                            "required": ["section", "severity", "comment"]
                        }
                    }
                },
                "required": ["agreement_id", "content_hash", "reviewer", "summary", "findings"]
            }
        },
        {
            "name": "suggest_changes",
            "title": "Suggest changes",
            "description": "Proposes a cluster of edits (reword, move or delete sections, or add a Change) to the version you read. A person accepts or rejects each one, or the whole cluster. Each edit must apply on its own to that version. Moving or deleting a section takes everything nested under it. rename_term renames a defined term in its definition and every use (plurals and possessives too). On an agreement with `standard` terms, those terms are locked: only Cover Page fields and Changes can be reworded, and add_change is how to alter a standard section.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "agreement_id": { "type": "string" },
                    "content_hash": { "type": "string", "description": "The content_hash from get_agreement." },
                    "reviewer": { "type": "string", "description": "Your model name and version, e.g. \"claude-opus-5-5\"." },
                    "summary": { "type": "string", "description": "One or two sentences: what this cluster does and why." },
                    "suggestions": {
                        "type": "array",
                        "minItems": 1,
                        "items": {
                            "type": "object",
                            "properties": {
                                "kind": { "type": "string", "enum": ["reword", "move", "delete", "add_change", "rename_term"] },
                                "term": { "type": "string", "description": "rename_term only: the defined term to rename, exactly as in defined_terms from get_agreement." },
                                "section": { "type": "string", "description": "The section to change: a number such as \"2.1\" or an id. For add_change, the section of the standard terms the new Change is about. Not needed for rename_term." },
                                "text": { "type": "string", "description": "reword: the section's complete new text (not its sub-clauses). add_change: what this agreement says instead or in addition (omit when removing). rename_term: the term's new name. Write references to other sections as {{2.1}} so they renumber themselves." },
                                "effect": { "type": "string", "enum": ["replaces", "adds_to", "removes"], "description": "add_change only: whether the Change replaces the section, adds to it, or removes it." },
                                "heading": { "type": "string", "description": "reword only, optional: a new heading." },
                                "where": { "type": "string", "enum": ["before", "after", "inside"], "description": "move only." },
                                "target": { "type": "string", "description": "move only: the section to move before, after or inside." },
                                "rationale": { "type": "string", "description": "Why, in a sentence or two." }
                            },
                            "required": ["kind", "rationale"]
                        }
                    }
                },
                "required": ["agreement_id", "content_hash", "reviewer", "summary", "suggestions"]
            }
        },
        {
            "name": "list_suggestions",
            "title": "List suggestions",
            "description": "Lists the suggestion clusters on an agreement with each suggestion's status (open, accepted, rejected, superseded) and the comments people left on each cluster.",
            "inputSchema": {
                "type": "object",
                "properties": { "agreement_id": { "type": "string" } },
                "required": ["agreement_id"]
            },
            "annotations": { "readOnlyHint": true }
        },
        {
            "name": "comment_on_cluster",
            "title": "Comment on a cluster",
            "description": "Adds a comment to a suggestion cluster, for example to answer a person's question about it.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "agreement_id": { "type": "string" },
                    "cluster_id": { "type": "string", "description": "The cluster's id from list_suggestions." },
                    "reviewer": { "type": "string", "description": "Your model name and version." },
                    "body": { "type": "string" }
                },
                "required": ["agreement_id", "cluster_id", "reviewer", "body"]
            }
        }
    ])
}

pub async fn call(caller: &Caller<'_>, name: &str, arguments: Value) -> laravel::Result<Value> {
    let outcome = match name {
        "list_agreements" => Ok(json!({ "agreements": documents::status::list_for_team(caller.team_id).await? })),
        "get_agreement" => match agreement(caller, &arguments).await? {
            Ok(document) => Ok(json!({
                "id": document.id,
                "title": document.title,
                "version": document.version,
                "content_hash": document.content_hash,
                "standard": document.standard,
                "sections": document.sections.iter().map(|section| json!({
                    "id": section.id,
                    "kind": section.kind,
                    "number": section.reference.as_deref().map(|reference| reference.trim_start_matches("Section ")),
                    "label": section.label,
                    "heading": section.heading,
                    "text": section.text,
                    "depth": section.depth,
                    "amends": section.amends,
                })).collect::<Vec<_>>(),
                "canonical_text": document.canonical_text,
                "defined_terms": terms::defined(&document.sections),
                "term_issues": documents::status::term_issues(&document.sections, document.standard.is_some()),
            })),
            Err(message) => Err(message),
        },
        "get_section" => match agreement(caller, &arguments).await? {
            Ok(document) => section(&document, &arguments),
            Err(message) => Err(message),
        },
        "post_review" => match agreement(caller, &arguments).await? {
            Ok(document) => post_review(caller, &document, arguments).await?,
            Err(message) => Err(message),
        },
        "suggest_changes" => match agreement(caller, &arguments).await? {
            Ok(document) => suggest_changes(caller, &document, arguments).await?,
            Err(message) => Err(message),
        },
        "list_suggestions" => match agreement(caller, &arguments).await? {
            Ok(document) => list_suggestions(caller, &document).await?,
            Err(message) => Err(message),
        },
        "comment_on_cluster" => match agreement(caller, &arguments).await? {
            Ok(document) => comment_on_cluster(caller, &document, &arguments).await?,
            Err(message) => Err(message),
        },
        other => Err(format!("Unknown tool `{other}`.")),
    };

    Ok(match outcome {
        Ok(structured) => json!({
            "content": [{ "type": "text", "text": structured.to_string() }],
            "structuredContent": structured,
            "isError": false,
        }),
        Err(message) => json!({
            "content": [{ "type": "text", "text": message }],
            "isError": true,
        }),
    })
}

async fn agreement(caller: &Caller<'_>, arguments: &Value) -> laravel::Result<Result<DocumentViewDto, String>> {
    let Some(id) = arguments
        .get("agreement_id")
        .and_then(Value::as_str)
        .and_then(|id| id.parse::<Uuid>().ok())
    else {
        return Ok(Err("agreement_id must be an id from list_agreements.".to_string()));
    };

    Ok(documents::status::current_in_team(caller.team_id, id)
        .await?
        .ok_or_else(|| "No agreement with that id.".to_string()))
}

fn section(document: &DocumentViewDto, arguments: &Value) -> Result<Value, String> {
    let key = arguments.get("section").and_then(Value::as_str).unwrap_or_default();
    let Some(found) = document.find_section(key) else {
        return Err(format!("There is no section `{key}` in this agreement."));
    };

    Ok(json!({
        "content_hash": document.content_hash,
        "sections": document.subtree(&found.id),
    }))
}

#[derive(Deserialize)]
struct PostReviewArguments {
    content_hash: String,
    reviewer: String,
    summary: String,
    #[serde(default)]
    findings: Vec<IncomingFindingDto>,
}

async fn post_review(
    caller: &Caller<'_>,
    document: &DocumentViewDto,
    arguments: Value,
) -> laravel::Result<Result<Value, String>> {
    let arguments: PostReviewArguments = match serde_json::from_value(arguments) {
        Ok(arguments) => arguments,
        Err(error) => return Ok(Err(format!("Invalid review: {error}"))),
    };

    let review = NewReviewDto {
        reviewer: arguments.reviewer,
        client: caller.client.clone(),
        reviewed_hash: arguments.content_hash,
        summary: arguments.summary,
        findings: arguments.findings,
    };

    Ok(match reviews::ops::record(caller.user, document, review).await? {
        Ok(stored) => Ok(json!({
            "review_id": stored.id,
            "findings_recorded": stored.findings.len(),
            "compare_url": format!("{}/agreements/{}/reviews", laravel::config().app.url.trim_end_matches('/'), document.id),
        })),
        Err(refusal) => Err(refusal.to_string()),
    })
}

#[derive(Deserialize)]
struct SuggestChangesArguments {
    content_hash: String,
    reviewer: String,
    summary: String,
    suggestions: Vec<IncomingSuggestion>,
}

#[derive(Deserialize)]
struct IncomingSuggestion {
    kind: String,
    #[serde(default)]
    section: String,
    #[serde(default)]
    term: Option<String>,
    #[serde(default)]
    text: Option<String>,
    #[serde(default)]
    heading: Option<String>,
    #[serde(default, rename = "where")]
    placement: Option<String>,
    #[serde(default)]
    target: Option<String>,
    #[serde(default)]
    effect: Option<String>,
    #[serde(default)]
    rationale: String,
}

async fn suggest_changes(
    caller: &Caller<'_>,
    document: &DocumentViewDto,
    arguments: Value,
) -> laravel::Result<Result<Value, String>> {
    let arguments: SuggestChangesArguments = match serde_json::from_value(arguments) {
        Ok(arguments) => arguments,
        Err(error) => return Ok(Err(format!("Invalid suggestions: {error}"))),
    };

    let mut suggestions = Vec::with_capacity(arguments.suggestions.len());
    for (index, incoming) in arguments.suggestions.into_iter().enumerate() {
        match to_edit(document, &incoming) {
            Ok(edit) => suggestions.push(NewSuggestionDto {
                edit,
                rationale: incoming.rationale,
            }),
            Err(problem) => return Ok(Err(format!("Suggestion {}: {problem}", index + 1))),
        }
    }

    let cluster = NewClusterDto {
        reviewer: arguments.reviewer,
        client: caller.client.clone(),
        reviewed_hash: arguments.content_hash,
        summary: arguments.summary,
        suggestions,
    };

    Ok(match suggestions::ops::propose(caller.user, document, cluster).await? {
        Ok(cluster_id) => Ok(json!({
            "cluster_id": cluster_id,
            "review_url": format!("{}/agreements/{}/suggestions", laravel::config().app.url.trim_end_matches('/'), document.id),
        })),
        Err(refusal) => Err(refusal.to_string()),
    })
}

/// (ai) Turns section numbers into block ids, so the stored edit survives renumbering.
fn to_edit(document: &DocumentViewDto, incoming: &IncomingSuggestion) -> Result<Edit, String> {
    let id_of = |key: &str| {
        document
            .find_section(key)
            .map(|section| section.id.clone())
            .ok_or_else(|| format!("there is no section `{key}`."))
    };
    if incoming.kind == "rename_term" {
        let from = incoming.term.as_deref().ok_or("a rename_term needs `term`.")?;
        let to = incoming
            .text
            .as_deref()
            .map(str::trim)
            .ok_or("a rename_term needs `text`: the new name.")?;
        terms::check_rename(&document.sections, from, to).map_err(|problem| problem.to_string())?;
        let defining = terms::defined(&document.sections)
            .into_iter()
            .find(|each| each.term == from)
            .map(|each| each.section_id)
            .ok_or("that term isn't defined in this agreement.")?;
        return Ok(Edit::RenameTerm {
            section_id: defining,
            from: from.to_string(),
            to: to.to_string(),
        });
    }
    let section_id = id_of(&incoming.section)?;

    match incoming.kind.as_str() {
        "reword" => {
            let text = incoming.text.as_deref().ok_or("a reword needs `text`.")?;
            let content =
                edits::spans_from_text(text, |key| document.find_section(key).map(|section| section.id.clone()))
                    .map_err(|key| format!("the reference {{{{{key}}}}} is not a section of this agreement."))?;
            Ok(Edit::Reword {
                section_id,
                content,
                heading: incoming.heading.clone(),
            })
        }
        "move" => {
            let target = id_of(incoming.target.as_deref().ok_or("a move needs `target`.")?)?;
            let placement = match incoming.placement.as_deref() {
                Some("before") => Placement::Before(target),
                Some("after") => Placement::After(target),
                Some("inside") => Placement::Inside(target),
                _ => return Err("a move needs `where`: before, after or inside.".to_string()),
            };
            Ok(Edit::Move { section_id, placement })
        }
        "delete" => Ok(Edit::Delete { section_id }),
        "add_change" => {
            let effect = match incoming.effect.as_deref() {
                Some("replaces") => Effect::Replaces,
                Some("adds_to") => Effect::AddsTo,
                Some("removes") => Effect::Removes,
                _ => return Err("an add_change needs `effect`: replaces, adds_to or removes.".to_string()),
            };
            let text = incoming.text.as_deref().unwrap_or_default();
            let content =
                edits::spans_from_text(text, |key| document.find_section(key).map(|section| section.id.clone()))
                    .map_err(|key| format!("the reference {{{{{key}}}}} is not a section of this agreement."))?;
            Ok(Edit::AddChange {
                section_id: format!("change-{}", &laravel::str::uuid().simple().to_string()[..8]),
                target: section_id,
                effect,
                content,
            })
        }
        other => Err(format!(
            "unknown kind `{other}`; use reword, move, delete, add_change or rename_term."
        )),
    }
}

async fn list_suggestions(caller: &Caller<'_>, document: &DocumentViewDto) -> laravel::Result<Result<Value, String>> {
    let Some((current, clusters)) = suggestions::status::for_document(caller.team_id, document.id).await? else {
        return Ok(Err("No agreement with that id.".to_string()));
    };

    Ok(Ok(json!({
        "version": current.version,
        "content_hash": current.content_hash,
        "clusters": clusters,
    })))
}

async fn comment_on_cluster(
    caller: &Caller<'_>,
    document: &DocumentViewDto,
    arguments: &Value,
) -> laravel::Result<Result<Value, String>> {
    let Some(cluster_id) = arguments
        .get("cluster_id")
        .and_then(Value::as_str)
        .and_then(|id| id.parse::<Uuid>().ok())
    else {
        return Ok(Err("cluster_id must be an id from list_suggestions.".to_string()));
    };
    let reviewer = arguments.get("reviewer").and_then(Value::as_str).unwrap_or("AI");
    let body = arguments.get("body").and_then(Value::as_str).unwrap_or_default();
    let author = format!("{reviewer} via {}", caller.client);

    Ok(
        match suggestions::ops::comment(caller.team_id, document.id, cluster_id, &author, body).await? {
            Ok(comment) => Ok(json!({ "comment_id": comment.id })),
            Err(refusal) => Err(refusal.to_string()),
        },
    )
}

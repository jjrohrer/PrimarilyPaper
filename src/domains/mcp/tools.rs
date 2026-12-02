use laravel::str::Uuid;
use serde::Deserialize;
use serde_json::{Value, json};

use super::handler::Caller;
use crate::domains::documents::{self, DocumentViewDto};
use crate::domains::reviews::{self, IncomingFindingDto, NewReviewDto};

pub const INSTRUCTIONS: &str = "Contracts are trees of numbered clauses. Read an agreement with get_agreement, \
then post one review with post_review. Cite sections by their number (\"2.1\") or id, and pass back the \
content_hash you read so the review is pinned to that exact version.";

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
            "description": "Returns an agreement's numbered sections, its canonical text (exactly what is hashed and signed) and its content_hash.",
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
                "sections": document.sections.iter().map(|section| json!({
                    "id": section.id,
                    "number": section.reference.as_deref().map(|reference| reference.trim_start_matches("Section ")),
                    "heading": section.heading,
                    "text": section.text,
                    "depth": section.depth,
                })).collect::<Vec<_>>(),
                "canonical_text": document.canonical_text,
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

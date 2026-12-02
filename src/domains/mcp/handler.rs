use laravel::prelude::*;
use serde_json::{Value, json};

use super::tools;
use crate::domains::{access, teams};
use crate::models::User;

/// (ai) Who is calling: the token's user, the team the token acts for, and the client's user agent.
pub(super) struct Caller<'a> {
    pub user: &'a User,
    pub team_id: laravel::str::Uuid,
    pub client: String,
}

const PROTOCOL_VERSIONS: [&str; 3] = ["2025-06-18", "2025-03-26", "2024-11-05"];
const PARSE_ERROR: i64 = -32700;
const INVALID_REQUEST: i64 = -32600;
const METHOD_NOT_FOUND: i64 = -32601;
const INVALID_PARAMS: i64 = -32602;

/// (ai) One JSON-RPC message (or a batch) per POST. Notifications get 202 with no body.
pub async fn store(Authenticated(user): Authenticated<User>, request: Request) -> laravel::Result<Response> {
    let team_id = match request.bearer_token() {
        Some(token) => access::status::team_of_token(token).await?,
        None => None,
    };
    let Some(team_id) = team_id else {
        return Err(laravel::abort(401));
    };
    if teams::status::role_in(&user, team_id).await?.is_none() {
        return Err(laravel::abort(401));
    }
    let caller = Caller {
        user: &user,
        team_id,
        client: request.header("user-agent").unwrap_or("unknown").to_string(),
    };
    let body = request.content().cloned().unwrap_or_default();

    let message: Value = match serde_json::from_slice(body.as_ref()) {
        Ok(message) => message,
        Err(error) => return Ok(Json(failure(Value::Null, PARSE_ERROR, &error.to_string())).into_response()),
    };

    let replies: Vec<Value> = match message {
        Value::Array(batch) => {
            let mut replies = Vec::new();
            for item in batch {
                if let Some(reply) = respond(&caller, item).await? {
                    replies.push(reply);
                }
            }
            replies
        }
        single => respond(&caller, single).await?.into_iter().collect(),
    };

    Ok(match replies.len() {
        0 => (StatusCode::ACCEPTED, "").into_response(),
        1 if !body.as_ref().starts_with(b"[") => Json(replies.into_iter().next()).into_response(),
        _ => Json(replies).into_response(),
    })
}

async fn respond(caller: &Caller<'_>, message: Value) -> laravel::Result<Option<Value>> {
    let Some(method) = message.get("method").and_then(Value::as_str) else {
        return Ok(Some(failure(
            Value::Null,
            INVALID_REQUEST,
            "Expected a JSON-RPC request.",
        )));
    };
    let Some(id) = message.get("id").cloned() else {
        return Ok(None);
    };
    let params = message.get("params").cloned().unwrap_or(Value::Null);

    let reply = match method {
        "initialize" => success(id, initialize(&params)),
        "ping" => success(id, json!({})),
        "tools/list" => success(id, json!({ "tools": tools::definitions() })),
        "tools/call" => match params.get("name").and_then(Value::as_str) {
            Some(name) => {
                let arguments = params.get("arguments").cloned().unwrap_or(json!({}));
                success(id, tools::call(caller, name, arguments).await?)
            }
            None => failure(id, INVALID_PARAMS, "tools/call needs a tool name."),
        },
        other => failure(id, METHOD_NOT_FOUND, &format!("Unknown method `{other}`.")),
    };

    Ok(Some(reply))
}

fn initialize(params: &Value) -> Value {
    let requested = params
        .get("protocolVersion")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let version = PROTOCOL_VERSIONS
        .iter()
        .find(|supported| **supported == requested)
        .unwrap_or(&PROTOCOL_VERSIONS[0]);

    json!({
        "protocolVersion": version,
        "capabilities": { "tools": { "listChanged": false } },
        "serverInfo": { "name": "contracts", "version": env!("CARGO_PKG_VERSION") },
        "instructions": tools::INSTRUCTIONS,
    })
}

fn success(id: Value, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

fn failure(id: Value, code: i64, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

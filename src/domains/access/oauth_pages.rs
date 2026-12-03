//! (ai) The browser half of MCP sign-in: the page where a signed-in person approves (or denies) an MCP client
//! for one of their teams, and the answer that sends the browser back to the client with a code.

use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::str::Uuid;

use super::oauth;
use crate::domains::teams;
use crate::models::User;

#[laravel::query]
pub struct AuthorizeQuery {
    #[default]
    response_type: String,
    #[default]
    client_id: String,
    #[default]
    redirect_uri: String,
    #[default]
    code_challenge: String,
    #[default]
    code_challenge_method: String,
    #[default]
    state: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct Decision {
    #[validate(required)]
    client_id: Uuid,
    #[validate(required)]
    redirect_uri: String,
    #[validate(required)]
    code_challenge: String,
    #[serde(default)]
    state: String,
    #[validate(required)]
    team_id: Uuid,
    #[serde(default)]
    approve: bool,
}

/// (ai) `GET /oauth/authorize`. A client or redirect address we don't know is shown as an error here and never
/// redirected to; a known client with a bad request is sent back with `invalid_request`, as OAuth expects.
pub async fn show(
    Authenticated(user): Authenticated<User>,
    Query(request): Query<AuthorizeQuery>,
) -> laravel::Result<Response> {
    let client = match request.client_id.parse::<Uuid>() {
        Ok(id) => oauth::requested_client(id, &request.redirect_uri).await?,
        Err(_) => None,
    };
    let Some(client) = client else {
        return Ok(inertia::render(
            "domains/access/Authorize",
            props! { "problem" => "This sign-in link isn't from an app registered here, or its return address doesn't match. Start connecting again from your AI tool." },
        )
        .into_response());
    };
    if request.response_type != "code" || request.code_challenge.is_empty() || request.code_challenge_method != "S256" {
        return Ok(inertia::location(back_to(
            &request.redirect_uri,
            &[("error", "invalid_request"), ("state", &request.state)],
        ))
        .into_response());
    }

    let teams = teams::status::teams_of(&user).await?;
    let current_team = teams::status::current_team(&user).await?.map(|team| team.id);

    Ok(inertia::render(
        "domains/access/Authorize",
        props! {
            "client" => client.name,
            "returns_to" => host_of(&request.redirect_uri),
            "teams" => teams,
            "current_team" => current_team,
            "request" => props! {
                "client_id" => client.id,
                "redirect_uri" => request.redirect_uri,
                "code_challenge" => request.code_challenge,
                "state" => request.state,
            },
        },
    )
    .into_response())
}

/// (ai) `POST /oauth/authorize`: Approve sends a single-use code back to the client; Deny sends `access_denied`.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<Decision>,
) -> laravel::Result<Response> {
    if oauth::requested_client(form.client_id, &form.redirect_uri)
        .await?
        .is_none()
    {
        return Err(laravel::abort(404));
    }
    if !form.approve {
        return Ok(inertia::location(back_to(
            &form.redirect_uri,
            &[("error", "access_denied"), ("state", &form.state)],
        ))
        .into_response());
    }
    let Some(code) = oauth::approve(
        &user,
        form.team_id,
        form.client_id,
        &form.redirect_uri,
        &form.code_challenge,
    )
    .await?
    else {
        return Err(laravel::abort(404));
    };

    Ok(inertia::location(back_to(&form.redirect_uri, &[("code", &code), ("state", &form.state)])).into_response())
}

/// (ai) The client's redirect address with OAuth's answer added to its query string (empty values left out).
fn back_to(redirect_uri: &str, params: &[(&str, &str)]) -> String {
    let query: Vec<String> = params
        .iter()
        .filter(|(_, value)| !value.is_empty())
        .map(|(key, value)| format!("{key}={}", encode(value)))
        .collect();
    let joiner = if redirect_uri.contains('?') { '&' } else { '?' };
    format!("{redirect_uri}{joiner}{}", query.join("&"))
}

fn encode(value: &str) -> String {
    value
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => (byte as char).to_string(),
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

fn host_of(uri: &str) -> String {
    uri.split_once("://")
        .map(|(_, rest)| rest.split(['/', '?', '#']).next().unwrap_or_default().to_string())
        .unwrap_or_default()
}

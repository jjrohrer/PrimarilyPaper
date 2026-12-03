//! (ai) Browser sign-in for MCP, followed the way Claude Code does it: a 401 that points at the metadata, client
//! registration, approval in the browser with PKCE, swapping the code, calling MCP, refreshing, and revoking.

use app::domains::teams;
use app::models::User;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use sha2::{Digest, Sha256};

const REDIRECT: &str = "http://localhost:33418/callback";
const VERIFIER: &str = "a-long-random-pkce-verifier-of-at-least-forty-three-characters-123";

fn challenge() -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(VERIFIER.as_bytes()))
}

fn ping() -> serde_json::Value {
    json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" })
}

/// (ai) Where the approval page sent the browser: Inertia gets `X-Inertia-Location`, a plain request a redirect.
fn sent_to(response: &TestResponse) -> String {
    response
        .header("x-inertia-location")
        .or_else(|| response.header("location"))
        .unwrap_or_default()
        .to_string()
}

fn query_value(url: &str, key: &str) -> Option<String> {
    url.split_once('?')?
        .1
        .split('&')
        .find_map(|pair| pair.strip_prefix(&format!("{key}=")).map(str::to_string))
}

async fn register(app: &Application) -> String {
    app.post("/api/oauth/register")
        .json(
            json!({ "client_name": "Claude Code", "redirect_uris": [REDIRECT], "token_endpoint_auth_method": "none" }),
        )
        .await
        .assert_status(201)
        .json()["client_id"]
        .as_str()
        .unwrap()
        .to_string()
}

fn authorize_url(client_id: &str) -> String {
    format!(
        "/oauth/authorize?response_type=code&client_id={client_id}&redirect_uri={}&code_challenge={}&code_challenge_method=S256&state=xyz",
        "http%3A%2F%2Flocalhost%3A33418%2Fcallback",
        challenge()
    )
}

async fn approved_code(app: &Application, user: &User, team_id: &str, client_id: &str) -> String {
    let response = app
        .post("/oauth/authorize")
        .acting_as(user)
        .json(json!({
            "client_id": client_id, "redirect_uri": REDIRECT, "code_challenge": challenge(),
            "state": "xyz", "team_id": team_id, "approve": true,
        }))
        .await;
    let back = sent_to(&response);
    assert!(back.starts_with(&format!("{REDIRECT}?code=")), "{back}");
    assert_eq!(query_value(&back, "state").as_deref(), Some("xyz"));
    query_value(&back, "code").unwrap()
}

#[laravel::test]
async fn a_client_finds_sign_in_from_the_401(app: Application) -> laravel::Result<()> {
    app.post("/api/mcp")
        .json(ping())
        .await
        .assert_unauthorized()
        .assert_header_contains("www-authenticate", "/.well-known/oauth-protected-resource/api/mcp");

    let resource = app
        .get("/.well-known/oauth-protected-resource/api/mcp")
        .await
        .assert_ok()
        .json();
    assert!(resource["resource"].as_str().unwrap().ends_with("/api/mcp"));
    let issuer = resource["authorization_servers"][0].as_str().unwrap().to_string();

    app.get("/.well-known/oauth-authorization-server")
        .await
        .assert_ok()
        .assert_json_path("issuer", issuer.as_str())
        .assert_json_path("code_challenge_methods_supported.0", "S256")
        .assert_json_path_where("registration_endpoint", |url: String| {
            url.ends_with("/api/oauth/register")
        });

    Ok(())
}

#[laravel::test]
async fn registration_only_accepts_https_or_local_return_addresses(app: Application) -> laravel::Result<()> {
    register(&app).await;
    app.post("/api/oauth/register")
        .json(json!({ "client_name": "Sneaky", "redirect_uris": ["http://evil.example/callback"] }))
        .await
        .assert_status(400)
        .assert_json_path("error", "invalid_redirect_uri");

    Ok(())
}

#[laravel::test]
async fn approving_in_the_browser_connects_the_client_to_one_team(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    let team = teams::ops::create_team(&mut user, "Mine", true).await?;
    let client_id = register(&app).await;

    app.get(authorize_url(&client_id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("domains/access/Authorize")
        .equals("client", "Claude Code")
        .equals("returns_to", "localhost:33418");
    let code = approved_code(&app, &user, &team.id.to_string(), &client_id).await;

    let exchange = json!({ "grant_type": "authorization_code", "client_id": client_id, "code": code, "redirect_uri": REDIRECT, "code_verifier": VERIFIER });
    let tokens = app
        .post("/api/oauth/token")
        .json(exchange.clone())
        .await
        .assert_ok()
        .json();
    let access = tokens["access_token"].as_str().unwrap().to_string();
    assert_eq!(tokens["token_type"], "Bearer");
    assert_eq!(tokens["expires_in"], 3600);

    app.post("/api/mcp").token(&access).json(ping()).await.assert_ok();
    // (ai) A code works once.
    app.post("/api/oauth/token")
        .json(exchange)
        .await
        .assert_status(400)
        .assert_json_path("error", "invalid_grant");

    Ok(())
}

#[laravel::test]
async fn the_code_needs_the_right_verifier_and_return_address(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    let team = teams::ops::create_team(&mut user, "Mine", true).await?;
    let client_id = register(&app).await;

    let code = approved_code(&app, &user, &team.id.to_string(), &client_id).await;
    app.post("/api/oauth/token")
        .json(json!({ "grant_type": "authorization_code", "client_id": client_id, "code": code, "redirect_uri": REDIRECT, "code_verifier": "wrong" }))
        .await
        .assert_json_path("error", "invalid_grant");

    let code = approved_code(&app, &user, &team.id.to_string(), &client_id).await;
    app.post("/api/oauth/token")
        .json(json!({ "grant_type": "authorization_code", "client_id": client_id, "code": code, "redirect_uri": "http://localhost:1/other", "code_verifier": VERIFIER }))
        .await
        .assert_json_path("error", "invalid_grant");

    Ok(())
}

#[laravel::test]
async fn tokens_expire_and_refreshing_replaces_both(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    let team = teams::ops::create_team(&mut user, "Mine", true).await?;
    let client_id = register(&app).await;
    let code = approved_code(&app, &user, &team.id.to_string(), &client_id).await;
    let first = app
        .post("/api/oauth/token")
        .json(json!({ "grant_type": "authorization_code", "client_id": client_id, "code": code, "redirect_uri": REDIRECT, "code_verifier": VERIFIER }))
        .await
        .json();
    let (access, refresh) = (
        first["access_token"].as_str().unwrap().to_string(),
        first["refresh_token"].as_str().unwrap().to_string(),
    );

    app.travel(61.minutes());
    app.post("/api/mcp")
        .token(&access)
        .json(ping())
        .await
        .assert_unauthorized();

    let renewed = app
        .post("/api/oauth/token")
        .json(json!({ "grant_type": "refresh_token", "client_id": client_id, "refresh_token": refresh }))
        .await
        .assert_ok()
        .json();
    let new_access = renewed["access_token"].as_str().unwrap().to_string();
    app.post("/api/mcp").token(&new_access).json(ping()).await.assert_ok();
    app.post("/api/oauth/token")
        .json(json!({ "grant_type": "refresh_token", "client_id": client_id, "refresh_token": refresh }))
        .await
        .assert_json_path("error", "invalid_grant");

    Ok(())
}

#[laravel::test]
async fn denying_or_a_foreign_team_gives_no_code_and_disconnecting_ends_it(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    let team = teams::ops::create_team(&mut user, "Mine", true).await?;
    let mut stranger = User::factory().create().await?;
    let theirs = teams::ops::create_team(&mut stranger, "Theirs", true).await?;
    let client_id = register(&app).await;

    let denied = app
        .post("/oauth/authorize")
        .acting_as(&user)
        .json(json!({ "client_id": client_id, "redirect_uri": REDIRECT, "code_challenge": challenge(), "state": "xyz", "team_id": team.id, "approve": false }))
        .await;
    assert_eq!(
        query_value(&sent_to(&denied), "error").as_deref(),
        Some("access_denied")
    );

    app.post("/oauth/authorize")
        .acting_as(&user)
        .json(json!({ "client_id": client_id, "redirect_uri": REDIRECT, "code_challenge": challenge(), "team_id": theirs.id, "approve": true }))
        .await
        .assert_not_found();

    app.get(authorize_url(&client_id).replace("localhost%3A33418", "evil.example"))
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("domains/access/Authorize")
        .missing("client");

    let code = approved_code(&app, &user, &team.id.to_string(), &client_id).await;
    let tokens = app
        .post("/api/oauth/token")
        .json(json!({ "grant_type": "authorization_code", "client_id": client_id, "code": code, "redirect_uri": REDIRECT, "code_verifier": VERIFIER }))
        .await
        .json();
    let connection = app::domains::access::status::tokens_of(&user).await?;
    assert!(connection[0].browser);
    app.delete(format!("/profile/tokens/{}", connection[0].id))
        .acting_as(&user)
        .await
        .assert_redirect();
    app.post("/api/oauth/token")
        .json(
            json!({ "grant_type": "refresh_token", "client_id": client_id, "refresh_token": tokens["refresh_token"] }),
        )
        .await
        .assert_json_path("error", "invalid_grant");

    Ok(())
}

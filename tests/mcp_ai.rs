use app::domains::documents::{self, DocumentKind, DocumentViewDto};
use app::domains::versioning::VersionBump;
use app::domains::{access, teams};
use app::models::User;
use laravel::testing::prelude::*;

struct Connected {
    user: User,
    team_id: laravel::str::Uuid,
    token: String,
    agreement: DocumentViewDto,
}

async fn connected_user() -> laravel::Result<Connected> {
    let mut user = User::factory().create().await?;
    let team = teams::ops::create_team(&mut user, "Team", true).await?;
    let token = access::ops::issue_token(&user, team.id, "test").await?.plain_token;
    let agreement = documents::ops::create(
        &user,
        team.id,
        DocumentKind::Agreement,
        "Sample",
        app::seeders::sample_blocks(),
    )
    .await?;

    Ok(Connected {
        user,
        team_id: team.id,
        token,
        agreement,
    })
}

fn call(id: i64, tool: &str, arguments: serde_json::Value) -> serde_json::Value {
    json!({ "jsonrpc": "2.0", "id": id, "method": "tools/call", "params": { "name": tool, "arguments": arguments } })
}

#[laravel::test]
async fn the_endpoint_refuses_requests_without_a_valid_token(app: Application) {
    app.post("/api/mcp")
        .json(json!({ "jsonrpc": "2.0", "id": 1, "method": "ping" }))
        .await
        .assert_unauthorized();

    app.post("/api/mcp")
        .token("not-a-real-token")
        .json(json!({ "jsonrpc": "2.0", "id": 1, "method": "ping" }))
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn a_client_can_initialize_and_list_the_tools(app: Application) -> laravel::Result<()> {
    let Connected { token, .. } = connected_user().await?;

    app.post("/api/mcp")
        .token(&token)
        .json(json!({
            "jsonrpc": "2.0", "id": 1, "method": "initialize",
            "params": { "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "test", "version": "1" } }
        }))
        .await
        .assert_ok()
        .assert_json_path("result.protocolVersion", "2025-06-18")
        .assert_json_path("result.serverInfo.name", "contracts");

    app.post("/api/mcp")
        .token(&token)
        .json(json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }))
        .await
        .assert_status(202);

    app.post("/api/mcp")
        .token(&token)
        .json(json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }))
        .await
        .assert_json_path("result.tools.0.name", "list_agreements")
        .assert_json_path("result.tools.3.name", "post_review");

    app.post("/api/mcp")
        .token(&token)
        .json(json!({ "jsonrpc": "2.0", "id": 3, "method": "resources/list" }))
        .await
        .assert_json_path("error.code", -32601);

    Ok(())
}

#[laravel::test]
async fn a_client_reads_the_agreement_and_one_section(app: Application) -> laravel::Result<()> {
    let Connected { token, agreement, .. } = connected_user().await?;

    app.post("/api/mcp")
        .token(&token)
        .json(call(1, "list_agreements", json!({})))
        .await
        .assert_json_path(
            "result.structuredContent.agreements.0.content_hash",
            agreement.content_hash.as_str(),
        );

    app.post("/api/mcp")
        .token(&token)
        .json(call(2, "get_agreement", json!({ "agreement_id": agreement.id })))
        .await
        .assert_json_path("result.isError", false)
        .assert_json_path("result.structuredContent.content_hash", agreement.content_hash.as_str())
        .assert_json_path(
            "result.structuredContent.canonical_text",
            agreement.canonical_text.as_str(),
        );

    app.post("/api/mcp")
        .token(&token)
        .json(call(
            3,
            "get_section",
            json!({ "agreement_id": agreement.id, "section": "2.2" }),
        ))
        .await
        .assert_json_path("result.structuredContent.sections.0.id", "ai-permitted")
        .assert_json_count_at("result.structuredContent.sections", 3);

    Ok(())
}

#[laravel::test]
async fn a_review_is_recorded_against_the_exact_version_it_read(app: Application) -> laravel::Result<()> {
    let Connected { token, agreement, .. } = connected_user().await?;

    app.post("/api/mcp")
        .token(&token)
        .header("user-agent", "claude-code/9.9")
        .json(call(1, "post_review", json!({
            "agreement_id": agreement.id,
            "content_hash": agreement.content_hash,
            "reviewer": "claude-opus-5-5",
            "summary": "Reasonable, but the retention limit is loose.",
            "findings": [
                { "section": "2.2(a)", "severity": "concern", "comment": "Thirty days is long for confidential inputs." },
                { "section": "Section 4", "severity": "info", "comment": "Survival period is standard." }
            ]
        })))
        .await
        .assert_json_path("result.isError", false)
        .assert_json_path("result.structuredContent.findings_recorded", 2);

    app.assert_database_has(
        "reviews",
        json!({
            "version_id": agreement.version_id,
            "reviewer": "claude-opus-5-5",
            "client": "claude-code/9.9",
            "reviewed_hash": agreement.content_hash,
        }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn a_review_of_an_outdated_version_or_unknown_section_is_refused(app: Application) -> laravel::Result<()> {
    let Connected {
        team_id,
        token,
        agreement,
        ..
    } = connected_user().await?;
    let review = |hash: &str, section: &str| {
        call(
            1,
            "post_review",
            json!({
                "agreement_id": agreement.id,
                "content_hash": hash,
                "reviewer": "gpt-test",
                "summary": "Looks fine.",
                "findings": [{ "section": section, "severity": "info", "comment": "Ok." }]
            }),
        )
    };

    app.post("/api/mcp")
        .token(&token)
        .json(review(&agreement.content_hash, "9.9"))
        .await
        .assert_json_path("result.isError", true)
        .assert_json_path_where("result.content.0.text", |text: String| {
            text.contains("no section `9.9`")
        });

    let mut edited = app::seeders::sample_blocks();
    edited.pop();
    documents::ops::revise(team_id, agreement.id, VersionBump::Build, edited).await?;

    app.post("/api/mcp")
        .token(&token)
        .json(review(&agreement.content_hash, "1"))
        .await
        .assert_json_path("result.isError", true)
        .assert_json_path_where("result.content.0.text", |text: String| {
            text.contains("changed since you read it")
        });

    app.assert_database_count("reviews", 0).await;

    Ok(())
}

#[laravel::test]
async fn another_teams_agreement_cannot_be_read(app: Application) -> laravel::Result<()> {
    let Connected { agreement, .. } = connected_user().await?;
    let Connected { token, .. } = connected_user().await?;

    app.post("/api/mcp")
        .token(&token)
        .json(call(1, "get_agreement", json!({ "agreement_id": agreement.id })))
        .await
        .assert_json_path("result.isError", true);

    Ok(())
}

#[laravel::test]
async fn a_token_stops_working_when_its_user_leaves_the_team_or_is_disabled(app: Application) -> laravel::Result<()> {
    let Connected { user, team_id, .. } = connected_user().await?;
    let mut colleague = User::factory().create().await?;
    teams::ops::create_team(&mut colleague, "Colleague", true).await?;
    teams::ops::invite(team_id, &user, &colleague.email, teams::TeamRole::Member).await?;
    let token = access::ops::issue_token(&colleague, team_id, "test").await?.plain_token;
    let ping = json!({ "jsonrpc": "2.0", "id": 1, "method": "ping" });

    app.post("/api/mcp").token(&token).json(ping.clone()).await.assert_ok();

    teams::ops::remove_member(team_id, colleague.id).await?;
    app.post("/api/mcp")
        .token(&token)
        .json(ping.clone())
        .await
        .assert_unauthorized();

    let Connected {
        user: mut disabled,
        token,
        ..
    } = connected_user().await?;
    laravel::model::update!(disabled {
        disabled_at: laravel::now()
    })
    .await?;
    app.post("/api/mcp")
        .token(&token)
        .json(ping)
        .await
        .assert_unauthorized();

    Ok(())
}

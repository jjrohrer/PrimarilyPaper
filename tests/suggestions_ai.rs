use app::domains::documents::blocks::Span;
use app::domains::documents::edits::Edit;
use app::domains::documents::{self, DocumentKind, DocumentViewDto};
use app::domains::suggestions::{self, NewClusterDto, NewSuggestionDto, SuggestionRefusal, SuggestionStatus};
use app::domains::versioning::VersionBump;
use app::domains::{access, teams};
use app::models::User;
use laravel::str::Uuid;
use laravel::testing::prelude::*;

struct Setup {
    owner: User,
    team_id: Uuid,
    agreement: DocumentViewDto,
}

async fn setup() -> laravel::Result<Setup> {
    let mut owner = User::factory().create().await?;
    let team = teams::ops::create_team(&mut owner, "Team", true).await?;
    let agreement = documents::ops::create(
        &owner,
        team.id,
        DocumentKind::Agreement,
        "Sample",
        app::seeders::sample_blocks(),
    )
    .await?;

    Ok(Setup {
        owner,
        team_id: team.id,
        agreement,
    })
}

fn reword(section_id: &str, text: &str) -> NewSuggestionDto {
    NewSuggestionDto {
        edit: Edit::Reword {
            section_id: section_id.to_string(),
            content: vec![Span::Text { text: text.to_string() }],
            heading: None,
        },
        rationale: "Clearer.".to_string(),
    }
}

fn cluster(hash: &str, suggestions: Vec<NewSuggestionDto>) -> NewClusterDto {
    NewClusterDto {
        reviewer: "test-model".to_string(),
        client: "test".to_string(),
        reviewed_hash: hash.to_string(),
        summary: "Some changes.".to_string(),
        suggestions,
    }
}

async fn suggestion_ids(team_id: Uuid, agreement: Uuid) -> laravel::Result<Vec<(Uuid, SuggestionStatus)>> {
    let (_, clusters) = suggestions::status::for_document(team_id, agreement).await?.unwrap();

    Ok(clusters
        .iter()
        .rev()
        .flat_map(|cluster| cluster.suggestions.iter().map(|s| (s.id, s.status)))
        .collect())
}

#[laravel::test]
async fn proposals_are_refused_when_stale_or_broken(_app: Application) -> laravel::Result<()> {
    let Setup { owner, agreement, .. } = setup().await?;

    let stale = suggestions::ops::propose(&owner, &agreement, cluster("0000", vec![reword("term", "x")])).await?;
    assert!(matches!(stale, Err(SuggestionRefusal::StaleHash { .. })));

    let unknown = suggestions::ops::propose(
        &owner,
        &agreement,
        cluster(&agreement.content_hash, vec![reword("no-such-section", "x")]),
    )
    .await?;
    assert!(matches!(unknown, Err(SuggestionRefusal::Invalid { position: 1, .. })));

    let empty = suggestions::ops::propose(&owner, &agreement, cluster(&agreement.content_hash, vec![])).await?;
    assert_eq!(empty, Err(SuggestionRefusal::Empty));

    Ok(())
}

#[laravel::test]
async fn accepting_a_cluster_saves_one_new_version_with_every_change(_app: Application) -> laravel::Result<()> {
    let Setup {
        owner,
        team_id,
        agreement,
    } = setup().await?;
    suggestions::ops::propose(
        &owner,
        &agreement,
        app::seeders::sample_cluster(&agreement.content_hash),
    )
    .await?
    .unwrap();
    let ids: Vec<Uuid> = suggestion_ids(team_id, agreement.id)
        .await?
        .into_iter()
        .map(|(id, _)| id)
        .collect();

    let revised = suggestions::ops::accept(team_id, agreement.id, &owner, &ids)
        .await?
        .unwrap();

    assert_eq!(revised.version, "0.1.1");
    assert!(revised.canonical_text.contains("deletes inputs within thirty days"));
    assert!(revised.find_section("def-purpose").is_none());
    assert_eq!(
        revised
            .find_section("confidentiality")
            .and_then(|s| s.parent_id.clone()),
        Some("ai-use".to_string())
    );
    assert!(
        suggestion_ids(team_id, agreement.id)
            .await?
            .iter()
            .all(|(_, status)| *status == SuggestionStatus::Accepted)
    );

    // (ai) The person who accepted is the author; the AI that proposed it is named alongside.
    let history = documents::status::section_history(team_id, agreement.id, "ai-permitted-retention")
        .await?
        .unwrap();
    assert_eq!(history[0].number, "0.1.1");
    assert_eq!(history[0].author.as_deref(), Some(owner.name.as_str()));
    assert_eq!(history[0].proposed_by.as_deref(), Some("claude-code · claude-opus-5-5"));
    let summary = history[0].summary.clone().unwrap_or_default();
    assert!(summary.starts_with("Accepted 3 AI suggestions: "), "{summary}");
    assert_eq!(history[1].proposed_by, None, "the version a person created");

    Ok(())
}

#[laravel::test]
async fn accepting_one_suggestion_supersedes_competing_ones_for_that_section(_app: Application) -> laravel::Result<()> {
    let Setup {
        owner,
        team_id,
        agreement,
    } = setup().await?;
    let hash = &agreement.content_hash;
    suggestions::ops::propose(
        &owner,
        &agreement,
        cluster(hash, vec![reword("term", "First wording.")]),
    )
    .await?
    .unwrap();
    suggestions::ops::propose(
        &owner,
        &agreement,
        cluster(hash, vec![reword("term", "Second wording.")]),
    )
    .await?
    .unwrap();
    let ids = suggestion_ids(team_id, agreement.id).await?;

    suggestions::ops::accept(team_id, agreement.id, &owner, &[ids[0].0])
        .await?
        .unwrap();

    let statuses: Vec<SuggestionStatus> = suggestion_ids(team_id, agreement.id)
        .await?
        .into_iter()
        .map(|(_, status)| status)
        .collect();
    assert_eq!(statuses, [SuggestionStatus::Accepted, SuggestionStatus::Superseded]);

    let again = suggestions::ops::accept(team_id, agreement.id, &owner, &[ids[1].0]).await?;
    assert_eq!(
        again.map(|view| view.version),
        Err(SuggestionRefusal::NotOpen("superseded".to_string()))
    );

    Ok(())
}

#[laravel::test]
async fn a_suggestion_is_blocked_when_its_section_changed_since(_app: Application) -> laravel::Result<()> {
    let Setup {
        owner,
        team_id,
        agreement,
    } = setup().await?;
    suggestions::ops::propose(
        &owner,
        &agreement,
        cluster(&agreement.content_hash, vec![reword("term", "AI suggestion.")]),
    )
    .await?
    .unwrap();

    let mut edited = documents::status::blocks_at(agreement.version_id).await?.unwrap();
    edited.iter_mut().find(|block| block.id == "term").unwrap().content = vec![Span::Text {
        text: "A person's own edit.".to_string(),
    }];
    documents::ops::revise(team_id, agreement.id, VersionBump::Build, edited)
        .await?
        .unwrap();

    let ids = suggestion_ids(team_id, agreement.id).await?;
    let outcome = suggestions::ops::accept(team_id, agreement.id, &owner, &[ids[0].0]).await?;

    assert_eq!(
        outcome.map(|view| view.version),
        Err(SuggestionRefusal::ChangedSince {
            section: "Section 4".to_string()
        })
    );

    Ok(())
}

#[laravel::test]
async fn members_review_and_decide_on_the_page_and_strangers_cannot(app: Application) -> laravel::Result<()> {
    let Setup {
        owner,
        team_id,
        agreement,
    } = setup().await?;
    let mut stranger = User::factory().create().await?;
    teams::ops::create_team(&mut stranger, "Elsewhere", true).await?;
    suggestions::ops::propose(
        &owner,
        &agreement,
        app::seeders::sample_cluster(&agreement.content_hash),
    )
    .await?
    .unwrap();
    let url = format!("/agreements/{}/suggestions", agreement.id);

    app.get(&url)
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .component("domains/suggestions/Index")
        .has_count("clusters", 1)
        .equals("clusters.0.open_count", 3)
        .equals("clusters.0.suggestions.0.words.0.text", "the tool's provider")
        .equals("clusters.0.suggestions.1.moves_to", "Section 2.3");
    app.get(&url).acting_as(&stranger).await.assert_not_found();

    let (_, clusters) = suggestions::status::for_document(team_id, agreement.id).await?.unwrap();
    let cluster_url = format!("/agreements/{}/clusters/{}", agreement.id, clusters[0].id);

    app.put(&cluster_url)
        .acting_as(&stranger)
        .json(json!({ "decision": "accept" }))
        .await
        .assert_not_found();
    app.post(format!("{cluster_url}/comments"))
        .acting_as(&owner)
        .json(json!({ "body": "Why delete Purpose?" }))
        .await
        .assert_redirect();
    app.put(&cluster_url)
        .acting_as(&owner)
        .json(json!({ "decision": "reject" }))
        .await
        .assert_redirect();

    let (current, clusters) = suggestions::status::for_document(team_id, agreement.id).await?.unwrap();
    assert_eq!(current.version, "0.1.0");
    assert_eq!(clusters[0].open_count, 0);
    assert_eq!(clusters[0].comments[0].body, "Why delete Purpose?");

    Ok(())
}

#[laravel::test]
async fn an_ai_suggests_lists_and_answers_comments_over_mcp(app: Application) -> laravel::Result<()> {
    let Setup {
        owner,
        team_id,
        agreement,
    } = setup().await?;
    let token = access::ops::issue_token(&owner, team_id, "test").await?.plain_token;
    let call = |id: i64, tool: &str, arguments: serde_json::Value| json!({ "jsonrpc": "2.0", "id": id, "method": "tools/call", "params": { "name": tool, "arguments": arguments } });

    let proposed = app
        .post("/api/mcp")
        .token(&token)
        .json(call(
            1,
            "suggest_changes",
            json!({
                "agreement_id": agreement.id,
                "content_hash": agreement.content_hash,
                "reviewer": "test-model",
                "summary": "Shorter term clause.",
                "suggestions": [
                    { "kind": "reword", "section": "4", "text": "The obligations in {{2}} survive for two years.", "rationale": "Shorter." },
                    { "kind": "move", "section": "1.2", "where": "before", "target": "1.1", "rationale": "Alphabetical." }
                ]
            }),
        ))
        .await;
    proposed.assert_ok().assert_json_path("result.isError", false);
    let cluster_id = proposed.json()["result"]["structuredContent"]["cluster_id"]
        .as_str()
        .unwrap()
        .to_owned();

    app.post("/api/mcp")
        .token(&token)
        .json(call(
            2,
            "suggest_changes",
            json!({
                "agreement_id": agreement.id, "content_hash": agreement.content_hash, "reviewer": "m", "summary": "s",
                "suggestions": [{ "kind": "reword", "section": "4", "text": "See {{9.9}}.", "rationale": "r" }]
            }),
        ))
        .await
        .assert_json_path("result.isError", true);

    app.post("/api/mcp")
        .token(&token)
        .json(call(
            3,
            "comment_on_cluster",
            json!({ "agreement_id": agreement.id, "cluster_id": cluster_id, "reviewer": "test-model", "body": "Two years matches the MNDA." }),
        ))
        .await
        .assert_json_path("result.isError", false);

    app.post("/api/mcp")
        .token(&token)
        .json(call(4, "list_suggestions", json!({ "agreement_id": agreement.id })))
        .await
        .assert_json_path("result.structuredContent.clusters.0.open_count", 2)
        .assert_json_path(
            "result.structuredContent.clusters.0.suggestions.0.words.1.change",
            "removed",
        )
        .assert_json_path(
            "result.structuredContent.clusters.0.comments.0.body",
            "Two years matches the MNDA.",
        );

    Ok(())
}

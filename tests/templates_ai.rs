use app::domains::documents::blocks;
use app::domains::{documents, teams, templates};
use app::models::User;
use laravel::testing::prelude::*;
use serde_json::json;

#[test]
fn every_template_compiles_and_credits_its_source() {
    let all = templates::status::all().unwrap();
    assert!(all.len() >= 7);
    for template in all {
        let (summary, tree) = templates::status::find(&template.slug).unwrap().unwrap();
        let compiled = blocks::compile(&tree).unwrap_or_else(|problems| panic!("{}: {problems}", summary.slug));
        assert!(summary.clauses > 5, "{} has too few clauses", summary.slug);
        assert!(
            compiled.canonical_text.contains("Creative Commons Attribution 4.0"),
            "{} must credit its licence",
            summary.slug
        );
    }
}

#[laravel::test]
async fn a_new_account_starts_an_agreement_from_a_template(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    let team = teams::ops::create_team(&mut user, "Mine", true).await?;

    app.get("/templates")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("domains/templates/Index")
        .equals("templates.0.slug", "common-paper-mutual-nda");
    app.get("/templates/common-paper-cloud-service-agreement")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("preview.template.publisher", "Common Paper")
        .equals("preview.sections.1.kind", "field")
        .equals("preview.sections.1.heading", "Provider");
    app.get("/templates?preview=common-paper-mutual-nda")
        .acting_as(&user)
        .await
        .assert_inertia()
        .reload_only(&["preview"])
        .await
        .equals("preview.template.slug", "common-paper-mutual-nda")
        .equals("preview.sections.1.kind", "field");
    app.get("/templates/no-such-template")
        .acting_as(&user)
        .await
        .assert_not_found();

    app.post("/templates/common-paper-mutual-nda/agreements")
        .acting_as(&user)
        .form([("name", "Acme – Mutual NDA")])
        .await
        .assert_redirect();
    let list = documents::status::list_for_team(team.id).await?;
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].title, "Acme – Mutual NDA");
    let history = documents::status::section_history(team.id, list[0].id, "s1")
        .await?
        .unwrap();
    assert_eq!(
        history[0].summary.as_deref(),
        Some("Started from the Common Paper Mutual Non-Disclosure Agreement (CC BY 4.0)")
    );

    app.post("/templates/blank/agreements")
        .acting_as(&user)
        .form([("name", "Our own terms")])
        .await
        .assert_redirect();
    assert_eq!(documents::status::list_for_team(team.id).await?.len(), 2);

    Ok(())
}

#[laravel::test]
async fn agreements_can_be_renamed_archived_and_restored(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    let team = teams::ops::create_team(&mut user, "Mine", true).await?;
    let mut stranger = User::factory().create().await?;
    teams::ops::create_team(&mut stranger, "Theirs", true).await?;
    app.post("/templates/common-paper-mutual-nda/agreements")
        .acting_as(&user)
        .form([("name", "Draft NDA")])
        .await
        .assert_redirect();
    let id = documents::status::list_for_team(team.id).await?[0].id;

    app.put(format!("/agreements/{id}"))
        .acting_as(&stranger)
        .form([("name", "Mine now")])
        .await
        .assert_not_found();
    app.put(format!("/agreements/{id}"))
        .acting_as(&user)
        .form([("name", "Acme – Mutual NDA")])
        .await
        .assert_redirect();
    let renamed = documents::status::current_in_team(team.id, id).await?.unwrap();
    assert_eq!(renamed.title, "Acme – Mutual NDA");
    assert_eq!(renamed.version, "0.1.1");
    assert!(renamed.canonical_text.contains("Acme – Mutual NDA"));
    assert!(!renamed.canonical_text.contains("Draft NDA"));

    app.post(format!("/agreements/{id}/archive"))
        .acting_as(&stranger)
        .await
        .assert_not_found();
    app.post(format!("/agreements/{id}/archive"))
        .acting_as(&user)
        .await
        .assert_redirect();
    assert!(documents::status::list_for_team(team.id).await?.is_empty());
    app.get("/agreements")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("agreements", 0)
        .equals("archived.0.title", "Acme – Mutual NDA");

    app.delete(format!("/agreements/{id}/archive"))
        .acting_as(&user)
        .await
        .assert_redirect();
    assert_eq!(documents::status::list_for_team(team.id).await?.len(), 1);

    Ok(())
}

#[test]
fn cover_page_fields_print_by_name_and_stay_at_the_top_level() {
    let field = |id: &str, name: Option<&str>, value: &str| blocks::Block {
        id: id.into(),
        kind: blocks::BlockKind::Field,
        heading: name.map(Into::into),
        content: if value.is_empty() {
            vec![]
        } else {
            vec![blocks::Span::Text { text: value.into() }]
        },
        children: vec![],
        amends: None,
    };
    let clause = |children| blocks::Block {
        id: "c".into(),
        kind: blocks::BlockKind::Clause,
        heading: None,
        content: vec![blocks::Span::Text { text: "Terms.".into() }],
        children,
        amends: None,
    };

    let compiled = blocks::compile(&[
        field("law", Some("Governing Law"), "Delaware"),
        field("date", Some("Effective Date"), ""),
        clause(vec![]),
    ])
    .unwrap();
    assert!(
        compiled
            .canonical_text
            .starts_with("Governing Law: Delaware\n\nEffective Date:\n\n1. Terms.")
    );
    assert_eq!(compiled.sections[0].label, None);

    for bad in [
        vec![field("law", None, "Delaware")],
        vec![clause(vec![field("law", Some("Governing Law"), "Delaware")])],
    ] {
        let problems = blocks::compile(&bad).unwrap_err();
        assert!(matches!(problems.0[0], blocks::Problem::BadField(_)), "{problems}");
    }
}

#[laravel::test]
async fn a_cover_page_field_is_filled_in_as_a_draft(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    let team = teams::ops::create_team(&mut user, "Mine", true).await?;
    app.post("/templates/common-paper-mutual-nda/agreements")
        .acting_as(&user)
        .form([("name", "Acme NDA")])
        .await
        .assert_redirect();
    let agreement = documents::status::list_for_team(team.id).await?.remove(0);
    let view = documents::status::current_in_team(team.id, agreement.id)
        .await?
        .unwrap();
    assert!(
        view.canonical_text
            .contains("Purpose: Evaluating whether to enter into a business relationship")
    );
    assert!(view.canonical_text.contains("Governing Law:\n"));

    let mut tree = documents::status::blocks_at(view.version_id).await?.unwrap();
    let law = tree.iter_mut().find(|block| block.id == "cover-governing-law").unwrap();
    law.content = vec![blocks::Span::Text {
        text: "Delaware".into(),
    }];
    app.post(format!("/agreements/{}/drafts", agreement.id))
        .acting_as(&user)
        .json(json!({
            "base_version_id": view.version_id,
            "blocks": serde_json::to_string(&tree).unwrap(),
            "summary": "Cover Page: Governing Law set",
        }))
        .await
        .assert_redirect();

    let saved = documents::status::current_in_team(team.id, agreement.id)
        .await?
        .unwrap();
    assert_eq!(saved.version, "0.1.1");
    assert!(saved.canonical_text.contains("Governing Law: Delaware"));
    let history = documents::status::section_history(team.id, agreement.id, "cover-governing-law")
        .await?
        .unwrap();
    assert_eq!(history[0].summary.as_deref(), Some("Cover Page: Governing Law set"));

    Ok(())
}

#[test]
fn no_template_loses_words_in_conversion() {
    // (ai) The converter once stripped Markdown autolinks (<https://…>) as if they were HTML tags, leaving the CSA's
    // definition of "Standard Terms" ending "posted at ." in every agreement made from it.
    // (ai) A space before punctuation is where words went missing.
    let dangling = regex::Regex::new(r"\w\s+[.,;:]").unwrap();
    for template in templates::status::all().unwrap() {
        let (_, tree) = templates::status::find(&template.slug).unwrap().unwrap();
        let text = blocks::compile(&tree).unwrap().canonical_text;
        let found: Vec<&str> = dangling.find_iter(&text).map(|found| found.as_str()).collect();
        assert!(found.is_empty(), "{}: {found:?}", template.slug);
    }
    let (_, csa) = templates::status::find("common-paper-cloud-service-agreement")
        .unwrap()
        .unwrap();
    assert!(
        blocks::compile(&csa)
            .unwrap()
            .canonical_text
            .contains("posted at https://commonpaper.com/standards/cloud-service-agreement/3.0/.")
    );
}

#[test]
fn an_agreement_made_before_the_conversion_fix_still_checks_as_the_standard() {
    let (_, mut csa) = templates::status::find("common-paper-cloud-service-agreement")
        .unwrap()
        .unwrap();
    let name = "Common Paper Cloud Service Agreement";
    let fixed = blocks::compile(&csa).unwrap().canonical_text;
    assert!(
        templates::status::check_standard(Some(name), &fixed)
            .unwrap()
            .unwrap()
            .matches
    );

    // (ai) As the earlier import read: the address dropped.
    let before = serde_json::to_string(&csa)
        .unwrap()
        .replace(" https://commonpaper.com/standards/cloud-service-agreement/3.0/.", " .");
    csa = serde_json::from_str(&before).unwrap();
    let earlier = blocks::compile(&csa).unwrap().canonical_text;
    assert_ne!(earlier, fixed);
    assert!(
        templates::status::check_standard(Some(name), &earlier)
            .unwrap()
            .unwrap()
            .matches
    );

    // (ai) Any other edit still doesn't.
    let edited = earlier.replacen("Feedback", "Suggestions", 1);
    assert!(
        !templates::status::check_standard(Some(name), &edited)
            .unwrap()
            .unwrap()
            .matches
    );
}

#[laravel::test]
async fn a_blank_agreement_starts_with_an_empty_clause_and_no_heading(app: Application) -> laravel::Result<()> {
    // (ai) Editor review ED-6/16: the sample sentence and the "Purpose" heading used to be real text and got saved.
    let mut user = User::factory().create().await?;
    let team = teams::ops::create_team(&mut user, "Mine", true).await?;
    app.post("/templates/blank/agreements")
        .acting_as(&user)
        .form([("name", "Blank one")])
        .await
        .assert_redirect();
    let id = documents::status::list_for_team(team.id).await?[0].id;
    let view = documents::status::current_in_team(team.id, id).await?.unwrap();
    let clause = view
        .sections
        .iter()
        .find(|section| section.kind == app::domains::documents::blocks::BlockKind::Clause)
        .unwrap();
    assert_eq!(clause.heading, None);
    assert_eq!(clause.text.trim(), "");

    Ok(())
}

#[test]
fn service_agreements_have_room_for_the_product_the_fees_and_where_notices_go() {
    // (ai) Lawyer round 4, item 4: the CSA published as a SaaS contract with no price and no notice address.
    let fields = |slug: &str| -> Vec<String> {
        let (_, tree) = templates::status::find(slug).unwrap().unwrap();
        tree.into_iter()
            .filter(|block| block.kind == blocks::BlockKind::Field)
            .filter_map(|block| block.heading)
            .collect()
    };
    let csa = fields("common-paper-cloud-service-agreement");
    for wanted in [
        "Cloud Service",
        "Fees",
        "Payment Process",
        "Provider Notice Address",
        "Customer Notice Address",
    ] {
        assert!(csa.iter().any(|field| field == wanted), "CSA lacks {wanted}");
    }
    let psa = fields("common-paper-professional-services-agreement");
    for wanted in ["Fees", "Payment Period", "Deliverables", "Customer Notice Address"] {
        assert!(psa.iter().any(|field| field == wanted), "PSA lacks {wanted}");
    }
    for slug in ["common-paper-pilot-agreement", "common-paper-design-partner-agreement"] {
        assert!(
            fields(slug).iter().any(|field| field == "Provider Notice Address"),
            "{slug} lacks a notice address per party"
        );
    }
}

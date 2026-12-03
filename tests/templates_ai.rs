use app::domains::documents::blocks;
use app::domains::{documents, teams, templates};
use app::models::User;
use laravel::testing::prelude::*;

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
        .equals("preview.sections.1.label", "1.");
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

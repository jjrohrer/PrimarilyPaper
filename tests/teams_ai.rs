use app::domains::teams;
use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn owners_invite_people_and_members_cannot(app: Application) -> laravel::Result<()> {
    let mut owner = User::factory().create().await?;
    let mut existing = User::factory().create().await?;
    let team = teams::ops::create_team(&mut owner, "Shared", false).await?;
    teams::ops::create_team(&mut existing, "Theirs", true).await?;

    app.post(format!("/teams/{}/members", team.id))
        .acting_as(&owner)
        .form([("email", existing.email.as_str()), ("role", "member")])
        .await
        .assert_redirect();
    app.post(format!("/teams/{}/members", team.id))
        .acting_as(&owner)
        .form([("email", "later@example.com"), ("role", "member")])
        .await
        .assert_redirect();

    assert!(teams::status::role_in(&existing, team.id).await?.is_some());
    app.assert_database_has(
        "team_invitations",
        json!({ "team_id": team.id, "email": "later@example.com" }),
    )
    .await;

    app.post(format!("/teams/{}/members", team.id))
        .acting_as(&existing)
        .form([("email", "someone@example.com"), ("role", "member")])
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn outsiders_cannot_see_a_team_and_members_can_switch_to_it(app: Application) -> laravel::Result<()> {
    let mut owner = User::factory().create().await?;
    let mut member = User::factory().create().await?;
    let outsider = User::factory().create().await?;
    let team = teams::ops::create_team(&mut owner, "Shared", false).await?;
    teams::ops::create_team(&mut member, "Theirs", true).await?;
    teams::ops::invite(team.id, &owner, &member.email, teams::TeamRole::Member).await?;

    app.get(format!("/teams/{}", team.id))
        .acting_as(&outsider)
        .await
        .assert_not_found();
    app.put(format!("/teams/{}/current", team.id))
        .acting_as(&outsider)
        .await
        .assert_not_found();

    app.get(format!("/teams/{}", team.id))
        .acting_as(&member)
        .await
        .assert_inertia()
        .component("domains/teams/Show")
        .has_count("members", 2);
    app.put(format!("/teams/{}/current", team.id))
        .acting_as(&member)
        .await
        .assert_redirect();
    assert_eq!(User::find_or_fail(member.id).await?.current_team_id, Some(team.id));

    Ok(())
}

#[laravel::test]
async fn the_owner_cannot_be_removed(app: Application) -> laravel::Result<()> {
    let mut owner = User::factory().create().await?;
    let team = teams::ops::create_team(&mut owner, "Shared", false).await?;

    app.delete(format!("/teams/{}/members/{}", team.id, owner.id))
        .acting_as(&owner)
        .await
        .assert_redirect();

    assert!(teams::status::role_in(&owner, team.id).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn the_switch_team_page_lists_your_teams(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    let first = teams::ops::create_team(&mut user, "First", true).await?;
    teams::ops::create_team(&mut user, "Second", false).await?;

    app.get("/switch-team")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("domains/teams/Switch")
        .has_count("teams", 2)
        .equals("current_team.name", "Second");

    app.put(format!("/teams/{}/current", first.id))
        .acting_as(&user)
        .await
        .assert_redirect();
    let user = User::find(user.id).await?.unwrap();
    app.get("/switch-team")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("current_team.name", "First");

    Ok(())
}

use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("teams", |table| {
            table.uuid("id").primary();
            table.string("name");
            table.boolean("personal").default(false);
            table.foreign_id("owner_id").references("users").cascade_on_delete();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("team_members", |table| {
            table.id();
            table.foreign_uuid("team_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("role");
            table.timestamps();

            table.unique(["team_id", "user_id"]);
        })
        .await?;

    tx.schema()
        .create("team_invitations", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("team_id").constrained().cascade_on_delete();
            table.string("email");
            table.string("role");
            table.foreign_id("invited_by").references("users").cascade_on_delete();
            table.timestamps();

            table.unique(["team_id", "email"]);
        })
        .await?;

    tx.schema()
        .create("api_tokens", |table| {
            table.uuid("id").primary();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_uuid("team_id").constrained().cascade_on_delete();
            table.string("name");
            table.string("token_hash").length(64).unique();
            table.timestamp("last_used_at").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .alter("users", |table| {
            table.boolean("is_admin").default(false);
            table.timestamp("disabled_at").nullable();
            table.foreign_uuid("current_team_id").nullable().references("teams").null_on_delete();
            table.drop_column("api_token");
        })
        .await?;

    tx.schema()
        .alter("documents", |table| {
            table.foreign_uuid("team_id").nullable().references("teams").cascade_on_delete();
        })
        .await?;

    // (ai) Existing users each get a personal team that owns the documents they created...
    db::query!(
        tx,
        "INSERT INTO teams (id, name, personal, owner_id, created_at, updated_at)
         SELECT gen_random_uuid(), name || '''s team', true, id, now(), now() FROM users"
    )
    .update()
    .await?;
    db::query!(
        tx,
        "INSERT INTO team_members (team_id, user_id, role, created_at, updated_at)
         SELECT id, owner_id, 'owner', now(), now() FROM teams"
    )
    .update()
    .await?;
    db::query!(tx, "UPDATE users SET current_team_id = teams.id FROM teams WHERE teams.owner_id = users.id")
        .update()
        .await?;
    db::query!(tx, "UPDATE documents SET team_id = teams.id FROM teams WHERE teams.owner_id = documents.user_id")
        .update()
        .await?;

    Ok(())
}

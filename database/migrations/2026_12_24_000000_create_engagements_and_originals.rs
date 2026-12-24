use laravel::db::AnyTransaction;

/// (ai) Engagements group a team's agreements by client, employee or contractor. An original is an old contract's
/// file exactly as uploaded (kept in the database so it survives deploys), with its fingerprint from the moment it
/// arrived and who checked the agreement converted from it.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("engagements", |table| {
            table.uuid("id").primary();
            table.uuid("team_id");
            table.string("name");
            table.timestamps();

            table.index(["team_id"]);
        })
        .await?;

    tx.schema()
        .alter("documents", |table| {
            table.uuid("engagement_id").nullable();
            table.index(["engagement_id"]);
        })
        .await?;

    tx.schema()
        .create("originals", |table| {
            table.uuid("id").primary();
            table.uuid("team_id");
            table.foreign_uuid("document_id").constrained().cascade_on_delete();
            table.string("file_name");
            table.string("format");
            table.big_integer("size");
            table.string("sha256").length(64);
            table.binary("contents");
            table.foreign_id("uploaded_by").references("users").cascade_on_delete();
            table.timestamp("checked_at").nullable();
            table.foreign_id("checked_by").nullable().references("users").null_on_delete();
            table.timestamps();

            table.index(["document_id"]);
        })
        .await
}

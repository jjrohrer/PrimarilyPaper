use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("documents", |table| {
            table.uuid("id").primary();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("kind");
            table.string("title");
            table.timestamps();

            table.index(["user_id", "kind"]);
        })
        .await?;

    tx.schema()
        .create("versions", |table| {
            table.uuid("id").primary();
            table.string("versionable_type");
            table.uuid("versionable_id");
            table.integer("major");
            table.integer("minor");
            table.integer("build");
            table.string("status");
            table.jsonb("snapshot");
            table.text("canonical_text");
            table.string("content_hash").length(64);
            table.timestamps();

            table.unique(["versionable_type", "versionable_id", "major", "minor", "build"]);
        })
        .await?;

    tx.schema()
        .create("reviews", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("version_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("reviewer");
            table.string("client");
            table.string("reviewed_hash").length(64);
            table.text("summary");
            table.jsonb("findings");
            table.timestamps();
        })
        .await
}

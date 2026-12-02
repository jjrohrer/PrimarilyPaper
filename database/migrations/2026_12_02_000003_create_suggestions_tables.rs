use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("suggestion_clusters", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("document_id").constrained().cascade_on_delete();
            table.foreign_uuid("base_version_id").references("versions").cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("reviewer");
            table.string("client");
            table.text("summary");
            table.timestamps();

            table.index(["document_id", "created_at"]);
        })
        .await?;

    tx.schema()
        .create("suggestions", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("suggestion_cluster_id").constrained().cascade_on_delete();
            table.integer("position");
            table.jsonb("edit");
            table.text("rationale");
            table.string("status");
            table.uuid("result_version_id").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("cluster_comments", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("suggestion_cluster_id").constrained().cascade_on_delete();
            table.string("author");
            table.text("body");
            table.timestamps();
        })
        .await
}

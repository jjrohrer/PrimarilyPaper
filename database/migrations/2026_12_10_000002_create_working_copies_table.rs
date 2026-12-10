use laravel::db::AnyTransaction;

/// (ai) What someone is typing in the editor and hasn't committed yet: one section's text, overwritten as they type
/// and recovered if the page closes first. Not a version: nobody else sees it, and it goes once their draft saves.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("working_copies", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("document_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.uuid("base_version_id");
            table.string("block_id");
            table.jsonb("edit");
            table.timestamps();

            table.unique(["document_id", "user_id"]);
        })
        .await
}

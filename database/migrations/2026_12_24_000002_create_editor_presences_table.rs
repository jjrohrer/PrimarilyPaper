use laravel::db::AnyTransaction;

/// (ai) Who has an agreement open in the editor right now: one row per open tab, refreshed every few seconds and
/// ignored once it goes quiet. `block_id` is the section they have open, if any.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("editor_presences", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("document_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.uuid("tab");
            table.string("block_id").nullable();
            table.timestamps();

            table.unique(["document_id", "user_id", "tab"]);
        })
        .await
}

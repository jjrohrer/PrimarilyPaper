use laravel::db::AnyTransaction;

/// (ai) Why a suggestion wasn't accepted, kept on the suggestion itself so the reviewer reads it beside the proposal
/// it answers, not in a separate thread.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("suggestions", |table| {
            table.text("decision_reason").nullable();
        })
        .await
}

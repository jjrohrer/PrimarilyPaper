use laravel::db::AnyTransaction;

/// (ai) The signing log: a completed request keeps its signature record exactly as sent, its place in the
/// agreement's log, the previous record's SHA-256 (named inside the record), and its own SHA-256.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("signature_requests", |table| {
            table.text("record").nullable();
            table.integer("record_number").nullable();
            table.string("previous_record_hash").nullable();
            table.string("record_hash").nullable();
        })
        .await
}

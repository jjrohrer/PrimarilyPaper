use laravel::db::AnyTransaction;

/// (ai) The publisher's note on a published version: what changed and why, for the other side reading the redline.
/// Not part of the agreement's text, so not hashed or signed.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("versions", |table| {
            table.text("note").nullable();
        })
        .await
}

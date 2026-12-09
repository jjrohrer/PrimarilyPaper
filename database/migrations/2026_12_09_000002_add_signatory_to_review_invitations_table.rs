use laravel::db::AnyTransaction;

/// (ai) Who the reviewer says will sign for their side (counsel often reviews and someone else signs), so the
/// sender's signer form can start from it.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("review_invitations", |table| {
            table.string("signatory_name").nullable();
            table.string("signatory_email").nullable();
            table.string("signatory_title").nullable();
        })
        .await
}

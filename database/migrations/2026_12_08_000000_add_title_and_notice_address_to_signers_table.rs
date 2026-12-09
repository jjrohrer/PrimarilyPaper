use laravel::db::AnyTransaction;

/// (ai) A signer's title (their authority to sign for a company: "CEO") and the address notices under the agreement
/// go to, both shown in the signature block and the signature record.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("signers", |table| {
            table.string("title").nullable();
            table.text("notice_address").nullable();
        })
        .await
}

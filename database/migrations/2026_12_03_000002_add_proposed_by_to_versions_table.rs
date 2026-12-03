use laravel::db::AnyTransaction;

/// (ai) Which AI proposed a version's change ("claude-code · claude-opus-5-5"), when a person accepted an AI
/// suggestion. The author stays the person who accepted it: they are responsible for it.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("versions", |table| {
            table.string("proposed_by").nullable();
        })
        .await
}

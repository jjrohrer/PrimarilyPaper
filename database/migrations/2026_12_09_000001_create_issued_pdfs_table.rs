use laravel::db::AnyTransaction;

/// (ai) Every PDF the app hands out, by the SHA-256 of its bytes, so anyone holding one can ask "is this exact file one
/// you issued?". A changed glyph, a covered word or an added image changes the bytes, which text checks can't see.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("issued_pdfs", |table| {
            table.uuid("id").primary();
            table.string("sha256").unique();
            table.uuid("document_id").index();
            table.string("version");
            table.string("content_hash");
            table.boolean("signed");
            table.integer("record_number").nullable();
            table.timestamps();
        })
        .await
}

use laravel::db::AnyTransaction;

/// (ai) Counterparty review: the other side is invited, by an emailed link, to read one published version and
/// propose changes before anyone signs. Only the SHA-256 of the link's token is stored. Their proposals become a
/// suggestion cluster the sender accepts or rejects; the invitation keeps their latest answer.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("review_invitations", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("team_id").constrained().cascade_on_delete();
            table.foreign_uuid("document_id").constrained().cascade_on_delete();
            table.foreign_uuid("version_id").constrained().cascade_on_delete();
            table.string("version");
            table.string("content_hash").length(64);
            table.string("title");
            table.foreign_id("invited_by").references("users").cascade_on_delete();
            table.string("name");
            table.string("email");
            table.string("organization").nullable();
            table.text("message").nullable();
            table.string("token_hash").length(64).unique();
            table.timestamp("viewed_at").nullable();
            table.timestamp("responded_at").nullable();
            table.boolean("ready_to_sign").default(false);
            table.integer("proposals").default(0);
            table.text("response").nullable();
            table.timestamps();

            table.index(["document_id", "created_at"]);
        })
        .await
}

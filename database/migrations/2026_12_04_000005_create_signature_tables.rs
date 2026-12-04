use laravel::db::AnyTransaction;

/// (ai) Signing. A signature request pins one published version of an agreement (its id, number and SHA-256) and
/// names who signs it. Each signer gets an emailed link; only the SHA-256 of the link's token is stored. Signing
/// records the typed name, when, and the IP address and browser it came from, as e-signature laws expect.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("signature_requests", |table| {
            table.uuid("id").primary();
            table.foreign_uuid("team_id").constrained().cascade_on_delete();
            table.foreign_uuid("document_id").constrained().cascade_on_delete();
            table.foreign_uuid("version_id").constrained().cascade_on_delete();
            table.string("version");
            table.string("content_hash").length(64);
            table.string("title");
            table.foreign_id("sent_by").references("users").cascade_on_delete();
            table.timestamp("completed_at").nullable();
            table.timestamp("declined_at").nullable();
            table.timestamp("cancelled_at").nullable();
            table.timestamps();

            table.index(["document_id", "created_at"]);
        })
        .await?;

    tx.schema()
        .create("signers", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("signature_request_id")
                .constrained()
                .cascade_on_delete();
            table.integer("position");
            table.string("party");
            table.string("organization").nullable();
            table.string("name");
            table.string("email");
            table.string("token_hash").length(64).unique();
            table.timestamp("viewed_at").nullable();
            table.timestamp("signed_at").nullable();
            table.string("signed_name").nullable();
            table.string("signed_ip").nullable();
            table.text("signed_user_agent").nullable();
            table.timestamp("declined_at").nullable();
            table.text("decline_reason").nullable();
            table.timestamps();
        })
        .await
}

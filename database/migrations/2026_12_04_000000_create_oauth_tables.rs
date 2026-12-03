use laravel::db::AnyTransaction;

/// (ai) Browser sign-in for MCP (OAuth 2.1 with PKCE). An MCP client registers itself (`oauth_clients`), a person
/// approves it in the browser (`oauth_codes`, single-use, minutes long), and the client swaps the code for an
/// access token (an ordinary `api_tokens` row that expires) and a refresh token that renews it. Codes and tokens
/// are stored only as SHA-256, like API tokens.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("oauth_clients", |table| {
            table.uuid("id").primary();
            table.string("name");
            table.text("redirect_uris");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .alter("api_tokens", |table| {
            table.timestamp("expires_at").nullable();
            table
                .foreign_uuid("oauth_client_id")
                .nullable()
                .references("oauth_clients")
                .cascade_on_delete();
        })
        .await?;

    tx.schema()
        .create("oauth_codes", |table| {
            table.uuid("id").primary();
            table.string("code_hash").length(64).unique();
            table
                .foreign_uuid("oauth_client_id")
                .references("oauth_clients")
                .cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_uuid("team_id").constrained().cascade_on_delete();
            table.text("redirect_uri");
            table.string("code_challenge");
            table.timestamp("expires_at");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("oauth_refresh_tokens", |table| {
            table.uuid("id").primary();
            table.string("token_hash").length(64).unique();
            table
                .foreign_uuid("api_token_id")
                .references("api_tokens")
                .cascade_on_delete();
            table.timestamp("expires_at");
            table.timestamps();
        })
        .await
}

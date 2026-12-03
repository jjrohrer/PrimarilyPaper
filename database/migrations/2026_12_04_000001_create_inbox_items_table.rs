use laravel::db::AnyTransaction;

/// (ai) Each person's inbox in the app (the bell): short notes such as "Sam added you to Acme's team", unread until
/// opened, each with a link to where to go.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("inbox_items", |table| {
            table.uuid("id").primary();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("tone");
            table.string("title");
            table.text("body").nullable();
            table.string("link").nullable();
            table.timestamp("read_at").nullable();
            table.timestamps();

            table.index(["user_id", "read_at"]);
        })
        .await
}

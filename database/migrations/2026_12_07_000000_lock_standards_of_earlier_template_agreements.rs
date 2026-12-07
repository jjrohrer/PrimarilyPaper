use laravel::db::AnyTransaction;

use crate::domains::documents::blocks::Block;
use crate::domains::documents::status::standard_to_lock;

/// (ai) Agreements started from a template before standard terms were locked never recorded their standard, so
/// they stayed freely editable. Lock each one whose standard terms are still as they started; one edited before the
/// lock is left as it is and logged, rather than locking altered text in as the standard.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    let rows = tx
        .query(
            "SELECT CAST(d.id AS TEXT) AS id, d.title,
                first.summary AS first_summary,
                CAST(first.snapshot AS TEXT) AS first_snapshot,
                CAST(latest.snapshot AS TEXT) AS latest_snapshot
            FROM documents d
            JOIN LATERAL (SELECT summary, snapshot FROM versions WHERE versionable_type = 'document'
                AND versionable_id = d.id ORDER BY major, minor, build LIMIT 1) first ON TRUE
            JOIN LATERAL (SELECT snapshot FROM versions WHERE versionable_type = 'document'
                AND versionable_id = d.id ORDER BY major DESC, minor DESC, build DESC LIMIT 1) latest ON TRUE
            WHERE d.kind = 'agreement' AND d.standard IS NULL AND first.summary LIKE 'Started from the %'",
        )
        .select()
        .await?;

    for row in rows {
        let id: String = row.try_get("id")?;
        let summary: String = row.try_get("first_summary")?;
        let first: Vec<Block> = serde_json::from_str(&row.try_get::<String>("first_snapshot")?)?;
        let latest: Vec<Block> = serde_json::from_str(&row.try_get::<String>("latest_snapshot")?)?;
        match standard_to_lock(&summary, &first, &latest) {
            Some((standard, hash)) => {
                tx.query("UPDATE documents SET standard = $1, standard_hash = $2 WHERE CAST(id AS TEXT) = $3")
                    .bind(standard)
                    .bind(hash)
                    .bind(id)
                    .statement()
                    .await?;
            }
            None => {
                let title: String = row.try_get("title")?;
                eprintln!("(ai) Not locking \"{title}\" ({id}): its standard terms were edited before the lock.");
            }
        }
    }

    Ok(())
}

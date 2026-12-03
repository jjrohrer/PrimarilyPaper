use laravel::db::AnyTransaction;

/// (ai) Names the AI behind drafts made by accepting AI suggestions before `proposed_by` existed: each accepted
/// suggestion records the version it produced. Who accepted was not recorded, so the author stays unknown.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(
        "UPDATE versions SET
            proposed_by = (
                SELECT c.client || ' · ' || c.reviewer
                FROM suggestions s JOIN suggestion_clusters c ON c.id = s.suggestion_cluster_id
                WHERE s.result_version_id = versions.id
                ORDER BY c.created_at LIMIT 1
            ),
            summary = COALESCE(summary, (
                SELECT SUBSTR('Accepted AI suggestions: ' || c.summary, 1, 200)
                FROM suggestions s JOIN suggestion_clusters c ON c.id = s.suggestion_cluster_id
                WHERE s.result_version_id = versions.id
                ORDER BY c.created_at LIMIT 1
            ))
        WHERE proposed_by IS NULL
          AND id IN (SELECT result_version_id FROM suggestions WHERE result_version_id IS NOT NULL)",
    )
    .statement()
    .await?;

    Ok(())
}

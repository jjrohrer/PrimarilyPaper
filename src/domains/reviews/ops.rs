use laravel::db::Json;
use laravel::model::create;

use super::models::Review;
use super::{FindingDto, NewReviewDto, ReviewDto, ReviewRefusal};
use crate::domains::documents::DocumentViewDto;
use crate::models::User;

/// (ai) Records a review of the document exactly as the reviewer read it, refusing a stale hash or an
/// unknown section rather than guessing.
pub async fn record(
    author: &User,
    document: &DocumentViewDto,
    review: NewReviewDto,
) -> laravel::Result<Result<ReviewDto, ReviewRefusal>> {
    if review.reviewed_hash != document.content_hash {
        return Ok(Err(ReviewRefusal::StaleHash {
            reviewed: review.reviewed_hash,
            current: document.content_hash.clone(),
        }));
    }
    if review.summary.trim().is_empty() {
        return Ok(Err(ReviewRefusal::MissingSummary));
    }

    let mut findings = Vec::with_capacity(review.findings.len());
    for finding in review.findings {
        let Some(section) = document.find_section(&finding.section) else {
            return Ok(Err(ReviewRefusal::UnknownSection(finding.section)));
        };
        findings.push(FindingDto {
            section_id: section.id.clone(),
            severity: finding.severity,
            comment: finding.comment,
        });
    }

    let stored = create!(Review {
        version_id: document.version_id,
        user_id: author.id,
        reviewer: review.reviewer,
        client: review.client,
        reviewed_hash: review.reviewed_hash,
        summary: review.summary,
        findings: Json(findings),
    })
    .await?;

    Ok(Ok(stored.into_dto()))
}

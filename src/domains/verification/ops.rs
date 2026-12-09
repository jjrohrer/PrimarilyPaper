use laravel::model::create;

use super::PrintoutDto;
use super::models::IssuedPdf;
use crate::domains::hashing;

/// (ai) Remembers a PDF the app is about to hand out, by the SHA-256 of its bytes. The PDFs are deterministic, so the
/// same printout downloaded twice is one record.
pub async fn record_issued(printout: &PrintoutDto, bytes: &[u8]) -> laravel::Result<String> {
    let sha256 = hashing::sha256_bytes(bytes);
    if IssuedPdf::first_where(IssuedPdf::sha256.eq(sha256.as_str()))
        .await?
        .is_none()
    {
        let created = create!(IssuedPdf {
            sha256: sha256.as_str(),
            document_id: printout.document_id,
            version: printout.version.as_str(),
            content_hash: printout.fingerprint.hash.as_str(),
            signed: printout.signed.is_some(),
            record_number: printout.signed.as_ref().and_then(|signed| signed.record_number),
        })
        .await;
        // (ai) Two downloads of the same PDF at once can race on the unique hash; then the other one recorded it.
        if let Err(error) = created
            && IssuedPdf::first_where(IssuedPdf::sha256.eq(sha256.as_str()))
                .await?
                .is_none()
        {
            return Err(error);
        }
    }
    Ok(sha256)
}

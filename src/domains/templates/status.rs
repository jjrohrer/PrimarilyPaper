use super::{StandardCheckDto, TemplateFile, TemplatePreviewDto, TemplateSummaryDto};
use crate::domains::documents::blocks::{self, Block, BlockKind};

/// (ai) Compiled in, so every deployment offers the same, reviewed texts. Order is the order people see.
const FILES: [&str; 12] = [
    include_str!("../../../database/templates/common-paper-mutual-nda.json"),
    include_str!("../../../database/templates/common-paper-ai-addendum.json"),
    include_str!("../../../database/templates/common-paper-cloud-service-agreement.json"),
    include_str!("../../../database/templates/common-paper-service-level-agreement.json"),
    include_str!("../../../database/templates/common-paper-pilot-agreement.json"),
    include_str!("../../../database/templates/common-paper-design-partner-agreement.json"),
    include_str!("../../../database/templates/common-paper-professional-services-agreement.json"),
    include_str!("../../../database/templates/common-paper-software-license-agreement.json"),
    include_str!("../../../database/templates/common-paper-data-processing-agreement.json"),
    include_str!("../../../database/templates/common-paper-business-associate-agreement.json"),
    include_str!("../../../database/templates/common-paper-partnership-agreement.json"),
    include_str!("../../../database/templates/common-paper-independent-contractor-agreement.json"),
];

fn files() -> laravel::Result<Vec<TemplateFile>> {
    FILES.iter().map(|file| Ok(serde_json::from_str(file)?)).collect()
}

fn count_clauses(blocks: &[Block]) -> usize {
    blocks
        .iter()
        .map(|block| usize::from(block.kind == BlockKind::Clause) + count_clauses(&block.children))
        .sum()
}

fn summary(file: &TemplateFile) -> TemplateSummaryDto {
    TemplateSummaryDto {
        slug: file.slug.clone(),
        title: file.title.clone(),
        summary: file.summary.clone(),
        category: file.category.clone(),
        publisher: file.publisher.clone(),
        source_url: file.source_url.clone(),
        license: file.license.clone(),
        license_url: file.license_url.clone(),
        clauses: count_clauses(&file.blocks),
        source_file: file.source_file.clone(),
        source_commit: file.source_commit.clone(),
        source_file_sha256: file.source_file_sha256.clone(),
        source_pending: file.source_commit == super::PENDING_SOURCE,
        standard_sha256: blocks::compile(&file.blocks)
            .ok()
            .and_then(|compiled| blocks::standard_terms_fingerprint(&compiled.canonical_text))
            .unwrap_or_default(),
        earlier_standard_sha256: file.earlier_standard_sha256.clone(),
    }
}

/// (ai) Checks an agreement's Standard Terms against the standard it names ("Common Paper Mutual Non-Disclosure
/// Agreement"), from its signed text. None when it names no standard we publish.
pub fn check_standard(standard: Option<&str>, canonical_text: &str) -> laravel::Result<Option<StandardCheckDto>> {
    let Some(standard) = standard else {
        return Ok(None);
    };
    let Some(file) = files()?
        .into_iter()
        .find(|file| format!("{} {}", file.publisher, file.title) == standard)
    else {
        return Ok(None);
    };
    let template = summary(&file);
    let actual = blocks::standard_terms_fingerprint(canonical_text);
    Ok(Some(StandardCheckDto {
        name: standard.to_string(),
        // (ai) An agreement made before a converter fix carries that earlier conversion's text; it is still the
        // standard as we offered it, so it doesn't read as edited.
        matches: actual.as_deref().is_some_and(|actual| {
            actual == template.standard_sha256
                || template.earlier_standard_sha256.iter().any(|earlier| earlier == actual)
        }),
        expected: template.standard_sha256,
        actual,
        source_url: template.source_url,
        source_file: template.source_file,
        source_commit: template.source_commit,
    }))
}

pub fn all() -> laravel::Result<Vec<TemplateSummaryDto>> {
    Ok(files()?.iter().map(summary).collect())
}

/// (ai) A template's summary and block tree, ready to become an agreement.
pub fn find(slug: &str) -> laravel::Result<Option<(TemplateSummaryDto, Vec<Block>)>> {
    Ok(files()?
        .into_iter()
        .find(|file| file.slug == slug)
        .map(|file| (summary(&file), file.blocks)))
}

pub fn preview(slug: &str) -> laravel::Result<Option<TemplatePreviewDto>> {
    let Some((template, tree)) = find(slug)? else {
        return Ok(None);
    };
    let compiled = blocks::compile(&tree).map_err(|problems| laravel::Error::msg(problems.to_string()))?;

    Ok(Some(TemplatePreviewDto {
        template,
        sections: compiled.sections,
    }))
}

use super::{TemplateFile, TemplatePreviewDto, TemplateSummaryDto};
use crate::domains::documents::blocks::{self, Block, BlockKind};

/// (ai) Compiled in, so every deployment offers the same, reviewed texts. Order is the order people see.
const FILES: [&str; 7] = [
    include_str!("../../../database/templates/common-paper-mutual-nda.json"),
    include_str!("../../../database/templates/common-paper-ai-addendum.json"),
    include_str!("../../../database/templates/common-paper-cloud-service-agreement.json"),
    include_str!("../../../database/templates/common-paper-service-level-agreement.json"),
    include_str!("../../../database/templates/common-paper-pilot-agreement.json"),
    include_str!("../../../database/templates/common-paper-design-partner-agreement.json"),
    include_str!("../../../database/templates/common-paper-professional-services-agreement.json"),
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
    }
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

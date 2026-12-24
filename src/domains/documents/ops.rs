use laravel::db::{self, Json};
use laravel::model::create;
use laravel::str::Uuid;

use super::blocks::{self, Block};
use super::models::{Document, WorkingCopy};
use super::{
    AuthorshipDto, DocumentKind, DocumentViewDto, EditRefusal, PublicationDto, TermRenameRefusal, status, terms,
    versionable,
};
use crate::domains::versioning::{self, NewVersionDto, PublishBump, PublishRefusal, VersionBump};
use crate::models::User;

pub async fn create(
    creator: &User,
    team_id: Uuid,
    kind: DocumentKind,
    title: &str,
    blocks: Vec<Block>,
) -> laravel::Result<DocumentViewDto> {
    create_with_summary(creator, team_id, kind, title, blocks, "Created", None).await
}

/// (ai) Like `create`, with the first version's summary saying where it came from ("Started from …"). With a
/// `standard` (its name), the agreement is on those standard terms: their text is fingerprinted now and locked.
pub async fn create_with_summary(
    creator: &User,
    team_id: Uuid,
    kind: DocumentKind,
    title: &str,
    blocks: Vec<Block>,
    summary: &str,
    standard: Option<&str>,
) -> laravel::Result<DocumentViewDto> {
    let new_version = compile_for_saving(&blocks, AuthorshipDto::person(creator.id, summary))?;
    let standard_hash = standard.map(|_| blocks::standard_fingerprint(&blocks));

    db::transaction(async |_| {
        let document = create!(Document {
            user_id: creator.id,
            team_id,
            kind,
            title,
            standard,
            standard_hash,
        })
        .await?;
        let version = versioning::ops::save_draft(versionable(document.id), VersionBump::Build, new_version).await?;

        status::view(document, version)
    })
    .await
}

/// (ai) Saves edited blocks as the document's next draft. None when the document is missing or another team's.
pub async fn revise(
    team_id: Uuid,
    id: Uuid,
    bump: VersionBump,
    blocks: Vec<Block>,
) -> laravel::Result<Option<DocumentViewDto>> {
    revise_with(team_id, id, bump, blocks, AuthorshipDto::default()).await
}

/// (ai) Like `revise`, recording who made the draft, a one-line summary and any AI that proposed it, for the
/// section histories.
pub async fn revise_with(
    team_id: Uuid,
    id: Uuid,
    bump: VersionBump,
    blocks: Vec<Block>,
    by: AuthorshipDto,
) -> laravel::Result<Option<DocumentViewDto>> {
    let Some(document) = Document::query()
        .filter(Document::id.eq(id))
        .filter(Document::team_id.eq(team_id))
        .first()
        .await?
    else {
        return Ok(None);
    };
    let blocks = match status::published_top_level(id).await? {
        Some(published) => super::changes::keep_published(&published, blocks),
        None => blocks,
    };
    let new_version = compile_for_saving(&blocks, by)?;
    if let Some(refusal) = locked(&document, &blocks) {
        return Err(laravel::Error::new(422, refusal));
    }

    let version = versioning::ops::save_draft(versionable(document.id), bump, new_version).await?;

    Ok(Some(status::view(document, version)?))
}

/// (ai) Saves a person's edit from the editor as the next draft: the whole block tree as they now see it. Refused
/// when someone saved since the version they started from, or when the tree is not a valid agreement.
pub async fn save_edit(
    team_id: Uuid,
    id: Uuid,
    author: &User,
    base_version_id: Uuid,
    blocks: Vec<Block>,
    summary: &str,
) -> laravel::Result<Option<Result<DocumentViewDto, EditRefusal>>> {
    let Some(current) = status::current_in_team(team_id, id).await? else {
        return Ok(None);
    };
    if current.version_id != base_version_id {
        return Ok(Some(Err(EditRefusal::Stale(current.version))));
    }
    if let Err(problems) = blocks::compile(&blocks) {
        return Ok(Some(Err(EditRefusal::Invalid(problems.to_string()))));
    }
    if let Some(document) = Document::query().filter(Document::id.eq(id)).first().await?
        && let Some(refusal) = locked(&document, &blocks)
    {
        return Ok(Some(Err(refusal)));
    }

    Ok(revise_with(
        team_id,
        id,
        VersionBump::Build,
        blocks,
        AuthorshipDto::person(author.id, summary),
    )
    .await?
    .map(Ok))
}

/// (ai) Makes an earlier version of the document the newest draft again (roll back to version X). Nothing is lost:
/// the versions in between stay in the history.
pub async fn restore(
    team_id: Uuid,
    id: Uuid,
    author: &User,
    base_version_id: Uuid,
    from_version_id: Uuid,
) -> laravel::Result<Option<Result<DocumentViewDto, EditRefusal>>> {
    let Some(from) = status::version_of(id, from_version_id).await? else {
        return Ok(None);
    };
    let blocks: Vec<Block> = serde_json::from_value(from.snapshot)?;

    save_edit(
        team_id,
        id,
        author,
        base_version_id,
        blocks,
        &format!("Restored version {}", from.number),
    )
    .await
}

/// (ai) Renames a term the agreement defines, everywhere it is used, as one new draft ("Renamed …"). Refused when the
/// term isn't defined here, when the new name already is, or for the same reasons as any edit (someone saved first,
/// or the term sits in locked standard terms).
pub async fn rename_term(
    team_id: Uuid,
    id: Uuid,
    author: &User,
    base_version_id: Uuid,
    from: &str,
    to: &str,
) -> laravel::Result<Option<Result<(DocumentViewDto, usize), TermRenameRefusal>>> {
    let Some(current) = status::current_in_team(team_id, id).await? else {
        return Ok(None);
    };
    if let Err(problem) = terms::check_rename(&current.sections, from, to) {
        return Ok(Some(Err(problem.into())));
    }

    let Some(tree) = status::blocks_at(current.version_id).await? else {
        return Ok(None);
    };
    let (renamed, places) = terms::rename(&tree, from, to);
    let summary = format!(
        "Renamed \"{from}\" to \"{to}\" in {places} place{}",
        if places == 1 { "" } else { "s" }
    );

    Ok(save_edit(team_id, id, author, base_version_id, renamed, &summary)
        .await?
        .map(|outcome| outcome.map(|saved| (saved, places)).map_err(Into::into)))
}

/// (ai) Why this tree can't be saved on this document: it is on standard terms and the tree changes them.
fn locked(document: &Document, blocks: &[Block]) -> Option<EditRefusal> {
    let kept = document.standard_hash.as_deref()? == blocks::standard_fingerprint(blocks);
    (!kept).then(|| EditRefusal::Locked(format!("{} terms", document.standard.as_deref().unwrap_or("standard"))))
}

/// (ai) Whether this tree keeps the document's standard terms as they were (always true without a standard).
pub async fn keeps_standard(id: Uuid, blocks: &[Block]) -> laravel::Result<bool> {
    let document = Document::query().filter(Document::id.eq(id)).first().await?;

    Ok(document.is_none_or(|document| locked(&document, blocks).is_none()))
}

fn compile_for_saving(blocks: &[Block], by: AuthorshipDto) -> laravel::Result<NewVersionDto> {
    let compiled = blocks::compile(blocks).map_err(|problems| laravel::Error::new(422, problems))?;

    Ok(NewVersionDto {
        snapshot: serde_json::to_value(blocks)?,
        canonical_text: compiled.canonical_text,
        content_hash: compiled.content_hash,
        author_id: by.author_id,
        summary: by.summary,
        proposed_by: by.proposed_by,
    })
}

/// (ai) Publishes one of the team's documents: every draft since the last publish collapses into one version.
/// None when the document is missing or another team's.
pub async fn publish(
    team_id: Uuid,
    id: Uuid,
    bump: PublishBump,
    publisher: &User,
) -> laravel::Result<Option<Result<PublicationDto, PublishRefusal>>> {
    publish_with_note(team_id, id, bump, publisher, None).await
}

/// (ai) Publishes with the publisher's note on what changed and why (shown with the version, never part of its text).
pub async fn publish_with_note(
    team_id: Uuid,
    id: Uuid,
    bump: PublishBump,
    publisher: &User,
    note: Option<String>,
) -> laravel::Result<Option<Result<PublicationDto, PublishRefusal>>> {
    let Some(document) = Document::query()
        .filter(Document::id.eq(id))
        .filter(Document::team_id.eq(team_id))
        .first()
        .await?
    else {
        return Ok(None);
    };

    Ok(Some(
        match versioning::ops::publish(versionable(document.id), bump, publisher.id, note).await? {
            Ok(published) => Ok(status::publication(published).await?),
            Err(refusal) => Err(refusal),
        },
    ))
}

/// (ai) Renames an agreement: its name in lists and the title line of its text, saved as a draft like any edit.
/// None when the agreement is missing or another team's.
pub async fn rename(team_id: Uuid, id: Uuid, author: &User, name: &str) -> laravel::Result<Option<DocumentViewDto>> {
    let Some(current) = status::current_in_team(team_id, id).await? else {
        return Ok(None);
    };
    let Some(mut blocks) = status::blocks_at(current.version_id).await? else {
        return Ok(None);
    };
    let title = vec![blocks::Span::Text { text: name.to_string() }];
    match blocks.iter_mut().find(|block| block.kind == blocks::BlockKind::Title) {
        Some(block) => block.content = title,
        None => blocks.insert(
            0,
            Block {
                id: "title".to_string(),
                kind: blocks::BlockKind::Title,
                heading: None,
                content: title,
                children: Vec::new(),
                amends: None,
            },
        ),
    }
    Document::query()
        .filter(Document::id.eq(id))
        .update()
        .title(name)
        .await?;

    revise_with(
        team_id,
        id,
        VersionBump::Build,
        blocks,
        AuthorshipDto::person(author.id, &format!("Renamed to “{name}”")),
    )
    .await
}

/// (ai) Starts a new agreement as a copy of one of the team's agreements: its newest published version (or its newest
/// draft if nothing is published), renamed, in the same engagement, remembering what it was copied from. Block ids are
/// kept, so the two can be compared section by section. None when the source is missing or another team's.
pub async fn duplicate(
    team_id: Uuid,
    id: Uuid,
    creator: &User,
    name: &str,
) -> laravel::Result<Option<DocumentViewDto>> {
    let Some(source) = Document::query()
        .filter(Document::id.eq(id))
        .filter(Document::team_id.eq(team_id))
        .first()
        .await?
    else {
        return Ok(None);
    };
    let thing = versionable(source.id);
    let Some(version) = (match versioning::status::latest_published(thing).await? {
        Some(published) => Some(published),
        None => versioning::status::latest(thing).await?,
    }) else {
        return Ok(None);
    };
    let mut blocks: Vec<Block> = serde_json::from_value(version.snapshot.clone())?;
    if let Some(title) = blocks.iter_mut().find(|block| block.kind == blocks::BlockKind::Title) {
        title.content = vec![blocks::Span::Text { text: name.to_string() }];
    }
    let number = version.number.strip_suffix(".0").unwrap_or(&version.number).to_string();
    let summary = format!("Copied from “{}” version {number}", source.title);

    let copy = create_with_summary(
        creator,
        team_id,
        DocumentKind::Agreement,
        name,
        blocks,
        &summary,
        source.standard.as_deref(),
    )
    .await?;
    Document::query()
        .filter(Document::id.eq(copy.id))
        .update()
        .engagement_id(source.engagement_id)
        .source_document_id(Some(source.id))
        .source_version_id(Some(version.id))
        .await?;

    Ok(Some(copy))
}

/// (ai) Files an agreement under one of the team's engagements, or none. The caller checks the engagement is the
/// team's. False when the agreement is missing or another team's.
pub async fn set_engagement(team_id: Uuid, id: Uuid, engagement_id: Option<Uuid>) -> laravel::Result<bool> {
    let changed = Document::query()
        .filter(Document::id.eq(id))
        .filter(Document::team_id.eq(team_id))
        .update()
        .engagement_id(engagement_id)
        .await?;

    Ok(changed > 0)
}

/// (ai) Archives or restores an agreement. False when it is missing or another team's.
pub async fn set_archived(team_id: Uuid, id: Uuid, archived: bool) -> laravel::Result<bool> {
    let archived_at = archived.then(laravel::now);
    let changed = Document::query()
        .filter(Document::id.eq(id))
        .filter(Document::team_id.eq(team_id))
        .update()
        .archived_at(archived_at)
        .await?;

    Ok(changed > 0)
}

/// (ai) Keeps what someone is typing into one section, overwriting what was kept before: their safety net if the page
/// closes before the edit is committed. Not a draft or a version; nobody else sees it. False when the document isn't
/// the team's.
pub async fn keep_working_copy(
    team_id: Uuid,
    id: Uuid,
    user: &User,
    base_version_id: Uuid,
    block_id: &str,
    edit: super::WorkingEditDto,
) -> laravel::Result<bool> {
    if status::current_in_team(team_id, id).await?.is_none() {
        return Ok(false);
    }
    let mine = || {
        WorkingCopy::query()
            .filter(WorkingCopy::document_id.eq(id))
            .filter(WorkingCopy::user_id.eq(user.id))
    };
    if mine().first().await?.is_some() {
        mine()
            .update()
            .base_version_id(base_version_id)
            .block_id(block_id.to_string())
            .edit(Json(edit))
            .updated_at(laravel::now())
            .await?;
    } else {
        create!(WorkingCopy {
            document_id: id,
            user_id: user.id,
            base_version_id,
            block_id: block_id.to_string(),
            edit: Json(edit),
        })
        .await?;
    }

    Ok(true)
}

/// (ai) Drops someone's kept typing: it was committed as a draft, recovered, or they chose to discard it.
pub async fn clear_working_copy(id: Uuid, user: &User) -> laravel::Result<()> {
    WorkingCopy::query()
        .filter(WorkingCopy::document_id.eq(id))
        .filter(WorkingCopy::user_id.eq(user.id))
        .delete()
        .await?;
    Ok(())
}

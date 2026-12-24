use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;

use super::status;
use crate::domains::documents::blocks::{Block, BlockKind, Span};
use crate::domains::documents::{self, DocumentKind};
use crate::domains::engagements::{self, Choice};
use crate::domains::teams;
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct StartForm {
    #[validate(required, max_length(200))]
    name: String,
    /// (ai) The engagement the page was in, when it was in one.
    engagement: Option<String>,
}

/// (ai) `?preview=<slug>` loads one template's text for the slide-over (a partial reload asks for it).
#[laravel::query]
pub struct IndexQuery {
    preview: Option<String>,
}

pub async fn index(Query(query): Query<IndexQuery>) -> laravel::Result<Page> {
    let templates = status::all()?;
    let slug = query.preview;

    Ok(inertia::render(
        "domains/templates/Index",
        props! {
            templates,
            preview => inertia::optional(async move || match slug {
                Some(slug) => status::preview(&slug),
                None => Ok(None),
            }),
        },
    ))
}

pub async fn show(Params(slug): Params<String>) -> laravel::Result<Page> {
    let preview = status::preview(&slug)?.or_abort(404)?;

    Ok(inertia::render("domains/templates/Show", props! { preview }))
}

/// (ai) Starts an agreement in the current team: a copy of the template (`blank` is an empty agreement), named
/// by the person, then straight into the editor.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(slug): Params<String>,
    Valid(form): Valid<StartForm>,
) -> laravel::Result<Redirect> {
    let team = teams::status::current_team(&user).await?.or_abort(409)?;
    let choice = match form.engagement.as_deref().unwrap_or_default().trim() {
        "" => Some(Choice::None),
        id => id.parse().ok().map(Choice::Existing),
    };
    let Some(Ok(engagement)) = (match choice {
        Some(choice) => Some(engagements::ops::resolve(team.id, choice).await?),
        None => None,
    }) else {
        invalid!(engagement => "Choose one of your engagements.");
    };
    let name = form.name.trim();
    let (mut tree, summary, standard) = if slug == "blank" {
        (blank(), "Started a blank agreement".to_string(), None)
    } else {
        let (template, tree) = status::find(&slug)?.or_abort(404)?;
        let summary = format!(
            "Started from the {} {} ({})",
            template.publisher, template.title, template.license
        );
        (
            tree,
            summary,
            Some(format!("{} {}", template.publisher, template.title)),
        )
    };
    if let Some(title) = tree.iter_mut().find(|block| block.kind == BlockKind::Title) {
        title.content = vec![Span::Text { text: name.to_string() }];
    }
    let agreement = documents::ops::create_with_summary(
        &user,
        team.id,
        DocumentKind::Agreement,
        name,
        tree,
        &summary,
        standard.as_deref(),
    )
    .await?;
    if engagement.is_some() {
        documents::ops::set_engagement(team.id, agreement.id, engagement).await?;
    }

    Ok(Redirect::to(format!("/agreements/{}/edit", agreement.id)).with(
        "status",
        format!("{summary}. Every change you make is saved as a draft."),
    ))
}

fn blank() -> Vec<Block> {
    let text = |text: &str| vec![Span::Text { text: text.to_string() }];
    vec![
        Block {
            id: "title".to_string(),
            kind: BlockKind::Title,
            heading: None,
            content: text("Untitled agreement"),
            children: Vec::new(),
            amends: None,
        },
        Block {
            id: "clause-1".to_string(),
            kind: BlockKind::Clause,
            // (ai) Empty, with no heading: the editor shows a placeholder that typing replaces, rather than sample text
            // and a heading nobody chose that ended up saved (editor review ED-6, ED-16).
            heading: None,
            content: Vec::new(),
            children: Vec::new(),
            amends: None,
        },
    ]
}

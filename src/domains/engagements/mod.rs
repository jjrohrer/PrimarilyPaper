//! (ai) Engagements: a team's agreements grouped by who they're with (a client, an employee, a contractor), so years
//! of papers with one client sit together. An agreement is in at most one engagement, or none.

mod models;
pub mod ops;
pub mod pages;
pub mod placement_pages;
pub mod status;
pub mod workspace;

use laravel::str::Uuid;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct EngagementDto {
    pub id: Uuid,
    pub name: String,
}

/// (ai) Which engagement a form chose: none, an existing one, or a new one named in the same form.
#[derive(Clone, Debug, PartialEq)]
pub enum Choice {
    None,
    Existing(Uuid),
    New(String),
}

impl Choice {
    /// (ai) From a form's `engagement` select ("" for none, "new", or an id) and its `new_engagement` name.
    pub fn from_form(engagement: &str, new_engagement: &str) -> Option<Self> {
        match engagement.trim() {
            "" => Some(Choice::None),
            "new" => {
                let name = new_engagement.trim();
                (!name.is_empty()).then(|| Choice::New(name.to_string()))
            }
            id => id.parse().ok().map(Choice::Existing),
        }
    }
}

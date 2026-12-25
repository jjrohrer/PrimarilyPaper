//! (ai) Users: signing up, signing in and out, resetting a password, the profile page (name, email, password,
//! MCP tokens), and the admin list of accounts. The `User` model itself stays in `src/models` because the
//! framework's session guard is wired to it there.

pub mod admin;
pub mod auth_pages;
pub mod impersonation_pages;
pub mod ops;
pub mod profile;
pub mod session_pages;
pub mod status;
pub mod verification_pages;

use laravel::time::Timestamp;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AccountRowDto {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub is_admin: bool,
    pub disabled: bool,
    pub created_at: Timestamp,
}

/// (ai) The signed-in person as every page sees them, in the shared props.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ViewerDto {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub email_verified: bool,
    pub is_admin: bool,
}

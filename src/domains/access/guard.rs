use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::prelude::*;

use super::ops;
use crate::models::User;

#[singleton]
pub struct ApiTokens;

impl RequestGuard for ApiTokens {
    type User = User;

    async fn user(&self, request: &Request) -> laravel::Result<Option<User>> {
        match request.bearer_token() {
            Some(token) => ops::authenticate(token).await,
            None => Ok(None),
        }
    }
}

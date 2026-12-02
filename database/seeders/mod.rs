mod agreements;

use laravel::db::seeder;
use laravel::model::create;

use crate::domains::teams;
use crate::models::User;

pub use agreements::{agreements, sample_blocks, sample_cluster};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    // User::factory().count(10).create().await?;

    let mut user = create!(User::factory().admin() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;
    teams::ops::create_team(&mut user, "Test User's team", true).await?;

    agreements().await?;

    Ok(())
}

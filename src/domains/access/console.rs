use laravel::console::{Console, command};

use super::ops;
use crate::domains::teams;
use crate::models::User;

/// Issue an API token for a user in their current team, and print the command that connects Claude Code.
#[command("mcp:token")]
async fn issue(
    /// The email address of the user the token is for.
    email: String,
    console: &mut Console,
) -> laravel::Result<()> {
    let Some(user) = User::first_where(User::email.eq(email.as_str())).await? else {
        console.error(format!("No user has the email address {email}."));
        return Ok(());
    };
    let Some(team) = teams::status::current_team(&user).await? else {
        console.error(format!("{email} is not in any team."));
        return Ok(());
    };

    let issued = ops::issue_token(&user, team.id, "Console").await?;

    console.success(format!(
        "Token issued for {email} in {}. It is shown only once.",
        team.name
    ));
    console.line("");
    console.line("Connect Claude Code:");
    console.line(format!("  {}", issued.connect_command));

    Ok(())
}

use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::domains::users::{admin, auth_pages, profile};
use crate::domains::{design_language, documents, reviews, suggestions, teams};
use crate::http::handlers::welcome;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth_pages::show_login);
        route.post("/login", auth_pages::login);
        route.get("/register", auth_pages::show_register);
        route.post("/register", auth_pages::register);
        route.get("/forgot-password", auth_pages::show_forgot_password);
        route.post("/forgot-password", auth_pages::send_reset_link);
        route.get("/reset-password/{token}", auth_pages::show_reset_password);
        route.post("/reset-password", auth_pages::reset_password);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", auth_pages::logout);

        route.get("/agreements", documents::pages::index);
        route.get("/agreements/{agreement}/reviews", reviews::pages::index);
        route.get("/agreements/{agreement}/edit", documents::editor_pages::show);
        route.post("/agreements/{agreement}/drafts", documents::draft_pages::store);
        route.post("/agreements/{agreement}/restores", documents::restore_pages::store);
        route.get("/agreements/{agreement}/versions", documents::publication_pages::index);
        route.post("/agreements/{agreement}/versions", documents::publication_pages::store);
        route.get("/agreements/{agreement}/suggestions", suggestions::pages::index);
        route.put(
            "/agreements/{agreement}/suggestions/{suggestion}",
            suggestions::pages::update,
        );
        route.put(
            "/agreements/{agreement}/clusters/{cluster}",
            suggestions::cluster_pages::update,
        );
        route.post(
            "/agreements/{agreement}/clusters/{cluster}/comments",
            suggestions::comment_pages::store,
        );

        route.get("/profile", profile::show);
        route.put("/profile", profile::update);
        route.put("/profile/password", profile::update_password);
        route.post("/profile/tokens", profile::store_token);
        route.delete("/profile/tokens/{token}", profile::destroy_token);

        route.get("/teams", teams::pages::index);
        route.post("/teams", teams::pages::store);
        route.get("/teams/{team}", teams::pages::show);
        route.put("/teams/{team}/current", teams::pages::switch);
        route.post("/teams/{team}/members", teams::pages::invite);
        route.delete("/teams/{team}/members/{member}", teams::pages::remove);
        route.delete(
            "/teams/{team}/invitations/{invitation}",
            teams::pages::cancel_invitation,
        );

        route.get("/admin/users", admin::index);
        route.put("/admin/users/{account}", admin::update);
        route.get("/admin/ui", design_language::show);
        route.get("/admin/ui/editor", design_language::editor_mockup::show);
    });

    route.fallback(async || laravel::abort(404));
}

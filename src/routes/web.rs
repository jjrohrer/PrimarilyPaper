use laravel::auth::{Authenticate, RedirectIfAuthenticated, RequireVerifiedEmail};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use laravel::rate_limit::Limit;

use crate::domains::users::{admin, auth_pages, impersonation_pages, profile, session_pages, verification_pages};
use crate::domains::{
    access, counterparty, design_language, documents, engagements, imports, inbox, legal, reviews, signing,
    suggestions, teams, templates, verification,
};
use crate::http::handlers::welcome;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/terms", legal::pages::terms);
    route.get("/privacy", legal::pages::privacy);
    route.get("/contact", legal::pages::contact);
    route.get("/site.webmanifest", design_language::manifest::show);
    route.get("/.well-known/oauth-protected-resource", access::protected_resource);
    route.get(
        "/.well-known/oauth-protected-resource/api/mcp",
        access::protected_resource,
    );
    route.get("/.well-known/oauth-authorization-server", access::authorization_server);

    // (ai) A signer's emailed link works without an account; the unguessable token in the path is the key.
    route
        .get("/sign/{token}", signing::sign_pages::show)
        .middleware(Throttle::per_minute(30).bucket("sign-view"));
    route
        .post("/sign/{token}", signing::sign_pages::store)
        .middleware(Throttle::per_minute(6).bucket("sign"));
    route
        .post("/sign/{token}/decline", signing::decline_pages::store)
        .middleware(Throttle::per_minute(6).bucket("sign"));
    route
        .post("/sign/{token}/review", signing::decline_pages::review)
        .middleware(Throttle::per_minute(6).bucket("sign"));
    route
        .get("/sign/{token}/files/{file}", signing::file_pages::show_for_link)
        .middleware(Throttle::per_minute(30).bucket("sign-view"));
    route
        .get("/sign/{token}/printout", verification::printout_pages::for_link)
        .middleware(Throttle::per_minute(30).bucket("sign-view"));
    route
        .get("/sign/{token}/pdf", verification::printout_pages::link_pdf)
        .middleware(Throttle::per_minute(30).bucket("sign-view"));

    // (ai) Anyone can check a copy: which published version a hash is, and whether it was signed. Never the text.
    route
        .get("/verify", verification::pages::index)
        .middleware(Throttle::per_minute(30).bucket("verify"));
    route.get("/verify/check_pdf.py", verification::pages::checker);
    route
        .get("/verify/pdf/{sha256}", verification::pages::issued)
        .middleware(Throttle::per_minute(30).bucket("verify"));
    route
        .get("/verify/diagnose", verification::pages::diagnose)
        .middleware(Throttle::per_minute(30).bucket("verify"));
    route
        .get("/verify/{hash}", verification::pages::show)
        .middleware(Throttle::per_minute(30).bucket("verify"));

    // (ai) The other side's emailed link to review before signing; like signing, the token in the path is the key.
    route
        .get("/review/{token}", counterparty::review_pages::show)
        .middleware(Throttle::per_minute(30).bucket("review-view"));
    route
        .get("/review/{token}/printout", verification::printout_pages::review_link)
        .middleware(Throttle::per_minute(30).bucket("review-view"));
    route
        .get("/review/{token}/pdf", verification::printout_pages::review_link_pdf)
        .middleware(Throttle::per_minute(30).bucket("review-view"));
    route
        .get("/review/{token}/text", verification::printout_pages::review_link_text)
        .middleware(Throttle::per_minute(30).bucket("review-view"));
    route
        .post("/review/{token}", counterparty::review_pages::store)
        .middleware(Throttle::per_minute(6).bucket("review-respond"));
    route
        .post("/review/{token}/newest", counterparty::newest_pages::store)
        .middleware(Throttle::per_minute(6).bucket("review-respond"));
    route
        .post("/review/{token}/declines", counterparty::decline_pages::store)
        .middleware(Throttle::per_minute(6).bucket("review-respond"));
    // (ai) The reviewer's autosave: frequent by design, so its own, roomier bucket.
    route.get("/review/{token}/draft", counterparty::draft_pages::show);
    route
        .put("/review/{token}/draft", counterparty::draft_pages::update)
        .middleware(Throttle::per_minute(60).bucket("review-draft"));

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth_pages::show_login);
        route.post("/login", auth_pages::login);
        route.get("/register", auth_pages::show_register);
        // (ai) Per IP address. Sign-in limits failed attempts per email and address in `auth_pages::login`.
        route
            .post("/register", auth_pages::register)
            .middleware(Throttle::per_minute(3).and(Limit::per_hour(10)).bucket("register"));
        route.get("/forgot-password", auth_pages::show_forgot_password);
        route.post("/forgot-password", auth_pages::send_reset_link).middleware(
            Throttle::per_minute(3)
                .and(Limit::per_hour(10))
                .bucket("password-email"),
        );
        route.get("/reset-password/{token}", auth_pages::show_reset_password);
        route
            .post("/reset-password", auth_pages::reset_password)
            .middleware(Throttle::per_minute(6).bucket("password-reset"));
    });

    // (ai) Signed in but not necessarily verified: enough to confirm the email, fix a mistyped one, or leave.
    route.middleware(Authenticate).group(|route| {
        route.post("/logout", auth_pages::logout);
        route.get("/verify-email", verification_pages::notice);
        route.post("/verify-email", verification_pages::resend).middleware(
            Throttle::per_minute(3)
                .and(Limit::per_hour(10))
                .bucket("verification-resend"),
        );
        // (ai) Outside production only; the handler answers 404 in production.
        route.post("/verify-email/bypass", verification_pages::bypass);
        route
            .get("/verify-email/{id}/{hash}", verification_pages::verify)
            .middleware(Throttle::per_minute(6).bucket("verification-verify"));
        route.get("/session", session_pages::show);
        route.get("/profile", profile::show);
        route.put("/profile", profile::update);
        route.put("/profile/password", profile::update_password);
    });

    route
        .middleware(Authenticate)
        .middleware(RequireVerifiedEmail)
        .group(|route| {
            route.get("/agreements", documents::pages::index);
            route.get("/templates", templates::pages::index);
            route.post("/imports", imports::pages::store);
            route.get("/agreements/{agreement}/original", imports::pages::show);
            route.get("/agreements/{agreement}/original/view", imports::pages::view);
            route.get("/agreements/{agreement}/original/lines", imports::pages::lines);
            route.put("/agreements/{agreement}/original", imports::pages::update);
            route.delete("/agreements/{agreement}/original/check", imports::pages::destroy);
            route.post("/engagements", engagements::pages::store);
            route.get("/engagements/{engagement}", engagements::pages::show);
            route.put("/engagements/{engagement}", engagements::pages::update);
            route.put(
                "/agreements/{agreement}/engagement",
                engagements::placement_pages::update,
            );
            route.post("/agreements/{agreement}/copies", documents::copy_pages::store);
            route.get("/agreements/{agreement}/comparison", documents::comparison_pages::show);
            route.get(
                "/agreements/{agreement}/comparison/pdf",
                verification::printout_pages::redline_pdf,
            );
            route.get("/templates/{template}", templates::pages::show);
            route.post("/templates/{template}/agreements", templates::pages::store);
            route.get("/agreements/{agreement}/reviews", reviews::pages::index);
            route.put("/agreements/{agreement}", documents::pages::update);
            route.post("/agreements/{agreement}/archive", documents::archive_pages::store);
            route.delete("/agreements/{agreement}/archive", documents::archive_pages::destroy);
            route.get("/agreements/{agreement}/edit", documents::editor_pages::show);
            route.post("/agreements/{agreement}/drafts", documents::draft_pages::store);
            route.put(
                "/agreements/{agreement}/working-copy",
                documents::working_copy_pages::update,
            );
            route.delete(
                "/agreements/{agreement}/working-copy",
                documents::working_copy_pages::destroy,
            );
            route.put(
                "/agreements/{agreement}/presence/{tab}",
                documents::presence_pages::update,
            );
            route.delete(
                "/agreements/{agreement}/presence/{tab}",
                documents::presence_pages::destroy,
            );
            route.post("/agreements/{agreement}/restores", documents::restore_pages::store);
            route.post(
                "/agreements/{agreement}/term-renames",
                documents::term_rename_pages::store,
            );
            route.get("/agreements/{agreement}/versions", documents::publication_pages::index);
            route.post("/agreements/{agreement}/versions", documents::publication_pages::store);
            route.get(
                "/agreements/{agreement}/versions/{version}/printout",
                verification::printout_pages::show,
            );
            route.get(
                "/agreements/{agreement}/versions/{version}/pdf",
                verification::printout_pages::show_pdf,
            );
            route.get(
                "/agreements/{agreement}/versions/{version}/text",
                verification::printout_pages::text,
            );
            route.get("/agreements/{agreement}/review-invitations", counterparty::pages::index);
            route
                .post("/agreements/{agreement}/review-invitations", counterparty::pages::store)
                .middleware(Throttle::per_minute(6).bucket("review-invite"));
            route
                .post(
                    "/agreements/{agreement}/review-invitations/{invitation}/updates",
                    counterparty::update_pages::store,
                )
                .middleware(Throttle::per_minute(6).bucket("review-invite"));
            route
                .post(
                    "/agreements/{agreement}/review-invitations/{invitation}/reminders",
                    counterparty::reminder_pages::store,
                )
                .middleware(Throttle::per_minute(6).bucket("review-invite"));
            route.post(
                "/agreements/{agreement}/review-invitations/{invitation}/withdrawals",
                counterparty::withdrawal_pages::store,
            );
            route.get("/agreements/{agreement}/signatures", signing::pages::index);
            route
                .post("/agreements/{agreement}/signatures", signing::pages::store)
                .middleware(Throttle::per_minute(6).bucket("signature-send"));
            route.get("/agreements/{agreement}/signatures/{request}", signing::pages::show);
            route.delete("/agreements/{agreement}/signatures/{request}", signing::pages::destroy);
            route
                .post(
                    "/agreements/{agreement}/signatures/{request}/signers/{signer}/reminders",
                    signing::reminder_pages::store,
                )
                .middleware(Throttle::per_minute(6).bucket("signature-remind"));
            route
                .post(
                    "/agreements/{agreement}/signatures/{request}/signers/{signer}/emails",
                    signing::email_pages::store,
                )
                .middleware(Throttle::per_minute(6).bucket("signature-remind"));
            route.get(
                "/agreements/{agreement}/signatures/{request}/files/{file}",
                signing::file_pages::show,
            );
            route.get("/signatures/{signer}/files/{file}", signing::file_pages::show_signed_in);
            route.get("/review-requests/{invitation}", counterparty::account_pages::show);
            route.get(
                "/review-requests/{invitation}/printout",
                verification::printout_pages::review_account,
            );
            route.get(
                "/review-requests/{invitation}/pdf",
                verification::printout_pages::review_account_pdf,
            );
            route.get(
                "/review-requests/{invitation}/text",
                verification::printout_pages::review_account_text,
            );
            route
                .post("/review-requests/{invitation}", counterparty::account_pages::store)
                .middleware(Throttle::per_minute(6).bucket("review-respond"));
            route
                .post(
                    "/review-requests/{invitation}/newest",
                    counterparty::newest_pages::store_signed_in,
                )
                .middleware(Throttle::per_minute(6).bucket("review-respond"));
            route
                .post(
                    "/review-requests/{invitation}/declines",
                    counterparty::decline_pages::store_signed_in,
                )
                .middleware(Throttle::per_minute(6).bucket("review-respond"));
            route.get(
                "/review-requests/{invitation}/draft",
                counterparty::draft_pages::show_signed_in,
            );
            route
                .put(
                    "/review-requests/{invitation}/draft",
                    counterparty::draft_pages::update_signed_in,
                )
                .middleware(Throttle::per_minute(60).bucket("review-draft"));
            route.get("/signatures/{signer}", signing::account_pages::show);
            route.get(
                "/signatures/{signer}/printout",
                verification::printout_pages::for_signer,
            );
            route.get("/signatures/{signer}/pdf", verification::printout_pages::signer_pdf);
            route.get(
                "/agreements/{agreement}/signatures/{request}/printout",
                verification::printout_pages::signed,
            );
            route.get(
                "/agreements/{agreement}/signatures/{request}/pdf",
                verification::printout_pages::signed_pdf,
            );
            route
                .post("/signatures/{signer}", signing::account_pages::store)
                .middleware(Throttle::per_minute(6).bucket("sign"));
            route
                .post("/signatures/{signer}/decline", signing::decline_pages::store_signed_in)
                .middleware(Throttle::per_minute(6).bucket("sign"));
            route.post("/signatures/{signer}/review", signing::decline_pages::review_signed_in);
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

            route.post("/profile/tokens", profile::store_token);
            route.get("/inbox", inbox::pages::index);
            route.put("/inbox", inbox::pages::read_all);
            route.put("/inbox/{item}", inbox::pages::update);
            route.delete("/inbox/{item}/read", inbox::read_pages::destroy);
            route.post("/inbox/{item}/archive", inbox::archive_pages::store);
            route.delete("/inbox/{item}/archive", inbox::archive_pages::destroy);
            route.get("/oauth/authorize", access::oauth_pages::show);
            route.post("/oauth/authorize", access::oauth_pages::store);
            route.delete("/profile/tokens/{token}", profile::destroy_token);

            route.get("/switch-team", teams::pages::switcher);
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
            // (ai) Outside production only; the handler answers 404 in production.
            route.post("/admin/users/{account}/impersonation", impersonation_pages::store);
            route.get("/admin/ui", design_language::show);
            route.get("/admin/ui/editor", design_language::editor_mockup::show);
            route.get("/admin/ui/agreement-home", design_language::agreement_home_mockup::show);
            route.get("/admin/ui/agreement", design_language::agreement_mockup::show);
            route.get("/admin/ui/explainers", design_language::explainers::show);
            route.get("/admin/ui/mail", design_language::mail_previews::index);
            route.get("/admin/ui/mail/{email}", design_language::mail_previews::show);
        });

    route.fallback(async || laravel::abort(404));
}

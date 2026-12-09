use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use laravel::rate_limit::TooManyAttempts;
use laravel::{Application, inertia, model};

use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::models::User;
use crate::routes;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_errors(|errors, _| {
            // (ai) A person who hits a limit on a form goes back to it with a note saying how long to wait, instead
            // of a bare 429 page. API (MCP) callers keep the JSON 429 and its Retry-After header.
            errors.render(|error: &TooManyAttempts, request, _status| {
                if request.wants_json() {
                    return None;
                }
                let seconds = error.retry_after().as_secs().max(1);
                let wait = if seconds < 90 {
                    format!("{seconds} seconds")
                } else {
                    format!("{} minutes", seconds.div_ceil(60))
                };
                Some(
                    Redirect::back()
                        .with(
                            "warning",
                            format!("Too many attempts. Please wait {wait} and try again."),
                        )
                        .into_response(),
                )
            });
            // (ai) A form whose session has expired (left open for hours, or across a deploy) fails its CSRF check
            // with a 419. Inertia would show a bare error, or nothing useful; send the person back to the form with a
            // note instead. 303 makes the browser follow with a GET.
            errors.respond(|response, _error, request| {
                if response.status() == 419 && request.header("X-Inertia").is_some() {
                    return Redirect::back()
                        .status(303)
                        .with(
                            "warning",
                            "This page had expired, so nothing was sent. Please try again.",
                        )
                        .into_response();
                }
                response
            });
        })
        .with_middleware(|middleware, config| {
            // (ai) Herd serves the app through nginx on this machine (https://example-app.test). Trusting only loopback
            // lets the app see the visitor's real scheme (https) and IP address (so rate limits are per visitor, and
            // signature records hold the signer's address), without letting anyone else claim one with an
            // X-Forwarded-For header. Elsewhere we list nothing: on Laravel Cloud the framework then trusts Cloud's
            // load balancer itself, and listing loopback there would hide every visitor behind it.
            if config.app.env.is_local() {
                middleware.trust_proxies(["127.0.0.1", "::1"]);
            }
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}

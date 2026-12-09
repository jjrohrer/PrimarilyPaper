use laravel::inertia::{self, Page};

pub async fn terms() -> Page {
    inertia::render("domains/legal/Terms", laravel::inertia::props! {})
}

pub async fn privacy() -> Page {
    inertia::render("domains/legal/Privacy", laravel::inertia::props! {})
}

pub async fn contact() -> Page {
    inertia::render("domains/legal/Contact", laravel::inertia::props! {})
}

mod cors;
mod database;
pub mod services;

/// (ai) The product's name as people see it: `APP_NAME`, the one place it is set (JJ, 2026-12-12). The framework
/// falls back to "Laravel" when the variable is missing, so an unset or blank value shows this name instead.
pub fn product_name() -> String {
    let config = laravel::config();
    match config.app.name.trim() {
        "" | "Laravel" => "Principled Paper".to_string(),
        name => name.to_string(),
    }
}

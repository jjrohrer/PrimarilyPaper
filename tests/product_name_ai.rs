// (ai) The product name is set in one place, `APP_NAME` (JJ, 2026-12-12: "set this in one central place without
// breaking the site"). Code reads it from `config::product_name()` on the server and the shared `name` prop in the
// browser, so renaming the product never means a code change. This test fails if a product name is typed into the
// app's code, comments included; the one fallback, for when `APP_NAME` is unset, lives in `src/config/mod.rs`.

use std::fs;
use std::path::{Path, PathBuf};

const ROOTS: [&str; 4] = ["src", "resources/js", "resources/views", "resources/checker"];
const FALLBACK_HOME: &str = "src/config/mod.rs";
const NAMES: [&str; 3] = ["PrincipallyPaper", "Principally Paper", "Principled Paper"];

#[test]
fn the_product_name_is_never_typed_into_the_code() {
    let mut files = Vec::new();
    for root in ROOTS {
        source_files(Path::new(root), &mut files);
    }

    let mut problems = Vec::new();
    for file in files {
        let path = file.to_string_lossy().replace('\\', "/");
        if path == FALLBACK_HOME {
            continue;
        }
        let source = fs::read_to_string(&file).unwrap();
        for (number, line) in source.lines().enumerate() {
            if let Some(name) = NAMES.iter().find(|name| line.contains(*name)) {
                problems.push(format!(
                    "{path}:{}: \"{name}\" is typed in; read the configured name",
                    number + 1
                ));
            }
        }
    }

    assert!(problems.is_empty(), "\n{}\n", problems.join("\n"));
}

fn source_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            if path.file_name().is_some_and(|name| name == "__pycache__") {
                continue;
            }
            source_files(&path, out);
        } else if matches!(
            path.extension().and_then(|e| e.to_str()),
            Some("rs" | "tsx" | "ts" | "html" | "py")
        ) {
            out.push(path);
        }
    }
}

#[tokio::test]
async fn a_blank_app_name_falls_back_to_the_product_name_not_the_framework_default() {
    let blank = laravel::Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("APP_NAME", " ")])
        .create();

    assert_eq!(
        blank.scope(async || app::config::product_name()).await,
        "Principled Paper"
    );
}

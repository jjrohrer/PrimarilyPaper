#!/usr/bin/env bash
# (ai) doTests_deep.sh — the hand-off gate: run before opening or updating a pull request (JJ, 2026-12-02).
#
#      Usage: ./_deployments/doTests_deep.sh
#
#      Runs exactly what GitHub Actions runs (.github/workflows/ci.yml), so a green run here means a green PR:
#      cargo fmt --check, clippy with warnings as errors, cargo test, then the frontend typecheck, lint and build.
#      Stops at the first failure. Prints how long each step took at the end. Keep this in step with ci.yml.

set -u
cd "$(dirname "$0")/.."

timings=()
step() {
    local name="$1"
    shift
    echo "==> ${name}"
    local started=$SECONDS
    if ! "$@"; then
        echo "FAILED: ${name}" >&2
        exit 1
    fi
    timings+=("$(printf '%5ss  %s' $((SECONDS - started)) "${name}")")
}

step 'Rust format' cargo fmt --check
step 'Rust lint' cargo clippy --all-targets -- -D warnings
step 'Rust tests' cargo test
step 'Frontend typecheck' npm run types:check
step 'Frontend lint and format' npm run check
step 'Frontend build' npm run build

echo
echo 'Gate passed:'
printf '%s\n' "${timings[@]}"

#!/usr/bin/env bash
# (ai) githubPr.sh — the GitHub pull-request calls an agent needs, deliberately narrow (JJ, 2026-12-02).
#      Modelled on Jutly's _deployments/bitbucketPr.sh.
#
#      Usage:
#        ./_deployments/githubPr.sh find <branch>                          open PR(s) from that branch
#        ./_deployments/githubPr.sh get <pr>                               one PR: state, draft, title, reviewers, url
#        ./_deployments/githubPr.sh create-draft <base> <title> <body-file> [head]  open a PR (from head, or the current branch), always a draft
#        ./_deployments/githubPr.sh update <pr> <body-file> [title]        change the description (and title) only
#        ./_deployments/githubPr.sh request-review <pr>                    ask JJ (jjrohrer) to review it
#        ./_deployments/githubPr.sh checks <pr>                            that PR's CI checks; waits until they finish
#
#      Exits: 0 ok · 1 GitHub refused or a check failed · 3 bad arguments or gh not installed or not logged in.
#
#      Scope: this repository only (REPO is fixed, never an argument); no merge, close, approve or ready-for-review.
#      JJ promotes drafts to ready. The only reviewer it can request is JJ. Auth is whatever `gh auth login` set up
#      (the bot account, jjAsAiHelper1); this script never prints a token.

set -u

readonly REPO='jjrohrer/PrimarilyPaper'
readonly REVIEWER='jjrohrer'
readonly FIELDS='number,title,state,isDraft,headRefName,baseRefName,reviewRequests,url'

usage() {
    sed -n '6,12p' "$0" | cut -c3- >&2
    exit 3
}

die() {
    echo "$1" >&2
    exit 3
}

requireNumber() {
    [[ "${1:-}" =~ ^[0-9]+$ ]] || die "not a PR number: '${1:-}'"
}

requireReadable() {
    [[ -r "${1:-}" ]] || die "cannot read body file: '${1:-}'"
}

command -v gh >/dev/null 2>&1 || die 'missing gh (brew install gh, then gh auth login)'
gh auth status --active --hostname github.com >/dev/null 2>&1 || die 'gh is not logged in (run: gh auth login)'

case "${1:-}" in
    find)
        [[ -n "${2:-}" ]] || usage
        gh pr list --repo "${REPO}" --head "$2" --json "${FIELDS}"
        ;;
    get)
        requireNumber "${2:-}"
        gh pr view "$2" --repo "${REPO}" --json "${FIELDS}"
        ;;
    create-draft)
        [[ -n "${2:-}" && -n "${3:-}" ]] || usage
        requireReadable "${4:-}"
        gh pr create --repo "${REPO}" --draft --base "$2" --head "${5:-$(git branch --show-current)}" --title "$3" --body-file "$4"
        ;;
    update)
        requireNumber "${2:-}"
        requireReadable "${3:-}"
        if [[ -n "${4:-}" ]]; then
            gh pr edit "$2" --repo "${REPO}" --body-file "$3" --title "$4"
        else
            gh pr edit "$2" --repo "${REPO}" --body-file "$3"
        fi
        ;;
    request-review)
        requireNumber "${2:-}"
        gh pr edit "$2" --repo "${REPO}" --add-reviewer "${REVIEWER}"
        ;;
    checks)
        requireNumber "${2:-}"
        gh pr checks "$2" --repo "${REPO}" --watch --interval 30
        ;;
    *)
        usage
        ;;
esac

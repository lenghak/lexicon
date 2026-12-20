# Contributing

## Local Setup

Install moon (the standalone binary used to orchestrate tasks):

    curl -fsSL https://moonrepo.dev/install/moon.sh | bash

Install JavaScript dependencies (this also installs the git hooks):

    bun install

Validate hooks:

    bunx lefthook validate

Install the recommended VS Code extensions when prompted (`.vscode/extensions.json`). Shared editor and formatter settings live in `.editorconfig`, `.vscode/settings.json`, `.moon/toolchains.yml`, and `rustfmt.toml`.

## Checks

Polyglot build, lint, and test tasks run through moon:

    moon check --all
    moon run :lint
    moon run :format

`moon run :lint` runs clippy (Rust), `go vet` (Go), and oxlint (JS/TS). `moon run :format` checks rustfmt, gofmt, and oxfmt.

JavaScript and config file tooling runs through bun:

    bun run lint
    bun run format:config:check

## Commit Messages

Follow Conventional Commits. commitlint validates messages via the `commit-msg` hook.

Create commits with Cocogitto:

    cog commit feat "add user lockout" iam
    cog commit fix "prevent duplicate registration" account
    cog commit docs "update setup guide" repo

## Releases

Cocogitto manages versions, tags, and changelogs:

    cog bump --auto --dry-run
    cog bump --auto

Run releases from `main` with a clean working tree.

## Branch Naming

    feature/*
    bugfix/*
    hotfix/*
    build/*

## Pull Requests

- Keep PRs focused
- One logical change per PR

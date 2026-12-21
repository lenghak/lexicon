<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://shieldcn.dev/header/surface.svg?title=Lexicon&amp;subtitle=Polyglot%20monorepo%20%C2%B7%20moon%20%C2%B7%20Bun&amp;mode=dark&amp;logo=https%3A%2F%2Fgithub.com%2Flenghak%2Flexicon%2Fraw%2Fmain%2Fassets%2Ficon.png" width="100%" />
  <img alt="Lexicon — Polyglot monorepo · moon · Bun" src="https://shieldcn.dev/header/surface.svg?title=Lexicon&amp;subtitle=Polyglot%20monorepo%20%C2%B7%20moon%20%C2%B7%20Bun&amp;mode=light&amp;logo=https%3A%2F%2Fgithub.com%2Flenghak%2Flexicon%2Fraw%2Fmain%2Fassets%2Ficon.png" width="100%" />
</picture>

<!-- Badgely.dev — dynamic soft widgets -->
[![Last commit](https://badgely.dev/github/last-commit/Lenghak/lexicon?style=soft&icon=clock&theme=auto)](https://github.com/Lenghak/lexicon/commits/main)
[![Repository card](https://badgely.dev/github/repo/Lenghak/lexicon?style=soft&theme=auto)](https://github.com/Lenghak/lexicon)
[![Star Lenghak/lexicon](https://badgely.dev/github/button/Lenghak/lexicon?theme=auto)](https://github.com/Lenghak/lexicon)

<!-- shieldcn.dev — adaptive shadcn-style tool badges -->
<p>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://shieldcn.dev/badge/moon-2.6.10.svg?variant=outline&logo=moonrepo&mode=dark" />
    <img alt="moon 2.6.10" src="https://shieldcn.dev/badge/moon-2.6.10.svg?variant=outline&logo=moonrepo&mode=light" />
  </picture>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://shieldcn.dev/badge/Bun-1.4.5.svg?variant=outline&logo=bun&mode=dark" />
    <img alt="Bun 1.4.5" src="https://shieldcn.dev/badge/Bun-1.4.5.svg?variant=outline&logo=bun&mode=light" />
  </picture>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://shieldcn.dev/badge/Rust-1.100.svg?variant=outline&logo=rust&mode=dark" />
    <img alt="Rust 1.100" src="https://shieldcn.dev/badge/Rust-1.100.svg?variant=outline&logo=rust&mode=light" />
  </picture>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://shieldcn.dev/badge/Go-1.27.svg?variant=outline&logo=go&mode=dark" />
    <img alt="Go 1.27" src="https://shieldcn.dev/badge/Go-1.27.svg?variant=outline&logo=go&mode=light" />
  </picture>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://shieldcn.dev/badge/oxlint-oxfmt.svg?variant=outline&logo=oxc&mode=dark" />
    <img alt="oxlint + oxfmt" src="https://shieldcn.dev/badge/oxlint-oxfmt.svg?variant=outline&logo=oxc&mode=light" />
  </picture>
</p>

</div>

Polyglot monorepo orchestrated with [moon](https://moonrepo.dev/) (Rust/Go tasks) and [Bun](https://bun.sh/) (JS/TS dependencies and tooling).

## Stack

| Concern                  | Tool                    | Where                                   |
| ------------------------ | ----------------------- | --------------------------------------- |
| Build, lint, check, test | moon 2.6.10             | `.moon/`, `moon.yml`                    |
| Rust exercises           | Cargo                   | `exercism/rust/*/Cargo.toml`            |
| Rust format              | rustfmt                 | `rustfmt.toml`, `.editorconfig`         |
| Rust lint                | clippy                  | `.moon/tasks/rust.yml`                  |
| Go module                | Go 1.27+                | `exercism/go/go.mod`                    |
| JS/TS packages & scripts | Bun 1.4.5               | `package.json`, `bun.lock`              |
| JS/TS lint               | oxlint                  | `.oxlintrc.json`                        |
| JSON/YAML/TOML format    | oxfmt                   | `.oxfmtrc.json`                         |
| Exercism download/submit | Exercism CLI 3.5.9      | `exercism/`                             |
| Editor & config style    | VS Code + EditorConfig  | `.vscode/`, `.editorconfig`             |
| Commit message lint      | commitlint              | `commitlint.config.mjs`, `lefthook.yml` |
| Changelog & releases     | Cocogitto (`cog`) 7.0.0 | `cog.toml`                              |
| Git hooks                | Lefthook                | `lefthook.yml`                          |

> **JS/TS and moon:** moon orchestrates the root `lint` and `format` tasks, while JS/TS dependencies and scripts remain managed by Bun.

## Prerequisites

- **moon** 2.6.10 (standalone binary):

  ```sh
  curl -fsSL https://moonrepo.dev/install/moon.sh | bash
  export PATH="$HOME/.local/bin:$PATH"
  ```

- **Rust** 1.100 or newer with `rustfmt`, `clippy`, `rust-analyzer`, and `rust-src` for Rust exercises (`.moon/toolchains.yml` configures the stable channel and components)
- **Go** 1.27 or newer
- **Bun** 1.4.5
- **Exercism CLI** 3.5.9 (optional, for downloading and submitting exercises): <https://exercism.org/cli-walkthrough>
- **Cocogitto** 7.0.0 (provides the `cog` binary):

  ```sh
  cargo install cocogitto --version 7.0.0 --locked
  ```

## Setup

```sh
bun install                  # installs JS deps and Lefthook git hooks (prepare)
bunx lefthook validate
moon check --all
```

Open the repository in VS Code and install the recommended extensions from `.vscode/extensions.json` for shared format-on-save, linting, and language diagnostics.

## Repository layout

```text
.
├── exercism/
│   ├── go/                  # Go module + Exercism Go exercises
│   ├── kotlin/
│   │   └── hello-world/     # Exercism Kotlin exercise
│   └── rust/                # Cargo workspace + Exercism Rust exercises
│       ├── Cargo.toml
│       ├── Cargo.lock
│       └── difference-of-squares/  # Exercism Rust exercise (Cargo crate)
├── packages/                # future JS/TS workspace packages (workspaces: packages/*)
├── .editorconfig            # shared indentation, newline, and line-length rules
├── .vscode/                 # VS Code formatter/linter settings and extension recommendations
├── .moon/                   # moon workspace, toolchains, and shared tasks
├── moon.yml                 # root project tasks (oxlint/oxfmt)
├── rustfmt.toml             # Rust formatting rules (edition 2024, 100-column width)
├── cog.toml                 # Cocogitto changelog/release config
├── commitlint.config.mjs    # Conventional Commits rules
└── lefthook.yml             # commit-msg, pre-commit, pre-push hooks
```

## Commands

### moon (Rust/Go)

```sh
moon projects                  # show discovered projects
moon tasks                     # show available tasks
moon check --all               # build and test all projects
moon run :lint                 # lint all projects
moon run :format               # validate formatting in all projects
moon run exercism/rust/difference-of-squares:test
```

Use `moon check --closest` from an exercise directory to run only that project's checks.

### JS/TS and config files (Bun)

```sh
bun run lint                  # oxlint
bun run format:config:check   # oxfmt --check on json/yaml/toml
bun run format:config         # apply oxfmt
```

### Git hooks (Lefthook)

```sh
bunx lefthook validate
bunx lefthook run pre-commit
```

- **commit-msg:** commitlint
- **pre-commit:** whitespace check, oxfmt on staged config files, oxlint on staged JS/TS files
- **pre-push:** `moon check --all`

### Exercism CLI

The Exercism workspace is the repository's `exercism/` directory, so exercises live at `exercism/<track>/<exercise-slug>`.

Install the [Exercism CLI](https://exercism.org/cli-walkthrough), then configure it once with the API token from <https://exercism.org/settings/api_cli> (do not commit the token):

```sh
exercism configure --token=<your-token> --workspace="$PWD/exercism"
```

Download new exercises into the repo:

```sh
exercism download --track=rust --exercise=difference-of-squares
```

For exercises already in the repo, `exercism download --force` can overwrite local solution files; back up `src/lib.rs` first if you need to refresh `.exercism/` metadata.

Validate and submit the current solution:

```sh
cd exercism/rust/difference-of-squares
moon check --closest          # test, clippy, and rustfmt
exercism submit               # submits files listed in .exercism/config.json
```

`.exercism/` holds local CLI state (including your solution UUID) and is ignored by Git; `exercism download` creates it. The exercise directory name must match the Exercism slug for `exercism submit` to work.

## Commit conventions

Commits follow [Conventional Commits](https://www.conventionalcommits.org/) and are validated by commitlint via the `commit-msg` hook.

Allowed types: `build`, `chore`, `ci`, `docs`, `feat`, `fix`, `perf`, `refactor`, `revert`, `style`, `test`.

Create commits with Cocogitto (validates the format before committing):

```sh
cog commit feat "add two sum" go
cog commit fix "handle empty input"
```

## Releases and changelog

Cocogitto (`cog.toml`) manages versions, tags, and changelogs on `main`:

```sh
cog bump --auto --dry-run   # preview the next version (e.g. 0.1.0, go-0.1.0)
cog bump --auto             # update CHANGELOG.md, commit, and create tags
cog changelog               # preview the changelog
```

- Bump rules: `feat` → minor, `fix` → patch, breaking change (`!` / `BREAKING CHANGE`) → major; other types are included in the changelog without forcing a bump.
- Package `go` tracks `exercism/go`; add new packages under `[monorepo.packages]` in `cog.toml` as they are created.
- Run releases on `main` with a clean working tree (`branch_whitelist = ["main"]`).

## Notes

- moon discovers Rust exercises via `exercism/rust/*/Cargo.toml` and the Go module via `exercism/go/go.mod`; shared tasks live in `.moon/tasks/`.
- Rust builds and tests stay with Cargo, Go with the Go toolchain, and JS/TS dependencies with Bun. moon orchestrates and caches the tasks across projects.
- Deno and Nx were removed; `go.work` was removed because it was empty and broke Go module resolution.
- Legacy Go exercises live under `exercism/go`, legacy Rust workspace crates under `exercism/rust`, and the Kotlin exercise under `exercism/kotlin/hello-world` (old Nx/Trunk boilerplate and `spring-boot` were intentionally not imported).
- Editor setup is consistent across `.editorconfig`, `.vscode/settings.json`, and each language formatter: Oxfmt/Oxlint for JS/TS and JSON/YAML/TOML, rust-analyzer + rustfmt + clippy for Rust, and gopls/gofmt for Go. `.vscode/extensions.json` recommends the matching extensions.

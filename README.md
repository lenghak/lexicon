<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/icon.png">
    <source media="(prefers-color-scheme: light)" srcset="assets/icon-light.png">
    <img src="assets/icon.png" alt="Lexicon icon" width="128" />
  </picture>
</p>

# Lexicon

Polyglot monorepo orchestrated with [Pants 2](https://www.pantsbuild.org/) (Go/Python/Shell) and [Bun](https://bun.sh/) (JS/TS dependencies and tooling).

## Stack

| Concern                 | Tool                   | Where                                  |
| ----------------------- | ---------------------- | -------------------------------------- |
| Build, lint, check, test | Pants 2.34.0           | `pants.toml`, `**/BUILD`               |
| Go module               | Go 1.27+               | `exercism/go/go.mod`                   |
| JS/TS packages & scripts | Bun 1.4.5              | `package.json`, `bun.lock`             |
| JS/TS lint              | oxlint                 | `.oxlintrc.json`                       |
| JSON/YAML/TOML format   | oxfmt                  | `.oxfmtrc.json`                        |
| Commit message lint     | commitlint             | `commitlint.config.mjs`, `lefthook.yml` |
| Changelog & releases    | Cocogitto (`cog`) 7.0.0 | `cog.toml`                             |
| Git hooks               | Lefthook               | `lefthook.yml`                         |

> **JS/TS and Pants:** Pants's JS backend supports npm, pnpm, and yarn, not Bun. JS/TS and JS-side tooling are intentionally managed by Bun and are not part of the Pants target graph.

## Prerequisites

- **Pants launcher** (pins `2.34.0` from `pants.toml`):

  ```sh
  curl --proto '=https' --tlsv1.2 -fsSL https://static.pantsbuild.org/setup/get-pants.sh | bash
  export PATH="$HOME/.local/bin:$PATH"
  ```

- **Go** 1.27 or newer (on `PATH`, or discoverable by Pants)
- **Bun** 1.4.5
- **Cocogitto** 7.0.0 (provides the `cog` binary):

  ```sh
  cargo install cocogitto --version 7.0.0 --locked
  ```

## Setup

```sh
bun install                  # installs JS deps and Lefthook git hooks (prepare)
bunx lefthook validate
pants tailor --check ::
```

## Repository layout

```text
.
├── exercism/go/             # Go module + exercises (go_mod / go_package targets)
│   ├── BUILD                # go_mod target
│   ├── darts/BUILD          # go_package target
│   ├── difference_of_squares/
│   └── hamming/
├── packages/                # future JS/TS workspace packages (workspaces: packages/*)
├── pants.toml               # Pants version and backend/tool options
├── cog.toml                 # Cocogitto changelog/release config
├── commitlint.config.mjs    # Conventional Commits rules
└── lefthook.yml             # commit-msg, pre-commit, pre-push hooks
```

## Commands

### Pants (Go/Python/Shell)

```sh
pants list ::                  # show all targets
pants lint check test ::       # lint + format validation + compile + tests
pants fmt ::                   # auto-format sources (gofmt, black, ruff, shfmt)
pants tailor --check ::        # verify BUILD files are up to date
```

Note: in Pants 2.34, `pants lint` also validates formatter output; `pants fmt` rewrites files.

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
- **pre-push:** `pants lint check test ::`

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

- Pants backends enabled: Go, Python (black, ruff check/format), Shell (shellcheck, shfmt), BUILD file formatting. Python and Shell targets will be picked up automatically when sources are added.
- Deno and Nx were removed; `go.work` was removed because it was empty and broke Go module resolution. Cargo/Rust and Java/Gradle are not configured yet.

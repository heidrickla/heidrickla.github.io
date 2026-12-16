# Development

How to change `site-gen` and the portfolio. Usage is in the [README](../README.md).

## Layout

| File | Contents |
|---|---|
| `src/main.rs` | the run: list, inspect, build the page, write `_site/` and download images |
| `src/github.rs` | API and raw-file reads, the optional response cache |
| `src/classify.rs` | integration, add-on or other, and the icon path |
| `src/readme.rs` | first image, first sentence, relative URL resolution |
| `src/render.rs` | the HTML page and the `projects.json` model |
| `src/config.rs` | `site.toml` parsing |
| `assets/` | stylesheet and favicon, compiled into the binary |
| `tests/fixtures/` | recorded API responses and READMEs for the tests |

## Gates

Each runs in CI on the forge (`.gitea/workflows/check.yml`) and must pass before a change lands.

| Command | Checks |
|---|---|
| `cargo fmt --check` | formatting |
| `cargo clippy --locked --all-targets -- -D warnings` | lints |
| `cargo test --locked` | unit tests on fixtures; none reach the network |
| `cargo deny check advisories` | dependency advisories; fix by upgrading |

## Changes

- A new rule in classification or README parsing gets a fixture under `tests/fixtures/` and a test beside the code.
- The shipped `site.toml` is parsed by a test (`config::tests`); keep it in step when the `featured` or `major` lists or the groups change.
- Commit messages follow Conventional Commits (`type(scope): description`).

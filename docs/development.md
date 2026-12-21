# Development

How to change `site-gen` and the portfolio. Usage is in the [README](../README.md).

## Layout

| File | Contents |
|---|---|
| `src/main.rs` | repository selection, image downloads and `_site/` generation |
| `src/github.rs` | API and raw-file reads, the optional response cache |
| `src/classify.rs` | integration, add-on or other, and the icon path |
| `src/readme.rs` | first image, first sentence, relative URL resolution |
| `src/render.rs` | the HTML page and the `projects.json` model |
| `src/config.rs` | `site.toml` parsing |
| `assets/` | CSS, script, icons, line art and the Manrope Latin variable font from `@fontsource-variable/manrope` 5.3.2, compiled into the binary |
| `tests/fixtures/` | recorded API responses and READMEs for the tests |

## Project selection

| Repository contents | Directory entry |
|---|---|
| `custom_components/<name>/manifest.json` | Home Assistant integration, with a HACS badge if a root `hacs.json` exists |
| `config.yaml` or `config.json` with a `slug` in the root or one folder down | Home Assistant add-on |
| Other projects listed in `major` | Major projects |
| Remaining projects | More projects |

Home Assistant icons come from the integration's `brand/icon.png`, a root `brand/icon.png` or an add-on's icon or logo. A missing icon gets an initial. For screenshots the first explicit `image` in `featured` or `major` wins. Otherwise the generator uses the first non-badge image in the README. It identifies PNG, JPEG, GIF, WebP and AVIF by their bytes.

The HTML uses an 88-pixel copy for a 44-pixel Home Assistant icon. For screenshots, the browser can choose between a 700-pixel copy and the original according to screen size and pixel density. The generator only makes these copies for static, square or landscape PNGs up to 2048 pixels on each side, and only when they save bytes. The feed always links to the original files.

The renderer applies `[display]` when building HTML. Keep this separate from the serialized `projects.json` feed. The icon symbols and the contents of `assets/site.js` are embedded in the page. The script in the head selects the layout before the first paint. The final script reveals the controls once they work. With JavaScript disabled, the section links stay visible and the slides scroll normally.

To try a different configuration, pass its path as the first argument after `--`.

```sh
SITE_GEN_CACHE=1 cargo run --locked --release -- site.toml
```

## Checks and publishing

Forge runs formatting, lint and tests on `main` and `queue/**` pushes. GitHub Pages runs the tests, generates the site with the workflow token and deploys `_site/` on pushes to `main`, daily at 09:17 UTC and on manual dispatch.

| Command | Checks |
|---|---|
| `cargo fmt --check` | formatting |
| `cargo clippy --locked --all-targets -- -D warnings` | lints |
| `cargo test --locked` | offline tests with recorded fixtures |
| `cargo deny check` | local dependency, license and source checks |

For presentation changes, preview both themes on phone and desktop widths. Check the slideshow with the keyboard, swipe and reduced motion. Try a repository name and an unmatched search, then clear the search. With a slow connection, check that the mobile header keeps its height while the directory loads. Check the navigation with JavaScript disabled. Compare the directory links with the distinct URLs in `projects.json`.

## Changes

- A new rule in classification or README parsing gets a fixture under `tests/fixtures/` and a test beside the code.
- The `config::tests` module parses the shipped `site.toml`. Keep the tests in step when the `featured` or `major` lists or the groups change.
- Commit messages follow Conventional Commits (`type(scope): description`).

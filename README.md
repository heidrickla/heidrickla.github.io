# heidrickla.github.io

The project portfolio at https://heidrickla.github.io, built by `site-gen`, a Rust program that reads the public GitHub repositories of `heidrickla` and writes a static site to `_site/`: a featured carousel of screenshots, then Home Assistant, Major projects and More projects.

Live site: https://heidrickla.github.io. Its card images come from each repository's own README, so this repository stores none.

## Quickstart

Requirements: Rust stable with edition 2024 (CI builds with 1.98.1), network access to `api.github.com` and `raw.githubusercontent.com`, and a GitHub token in `GITHUB_TOKEN` for a full run.

```
GITHUB_TOKEN=<token> cargo run --release
```

It prints one line per repository and ends with a count, for example:

```
site-gen: 45 repositories (10 carousel slides, 21 Home Assistant, 9 major, 15 more), 91 API calls, wrote _site/
```

Preview with any static server:

```
python3 -m http.server 8000 --directory _site
```

## Output

| File | Contents |
|---|---|
| `_site/index.html` | the portfolio page |
| `_site/projects.json` | the same page data as JSON, for other sites to build from; each repository appears once, in `featured` (the carousel) or else in its section |
| `_site/img/` | carousel and Major projects screenshots and Home Assistant icons, typed by their bytes (PNG, JPEG, GIF, WebP, AVIF) |
| `_site/style.css`, `_site/favicon.svg`, `_site/.nojekyll` | static assets |

## How it builds

For each public repository that is not a fork and not archived, `site-gen` reads the git tree and the README (two API calls) and decides:

| Found in the tree | Result |
|---|---|
| `custom_components/<x>/manifest.json` | Home Assistant section, Integration badge |
| root `hacs.json` on an integration | HACS badge |
| `config.yaml` or `config.json` declaring a `slug`, at the root or one folder down | Home Assistant section, Add-on badge |
| anything else | More projects, or Major projects when `site.toml` lists it under `major` |

| Picture | Source |
|---|---|
| Home Assistant icon | first of `custom_components/*/brand/icon.png`, `brand/icon.png`, `<add-on folder>/icon.png`, `<add-on folder>/logo.png`; otherwise an initial |
| Carousel and Major projects screenshot | `image` in `site.toml` (`featured` or `major`), else the README's first image that is not a badge |

Descriptions come from GitHub; an empty one is replaced by the README's first sentence.

The carousel shows one large screenshot at a time and links each slide to its repository. It advances every six seconds, stops while the pointer or keyboard focus is on it, and has Previous, Next, Pause and one dot per slide; the arrow keys move it, and touch screens swipe it. With reduced motion asked for it starts paused. Without JavaScript the slides form a row that scrolls and snaps. Carousel repositories still appear in their own section.

| Workflow | Runs on | Does |
|---|---|---|
| `.github/workflows/pages.yml` (GitHub) | push to `main`, daily at 09:17 UTC, by hand | tests, `site-gen` with the workflow's `GITHUB_TOKEN`, deploy of `_site/` to GitHub Pages |
| `.gitea/workflows/check.yml` (forge) | push to `main` and `queue/**`, by hand | `cargo fmt --check`, Clippy with `-D warnings`, `cargo test`; no deploy and no network in tests |

## site.toml

| Key | Meaning |
|---|---|
| `owner` | GitHub account to read |
| `name`, `eyebrow`, `headline` | header text |
| `summary` | intro line; `{integrations}` and `{addons}` become counted phrases |
| `featured` | `{ repo, image? }`: the carousel's first slides, in order; `image` is a repository path or a URL |
| `major` | `{ repo, image? }`: large applications outside Home Assistant, in display order; each gets a card in Major projects, and each with a screenshot joins the carousel after `featured` |
| `[groups]` | tag title to repository names for More projects, in display order |

Ungrouped repositories in More projects are tagged by topic (`firmware`, `reverse-engineering`, `research`, `security-research`) or by language.

A path given as the first argument replaces `site.toml`: `cargo run --release -- other.toml`.

## Environment

| Variable | Effect |
|---|---|
| `GITHUB_TOKEN` | authenticates API calls; without it the unauthenticated limit of 60 calls an hour applies |
| `SITE_GEN_CACHE=1` | keeps every response in `target/api-cache/` and reuses it on the next run |

## Troubleshooting

| Symptom | Fix |
|---|---|
| `site-gen: listing repositories: HTTP 403` (or 429), or the same status on `tree of <repo>` | The unauthenticated limit ran out (a full run needs about two calls per repository). Set `GITHUB_TOKEN`, or set `SITE_GEN_CACHE=1` so a rerun reuses the responses already fetched. |
| `note: featured <repo>` or `note: major <repo> is not a listed public repository` | The entry names a repository that is private, archived, a fork or misspelled. |
| `note: major <repo> is a Home Assistant repository` | `major` takes repositories outside Home Assistant; the repository stays in the Home Assistant section. |

## Links

| Document | Contents |
|---|---|
| [docs/development.md](docs/development.md) | contribution guide: gates, tests, commit rules |
| [LICENSE](LICENSE) | MIT |

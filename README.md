# heidrickla.github.io

[Browse Lewis Heidrick's open source projects](https://heidrickla.github.io/) in a searchable portfolio built from public GitHub repositories by `site-gen`, a static site generator written in Rust.

[![Featured Airgap SecOps project, section navigation, project search and Home Assistant integrations](docs/portfolio.png)](https://heidrickla.github.io/)

Press `/` to search by name, repository, description, section or tag. Try `HACS` or `backup`. Press Escape to clear the search. Use the arrow keys, swipe or choose a project in the slideshow. Visitors who prefer reduced motion start with the slideshow paused.

## Build and preview

Use stable Rust with edition 2024 support and network access to `api.github.com` and `raw.githubusercontent.com`. Set `GITHUB_TOKEN` in the environment for a full build. The first run downloads the dependencies and project images.

```sh
SITE_GEN_CACHE=1 cargo run --locked --release
```

The last line gives the repository counts and output directory. A cached run can look like this.

```text
site-gen: 46 repositories (10 carousel slides, 21 Home Assistant, 9 major, 16 more), 0 API calls, wrote _site/
```

Open [the local preview](http://127.0.0.1:8000/) after starting any static server in `_site/`. With Python 3 installed, run this from the repository root.

```sh
python3 -m http.server 8000 --bind 127.0.0.1 --directory _site
```

Omit `SITE_GEN_CACHE=1` to fetch current data. The generator replaces `_site/` on each build. Edit `site.toml` and the source files to keep your changes.

## Customize the page

| Setting in `site.toml` | Purpose |
|---|---|
| `owner`, `name` | GitHub account and display name |
| `headline`, `eyebrow`, `summary` | Page heading for screen readers, footer heading and description. The generator expands `{integrations}` and `{addons}` into counts. |
| `featured` | First slides in order. Each entry names a `repo` and optionally an `image` path or URL. |
| `major` | Larger applications outside Home Assistant. Each gets a card. Those with screenshots also join the slideshow. |
| `[groups]` | Ordered lists of repositories to tag in More projects. Others use a topic or language. |
| `[display]` | Optional titles and descriptions keyed by lowercase repository name. New projects default to GitHub or README text. |

For example, add this entry under `[display]` to change the visible title and description while keeping the repository name searchable.

```toml
"example-repo" = { title = "Example", summary = "Compare backup sizes across machines." }
```

## Published files

The HTML, CSS, SVGs, images and [Manrope font](assets/manrope-license.txt) are served from the same site. The project directory, section links and scrollable slides work without JavaScript. The page script adds search, slideshow controls, section highlighting and a saved light or dark theme.

[projects.json](https://heidrickla.github.io/projects.json) keeps each repository once, in `featured` or its directory section. It preserves the source names and descriptions even when the page has custom text.

## Troubleshooting

| Symptom | Fix |
|---|---|
| GitHub returns HTTP 403 or 429 while listing repositories or reading trees | Check the API limit and `GITHUB_TOKEN`. A fresh build uses about two API calls per project plus the repository list. Keep the cache enabled when retrying. |
| A project is missing | Check the repository name and visibility. The generator skips forks, archived repositories and private projects. |
| A major project appears under Home Assistant | Check the [classification rules](docs/development.md#project-selection). Home Assistant projects keep their own section. |

See the [development and contribution guide](docs/development.md), [MIT license](LICENSE) and [Manrope license](assets/manrope-license.txt).

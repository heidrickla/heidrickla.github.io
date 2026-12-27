mod classify;
mod config;
mod github;
mod readme;
mod render;

use classify::{Classification, Kind};
use config::SiteConfig;
use github::{Http, Repo};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

const OUT_DIR: &str = "_site";
const CACHE_DIR: &str = "target/api-cache";
const STYLE: &str = include_str!("../assets/style.css");
const FAVICON: &str = include_str!("../assets/favicon.svg");

/// Topics that tag an ungrouped repository when site.toml does not.
const TOPIC_TAGS: [(&str, &str); 4] = [
    ("firmware", "Firmware"),
    ("reverse-engineering", "Reverse engineering"),
    ("research", "Research"),
    ("security-research", "Research"),
];

struct Project {
    repo: Repo,
    class: Classification,
    desc: String,
    shot: Option<readme::Image>,
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("site-gen: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let config_path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "site.toml".into());
    let text =
        std::fs::read_to_string(&config_path).map_err(|e| format!("reading {config_path}: {e}"))?;
    let config = SiteConfig::parse(&text).map_err(|e| format!("{config_path}: {e}"))?;

    let token = std::env::var("GITHUB_TOKEN")
        .ok()
        .filter(|t| !t.trim().is_empty());
    let cache =
        (std::env::var("SITE_GEN_CACHE").as_deref() == Ok("1")).then(|| PathBuf::from(CACHE_DIR));
    eprintln!(
        "site-gen: {} GitHub API, cache {}",
        if token.is_some() {
            "authenticated"
        } else {
            "unauthenticated"
        },
        if cache.is_some() { CACHE_DIR } else { "off" }
    );
    let http = Http::new(token, cache);

    let repos: Vec<Repo> = http
        .list_repos(&config.owner)?
        .into_iter()
        .filter(Repo::is_listed)
        .collect();
    let projects = inspect_all(repos, |repo| inspect(&http, &config.owner, repo))?;
    for project in &projects {
        eprintln!(
            "  {:<40} {:<12} icon={} shot={}",
            project.repo.name,
            project.class.kind.label().unwrap_or("-"),
            project.class.icon.as_deref().unwrap_or("-"),
            project.shot.as_ref().map_or("-", |s| s.url.as_str())
        );
    }

    let out = Path::new(OUT_DIR);
    clear_dir(out).map_err(|e| format!("clearing {OUT_DIR}: {e}"))?;
    std::fs::create_dir_all(out.join("img")).map_err(|e| format!("creating {OUT_DIR}: {e}"))?;

    let page = build_page(&http, &config, &projects, out);
    let html = render::page(&page, &config.display);
    let write = |name: &str, bytes: &[u8]| {
        std::fs::write(out.join(name), bytes).map_err(|e| format!("writing {name}: {e}"))
    };
    write("index.html", html.as_bytes())?;
    let json = serde_json::to_string_pretty(&page.portfolio())
        .map_err(|e| format!("encoding projects.json: {e}"))?;
    write("projects.json", json.as_bytes())?;
    write("style.css", STYLE.as_bytes())?;
    write("lines.svg", include_bytes!("../assets/lines.svg"))?;
    write("manrope.woff2", include_bytes!("../assets/manrope.woff2"))?;
    write(
        "manrope-license.txt",
        include_bytes!("../assets/manrope-license.txt"),
    )?;
    write("favicon.svg", FAVICON.as_bytes())?;
    write(".nojekyll", b"")?;
    eprintln!(
        "site-gen: {} repositories ({} carousel slides, {} Home Assistant, {} major, {} more), {} API calls, wrote {OUT_DIR}/",
        projects.len(),
        page.featured.len(),
        page.home_assistant.len(),
        page.major.len(),
        page.more.len(),
        http.api_calls.load(std::sync::atomic::Ordering::Relaxed)
    );
    Ok(())
}

/// `inspect` over the repositories, the projects in the listing's order. The first repository that
/// fails is the build's error.
fn inspect_all<T: Send>(
    repos: Vec<Repo>,
    inspect: impl Fn(Repo) -> Result<T, String> + Sync,
) -> Result<Vec<T>, String> {
    at_once(repos, inspect).into_iter().collect()
}

/// `work` over the items, sixteen at a time, the results in the items' order: nearly all of a build
/// is waiting on GitHub.
fn at_once<I: Send, T: Send>(items: Vec<I>, work: impl Fn(I) -> T + Sync) -> Vec<T> {
    let slots: Vec<Mutex<Option<T>>> = items.iter().map(|_| Mutex::new(None)).collect();
    let queue = Mutex::new(items.into_iter().enumerate());
    std::thread::scope(|scope| {
        for _ in 0..16 {
            scope.spawn(|| {
                loop {
                    let next = queue.lock().unwrap().next();
                    let Some((i, item)) = next else { return };
                    *slots[i].lock().unwrap() = Some(work(item));
                }
            });
        }
    });
    slots
        .into_iter()
        .map(|slot| slot.into_inner().unwrap().unwrap())
        .collect()
}

fn inspect(http: &Http, owner: &str, repo: Repo) -> Result<Project, String> {
    let paths = http.tree(owner, &repo)?;
    let readme_text = http.readme(owner, &repo)?;
    let slug_configs: Vec<String> = classify::addon_config_candidates(&paths)
        .into_iter()
        .filter(|p| {
            http.raw_text(owner, &repo, p)
                .is_some_and(|content| classify::declares_slug(p, &content))
        })
        .collect();
    let class = classify::classify(&paths, &slug_configs);
    let source = readme::Source {
        owner,
        repo: &repo.name,
        branch: &repo.default_branch,
        dir: readme::readme_dir(&paths),
    };
    let shot = readme_text
        .as_deref()
        .and_then(|md| readme::first_image(md, &source));
    let desc = repo
        .description
        .clone()
        .map(|d| d.trim().to_string())
        .filter(|d| !d.is_empty())
        .or_else(|| {
            readme_text
                .as_deref()
                .and_then(readme::first_paragraph_sentence)
        })
        .unwrap_or_default();
    Ok(Project {
        repo,
        class,
        desc,
        shot,
    })
}

fn build_page(http: &Http, config: &SiteConfig, projects: &[Project], out: &Path) -> render::Page {
    let find = |name: &str| {
        projects
            .iter()
            .find(|p| p.repo.name.eq_ignore_ascii_case(name))
    };

    let download_shot = |project: &Project| -> Option<render::Image> {
        let shot = match config.image_for(&project.repo.name) {
            Some(path) => {
                let source = readme::Source {
                    owner: &config.owner,
                    repo: &project.repo.name,
                    branch: &project.repo.default_branch,
                    dir: "",
                };
                readme::resolve(path, &source).map(|url| {
                    let alt = project
                        .shot
                        .as_ref()
                        .filter(|image| image.url == url)
                        .map(|image| image.alt.clone())
                        .unwrap_or_default();
                    readme::Image { url, alt }
                })
            }
            None => project.shot.clone(),
        };
        shot.and_then(|shot| {
            let alt = if shot.alt.is_empty() {
                format!("{} screenshot", project.repo.name)
            } else {
                shot.alt
            };
            download_image(
                http,
                &shot.url,
                out,
                &format!("{}-shot", file_stem(&project.repo.name)),
                alt,
                700,
            )
        })
    };

    // Major projects, in site.toml order.
    let mut major_projects: Vec<&Project> = Vec::new();
    for entry in &config.major {
        match find(&entry.repo) {
            Some(p) if p.class.kind == Kind::Other => {
                if !major_projects.iter().any(|m| m.repo.name == p.repo.name) {
                    major_projects.push(p);
                }
            }
            Some(p) => eprintln!(
                "note: major {} is a Home Assistant repository and stays in that section",
                p.repo.name
            ),
            None => eprintln!(
                "note: major {} is not a listed public repository",
                entry.repo
            ),
        }
    }
    let is_major = |p: &Project| major_projects.iter().any(|m| m.repo.name == p.repo.name);

    // Carousel: the featured entries, then every major project that has a screenshot.
    let mut slides: Vec<&Project> = Vec::new();
    for entry in &config.featured {
        match find(&entry.repo) {
            Some(p) if !slides.iter().any(|s| s.repo.name == p.repo.name) => slides.push(p),
            Some(_) => {}
            None => eprintln!(
                "note: featured {} is not a listed public repository",
                entry.repo
            ),
        }
    }
    // Each repository's screenshot, downloaded once however many places show it.
    let mut shown = slides.clone();
    for project in &major_projects {
        if !shown.iter().any(|p| p.repo.name == project.repo.name) {
            shown.push(project);
        }
    }
    let shots: std::collections::HashMap<&str, Option<render::Image>> =
        at_once(shown, |p| (p.repo.name.as_str(), download_shot(p)))
            .into_iter()
            .collect();
    let shot_of = |project: &Project| shots[project.repo.name.as_str()].clone();

    let mut featured = Vec::new();
    for project in &slides {
        let image = shot_of(project);
        featured.push(render::Card {
            name: project.repo.name.clone(),
            url: project.repo.html_url.clone(),
            desc: readme::first_sentence(&project.desc),
            tag: kind_or_language(project),
            badges: Vec::new(),
            image,
        });
    }
    for project in &major_projects {
        if slides.iter().any(|s| s.repo.name == project.repo.name) {
            continue;
        }
        let Some(image) = shot_of(project) else {
            continue;
        };
        slides.push(project);
        featured.push(render::Card {
            name: project.repo.name.clone(),
            url: project.repo.html_url.clone(),
            desc: readme::first_sentence(&project.desc),
            tag: kind_or_language(project),
            badges: Vec::new(),
            image: Some(image),
        });
    }

    let mut home_assistant: Vec<&Project> = projects
        .iter()
        .filter(|p| p.class.kind != Kind::Other)
        .collect();
    home_assistant.sort_by(|a, b| {
        let addon = |p: &Project| p.class.kind == Kind::Addon;
        (
            addon(a),
            std::cmp::Reverse(a.repo.stargazers_count),
            a.repo.name.to_lowercase(),
        )
            .cmp(&(
                addon(b),
                std::cmp::Reverse(b.repo.stargazers_count),
                b.repo.name.to_lowercase(),
            ))
    });
    let icons = at_once(home_assistant.clone(), |p| {
        p.class.icon.as_ref().and_then(|path| {
            let url = github::raw_url(&config.owner, &p.repo.name, &p.repo.default_branch, path);
            download_image(
                http,
                &url,
                out,
                &format!("{}-icon", file_stem(&p.repo.name)),
                String::new(),
                88,
            )
        })
    });
    let home_assistant_cards = home_assistant
        .into_iter()
        .zip(icons)
        .map(|(p, image)| {
            let mut badges: Vec<String> =
                p.class.kind.label().map(String::from).into_iter().collect();
            if p.class.kind == (Kind::Integration { hacs: true }) {
                badges.push("HACS".into());
            }
            render::Card {
                name: p.repo.name.clone(),
                url: p.repo.html_url.clone(),
                desc: readme::first_sentence(&readme::without_ha_opening(&p.desc)),
                tag: None,
                badges,
                image,
            }
        })
        .collect();

    let major_cards = major_projects
        .iter()
        .map(|p| render::Card {
            name: p.repo.name.clone(),
            url: p.repo.html_url.clone(),
            desc: readme::first_sentence(&p.desc),
            tag: p.repo.language.clone(),
            badges: Vec::new(),
            image: shot_of(p),
        })
        .collect();

    let mut more: Vec<(usize, String, &Project)> = projects
        .iter()
        .filter(|p| p.class.kind == Kind::Other)
        .filter(|p| !is_major(p))
        .map(|p| {
            let (order, tag) = config
                .group_of(&p.repo.name)
                .or_else(|| {
                    TOPIC_TAGS
                        .iter()
                        .find(|(topic, _)| p.repo.topics.iter().any(|t| t == topic))
                        .map(|(_, tag)| (usize::MAX - 1, tag.to_string()))
                })
                .or_else(|| p.repo.language.clone().map(|l| (usize::MAX, l)))
                .unwrap_or((usize::MAX, String::new()));
            (order, tag, p)
        })
        .collect();
    more.sort_by_key(|(order, _, p)| (*order, p.repo.name.to_lowercase()));
    let more_cards = more
        .into_iter()
        .map(|(_, tag, p)| render::Card {
            name: p.repo.name.clone(),
            url: p.repo.html_url.clone(),
            desc: readme::first_sentence(&p.desc),
            tag: Some(tag).filter(|t| !t.is_empty()),
            badges: Vec::new(),
            image: None,
        })
        .collect();

    let integrations = projects
        .iter()
        .filter(|p| matches!(p.class.kind, Kind::Integration { .. }))
        .count();
    let addons = projects
        .iter()
        .filter(|p| p.class.kind == Kind::Addon)
        .count();
    let summary = config
        .summary
        .replace(
            "{integrations}",
            &render::counted(
                integrations,
                "Home Assistant integration",
                "Home Assistant integrations",
            ),
        )
        .replace("{addons}", &render::counted(addons, "add-on", "add-ons"));

    render::Page {
        owner: config.owner.clone(),
        name: config.name.clone(),
        eyebrow: config.eyebrow.clone(),
        headline: config.headline.clone(),
        summary: render::capitalise(&summary),
        featured,
        home_assistant: home_assistant_cards,
        major: major_cards,
        more: more_cards,
        built: utc_now(),
    }
}

/// A carousel slide's tag: the Home Assistant kind, else the main language.
fn kind_or_language(project: &Project) -> Option<String> {
    project
        .class
        .kind
        .label()
        .map(String::from)
        .or_else(|| project.repo.language.clone())
}

/// Empties the output folder but keeps it, so a local server running in it keeps working.
fn clear_dir(dir: &Path) -> std::io::Result<()> {
    if !dir.exists() {
        return Ok(());
    }
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            std::fs::remove_dir_all(&path)?;
        } else {
            std::fs::remove_file(&path)?;
        }
    }
    Ok(())
}

fn file_stem(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect()
}

/// The image type from its leading bytes; anything else (SVG, HTML error pages) is refused.
fn image_extension(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("png")
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("jpg")
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        Some("gif")
    } else if bytes.len() > 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some("webp")
    } else if bytes.len() > 12 && &bytes[4..12] == b"ftypavif" {
        Some("avif")
    } else {
        None
    }
}

/// Keep the full asset for the feed and high-density displays.
fn download_image(
    http: &Http,
    url: &str,
    out: &Path,
    stem: &str,
    alt: String,
    preview_width: u32,
) -> Option<render::Image> {
    let response = match http.get(url, "image/*") {
        Ok(r) if r.status == 200 => r,
        Ok(r) => {
            eprintln!("note: image {url}: HTTP {}", r.status);
            return None;
        }
        Err(e) => {
            eprintln!("note: {e}");
            return None;
        }
    };
    let Some(ext) = image_extension(&response.body) else {
        eprintln!("note: {url} is not a PNG, JPEG, GIF, WebP or AVIF image");
        return None;
    };
    let src = format!("img/{stem}.{ext}");
    if let Err(e) = std::fs::write(out.join(&src), &response.body) {
        eprintln!("note: writing {src}: {e}");
        return None;
    }
    let thumbnail = small_png(&response.body, preview_width).and_then(|(original_width, data)| {
        let path = format!("img/{stem}-small.png");
        std::fs::write(out.join(&path), data).ok()?;
        Some(render::Thumbnail {
            src: path,
            width: preview_width,
            original_width,
        })
    });
    Some(render::Image {
        src,
        alt,
        thumbnail,
    })
}

/// Skip animation, oversized inputs and derivatives that would cost more to download.
fn small_png(bytes: &[u8], max_width: u32) -> Option<(u32, Vec<u8>)> {
    use image::{
        DynamicImage, ImageDecoder, Limits,
        codecs::png::{self, CompressionType, PngDecoder, PngEncoder},
        imageops::FilterType,
    };
    use std::io::Cursor;

    if image_extension(bytes) != Some("png") {
        return None;
    }
    let mut limits = Limits::default();
    limits.max_image_width = Some(2048);
    limits.max_image_height = Some(2048);
    limits.max_alloc = Some(32 * 1024 * 1024);
    let decoder = PngDecoder::with_limits(Cursor::new(bytes), limits).ok()?;
    let (width, height) = decoder.dimensions();
    if width <= max_width || height > width || decoder.is_apng().ok()? {
        return None;
    }
    let image = DynamicImage::from_decoder(decoder).ok()?;
    let thumbnail = image.resize(max_width, max_width, FilterType::Lanczos3);
    let mut data = Vec::new();
    let encoder = PngEncoder::new_with_quality(
        &mut data,
        CompressionType::Default,
        png::FilterType::Adaptive,
    );
    thumbnail.write_with_encoder(encoder).ok()?;
    (data.len() < bytes.len()).then_some((width, data))
}

/// "YYYY-MM-DD HH:MM" in UTC from the system clock.
fn utc_now() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    format_utc(secs)
}

fn format_utc(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    // Howard Hinnant's days-to-civil conversion.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02}",
        rem / 3_600,
        rem % 3_600 / 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png_fixture(w: u32, h: u32) -> Vec<u8> {
        use image::{ImageFormat, Rgba, RgbaImage};
        let image = RgbaImage::from_fn(w, h, |x, y| {
            Rgba([
                x as u8,
                (x * y) as u8,
                y as u8,
                if x > w / 2 { 255 } else { 0 },
            ])
        });
        let mut png = std::io::Cursor::new(Vec::new());
        image.write_to(&mut png, ImageFormat::Png).unwrap();
        png.into_inner()
    }

    #[test]
    fn png_candidate_is_smaller_and_preserves_shape_and_alpha() {
        let original = png_fixture(256, 128);
        let (width, bytes) = small_png(&original, 88).unwrap();
        assert_eq!(width, 256);
        assert!(bytes.len() < original.len());
        let preview = image::load_from_memory(&bytes).unwrap().into_rgba8();
        assert_eq!(preview.dimensions(), (88, 44));
        assert_eq!(preview.get_pixel(0, 0)[3], 0);
        assert_eq!(preview.get_pixel(87, 0)[3], 255);
    }

    #[test]
    fn keep_original_for_small_or_unsupported_images() {
        assert!(small_png(&png_fixture(88, 88), 88).is_none());
        assert!(small_png(&png_fixture(100, 150), 88).is_none());
        assert!(small_png(&png_fixture(2049, 36), 88).is_none());
        assert!(small_png(b"GIF89a", 88).is_none());
        assert!(small_png(b"\x89PNG\r\n\x1a\ninvalid", 88).is_none());
    }

    #[test]
    fn repositories_inspected_at_once_keep_their_order_and_an_error() {
        let repos: Vec<Repo> =
            serde_json::from_str(include_str!("../tests/fixtures/repos.json")).unwrap();
        let repos: Vec<Repo> = repos.iter().cycle().take(20).cloned().collect();
        let names: Vec<String> = repos.iter().map(|r| r.name.clone()).collect();
        let started = std::sync::Barrier::new(2);
        let first = std::sync::atomic::AtomicU32::new(0);
        let order = inspect_all(repos.clone(), |repo| {
            // The first two can only finish together, so they must run at once.
            if first.fetch_add(1, std::sync::atomic::Ordering::SeqCst) < 2 {
                started.wait();
            }
            Ok(repo.name)
        });
        assert_eq!(order.unwrap(), names);
        let failed = inspect_all(repos, |repo| match repo.name.as_str() {
            "tool" => Err("tree of tool: HTTP 500".to_string()),
            _ => Ok(()),
        });
        assert_eq!(failed.unwrap_err(), "tree of tool: HTTP 500");
    }

    #[test]
    fn utc_formatting() {
        assert_eq!(format_utc(0), "1970-01-01 00:00");
        assert_eq!(format_utc(951_782_400), "2000-02-29 00:00");
        assert_eq!(format_utc(1_793_276_100), "2026-10-29 12:15");
    }

    #[test]
    fn images_are_typed_by_content() {
        assert_eq!(image_extension(b"\x89PNG\r\n\x1a\nrest"), Some("png"));
        assert_eq!(image_extension(&[0xFF, 0xD8, 0xFF, 0xE0]), Some("jpg"));
        assert_eq!(image_extension(b"GIF89a..."), Some("gif"));
        assert_eq!(image_extension(b"RIFF\0\0\0\0WEBPVP8 "), Some("webp"));
        assert_eq!(image_extension(b"<svg xmlns="), None);
        assert_eq!(image_extension(b"<!doctype html>"), None);
    }

    #[test]
    fn file_stems_are_safe() {
        assert_eq!(file_stem("SSLReverseProxy"), "sslreverseproxy");
        assert_eq!(file_stem("../a b"), "---a-b");
    }
}

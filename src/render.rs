use std::fmt::Write as _;

/// Escapes text for HTML element content and quoted attribute values.
pub fn esc(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}

/// "one" to "twenty" in words, larger counts in digits.
pub fn number_word(n: usize) -> String {
    const WORDS: [&str; 21] = [
        "no",
        "one",
        "two",
        "three",
        "four",
        "five",
        "six",
        "seven",
        "eight",
        "nine",
        "ten",
        "eleven",
        "twelve",
        "thirteen",
        "fourteen",
        "fifteen",
        "sixteen",
        "seventeen",
        "eighteen",
        "nineteen",
        "twenty",
    ];
    WORDS
        .get(n)
        .map_or_else(|| n.to_string(), |w| w.to_string())
}

pub fn counted(n: usize, singular: &str, plural: &str) -> String {
    format!(
        "{} {}",
        number_word(n),
        if n == 1 { singular } else { plural }
    )
}

/// Upper-cases the first letter, for a sentence that starts with a counted phrase.
pub fn capitalise(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

#[derive(Clone, serde::Serialize)]
pub struct Image {
    pub src: String,
    pub alt: String,
    #[serde(skip)]
    pub thumbnail: Option<Thumbnail>,
}

#[derive(Clone)]
pub struct Thumbnail {
    pub src: String,
    pub width: u32,
    pub original_width: u32,
}

#[derive(Clone, serde::Serialize)]
pub struct Card {
    pub name: String,
    pub url: String,
    pub desc: String,
    /// Small label: language, group or Home Assistant kind.
    pub tag: Option<String>,
    /// Home Assistant cards: kind and HACS badges.
    pub badges: Vec<String>,
    pub image: Option<Image>,
}

/// The page as rendered: `featured` is the carousel, and every section lists all of its
/// repositories, carousel ones included.
pub struct Page {
    pub owner: String,
    pub name: String,
    pub eyebrow: String,
    pub headline: String,
    pub summary: String,
    pub featured: Vec<Card>,
    pub home_assistant: Vec<Card>,
    pub major: Vec<Card>,
    pub more: Vec<Card>,
    pub built: String,
}

/// `projects.json`, which mainloop.works builds from: every repository appears exactly
/// once, in `featured` (the carousel) or else in its section.
#[derive(serde::Serialize)]
pub struct Portfolio<'a> {
    pub owner: &'a str,
    pub name: &'a str,
    pub eyebrow: &'a str,
    pub headline: &'a str,
    pub summary: &'a str,
    pub featured: &'a [Card],
    pub home_assistant: Vec<&'a Card>,
    pub major: Vec<&'a Card>,
    pub more: Vec<&'a Card>,
    pub built: &'a str,
}

impl Page {
    pub fn portfolio<'s>(&'s self) -> Portfolio<'s> {
        let featured = &self.featured;
        let outside = |cards: &'s [Card]| -> Vec<&'s Card> {
            cards
                .iter()
                .filter(|c| !featured.iter().any(|f| f.url == c.url))
                .collect()
        };
        Portfolio {
            owner: &self.owner,
            name: &self.name,
            eyebrow: &self.eyebrow,
            headline: &self.headline,
            summary: &self.summary,
            featured: &self.featured,
            home_assistant: outside(&self.home_assistant),
            major: outside(&self.major),
            more: outside(&self.more),
            built: &self.built,
        }
    }
}

fn initial(name: &str) -> String {
    let letter = name
        .trim_start_matches("ha-")
        .chars()
        .find(|c| c.is_alphanumeric())
        .unwrap_or('?');
    esc(&letter.to_uppercase().to_string())
}

type DisplayMap = std::collections::HashMap<String, crate::config::Display>;

fn icon(id: &str) -> String {
    format!(r##"<svg class="icon icon-{id}" aria-hidden="true"><use href="#{id}"/></svg>"##)
}

struct Project<'a> {
    card: &'a Card,
    title: &'a str,
    summary: &'a str,
}

impl<'a> Project<'a> {
    fn new(card: &'a Card, display: &'a DisplayMap) -> Self {
        let copy = display.get(&card.name.to_ascii_lowercase());
        Self {
            card,
            title: copy.map_or(&card.name, |c| &c.title),
            summary: copy.map_or(&card.desc, |c| &c.summary),
        }
    }

    fn picture(&self, out: &mut String, class: &str, primary: bool) {
        if let Some(image) = &self.card.image {
            let priority = if primary {
                r#"fetchpriority="high""#
            } else {
                r#"loading="lazy""#
            };
            let logo = class == "logo";
            let src = match &image.thumbnail {
                Some(small) if logo => &small.src,
                _ => &image.src,
            };
            let (width, height) = if logo { (44, 44) } else { (700, 450) };
            let _ = write!(
                out,
                r#"<span class="{class}"><img src="{}" alt="{}" width="{width}" height="{height}" {priority}"#,
                esc(src),
                esc(&image.alt)
            );
            if !logo && let Some(small) = &image.thumbnail {
                let _ = write!(
                    out,
                    r#" srcset="{} {}w, {} {}w" sizes="(max-width: 60rem) calc(90vw - .8rem), min(50.4vw - .55rem, 43rem)""#,
                    esc(&small.src),
                    small.width,
                    esc(&image.src),
                    small.original_width
                );
            }
            out.push_str("></span>");
        } else {
            let _ = write!(
                out,
                r#"<span class="{class} fallback" aria-hidden="true">{}</span>"#,
                initial(self.title)
            );
        }
    }

    fn tile(&self, out: &mut String, section: &str) {
        let card = self.card;
        let _ = write!(
            out,
            r#"<li><a class="project" href="{}" data-repo="{}">"#,
            esc(&card.url),
            esc(&card.name)
        );
        match section {
            "integrations" => self.picture(out, "logo", false),
            "major" => self.picture(out, "thumbnail", false),
            _ => {}
        }
        let _ = write!(
            out,
            r#"<h3>{}</h3>{}<p>{}</p>"#,
            esc(self.title),
            icon("up"),
            esc(self.summary)
        );
        if !card.badges.is_empty() || card.tag.is_some() {
            out.push_str(r#"<span class="tags">"#);
            for tag in card.badges.iter().chain(&card.tag) {
                let _ = write!(out, "<span>{}</span>", esc(tag));
            }
            out.push_str("</span>");
        }
        out.push_str("</a></li>\n");
    }
}

fn carousel(out: &mut String, cards: &[Card], display: &DisplayMap) {
    if cards.is_empty() {
        return;
    }
    let total = cards.len();
    let controls = if total > 1 { " data-controls" } else { "" };
    let _ = write!(
        out,
        r#"<section id="featured" aria-roledescription="carousel" aria-label="Featured projects">
<div class="wrap showcase"{controls}>
<div class="track">"#
    );
    for (i, card) in cards.iter().enumerate() {
        let project = Project::new(card, display);
        let _ = write!(
            out,
            r#"<div role="group" aria-roledescription="slide" aria-label="{} of {total}">
<a class="slide" href="{}">
<div class="caption"><span class="eyebrow">{}Featured project"#,
            i + 1,
            esc(&card.url),
            icon("star")
        );
        if let Some(tag) = &card.tag {
            let _ = write!(out, "<span>{}</span>", esc(tag));
        }
        let _ = write!(
            out,
            r#"</span><h2>{}</h2><p>{}</p><span class="cta">View on GitHub{}</span></div>"#,
            esc(project.title),
            esc(project.summary),
            icon("up")
        );
        project.picture(out, "preview", i == 0);
        out.push_str("</a></div>\n");
    }
    out.push_str("</div>\n");
    if total > 1 {
        let _ = write!(
            out,
            r#"<div class="controls">
<button type="button" data-prev aria-label="Previous project">{}</button>
<button type="button" data-next aria-label="Next project">{}</button>
<span class="current">01</span><div class="markers">"#,
            icon("left"),
            icon("right")
        );
        for (i, card) in cards.iter().enumerate() {
            let _ = write!(
                out,
                r#"<button type="button" data-dot="{i}" aria-label="Show {0}" title="{0}"></button>"#,
                esc(Project::new(card, display).title)
            );
        }
        out.push_str(
            r#"</div><label class="picker"><select aria-label="Choose a featured project">"#,
        );
        for card in cards {
            let _ = write!(
                out,
                "<option>{}</option>",
                esc(Project::new(card, display).title)
            );
        }
        let _ = write!(
            out,
            r#"</select>{}</label><span>{total:02}</span>
<button type="button" data-pause aria-label="Pause slideshow">{}{}</button>
<span class="sr" role="status"></span></div>"#,
            icon("chevron"),
            icon("pause"),
            icon("play")
        );
    }
    out.push_str("</div></section>\n");
}

// The HTML can arrive in chunks. Select the layout before the first paint.
const PAGE_BOOT: &str = r#"<script>
document.documentElement.classList.add("js");
try { if (localStorage.getItem("theme") === "light") document.documentElement.dataset.theme = "light"; } catch {}
</script>"#;

pub fn page(page: &Page, display: &DisplayMap) -> String {
    let profile = format!("https://github.com/{}", esc(&page.owner));
    let name = esc(&page.name);
    let sections = [
        ("integrations", "Home Assistant", &page.home_assistant),
        ("major", "Major projects", &page.major),
        ("more", "More projects", &page.more),
    ];
    let mut out = String::with_capacity(64 * 1024);
    let _ = write!(
        out,
        r##"<!doctype html>
<html lang="en" data-theme="dark">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{name} | Open source projects</title>
<meta name="description" content="{}">
<meta name="color-scheme" content="dark light">
{PAGE_BOOT}
<link rel="icon" href="favicon.svg?v=2" type="image/svg+xml">
<link rel="preload" href="manrope.woff2" as="font" type="font/woff2" crossorigin>
{}<link rel="stylesheet" href="style.css?v=3">
</head>
<body id="top">
{}
<a href="#projects" class="skip">Skip to project directory</a>
<header class="mast"><div class="wrap bar">
<a href="#top" class="brand">{}<span>{name}</span></a>
<button type="button" class="menu" aria-label="Menu" aria-expanded="false" aria-controls="sections">{}{}</button>
<nav id="sections" aria-label="Projects">"##,
        esc(&page.summary),
        if page.featured.is_empty() {
            ""
        } else {
            "<link rel=\"preload\" href=\"lines.svg\" as=\"image\" fetchpriority=\"high\">\n"
        },
        include_str!("../assets/icons.svg"),
        icon("monogram"),
        icon("menu"),
        icon("close")
    );

    if !page.featured.is_empty() {
        out.push_str(r##"<a href="#featured">Featured</a>"##);
    }
    for (id, title, cards) in sections {
        if !cards.is_empty() {
            let _ = write!(out, r##"<a href="#{id}">{title}</a>"##);
        }
    }
    let _ = write!(
        out,
        r#"</nav>
<button type="button" id="theme-toggle" aria-label="Switch to light theme">{}{}</button>
<a href="{profile}" class="github" aria-label="GitHub profile of {name}">{}<span>GitHub</span>{}</a>
</div></header>
<main><h1 class="sr">{name} | {}</h1>"#,
        icon("sun"),
        icon("moon"),
        icon("github"),
        icon("up"),
        esc(&page.headline)
    );

    carousel(&mut out, &page.featured, display);

    out.push_str(r#"<div id="projects" class="wrap directory" tabindex="-1">"#);
    if sections.iter().any(|(_, _, cards)| !cards.is_empty()) {
        let _ = write!(
            out,
            r#"<search>{}<input type="search" aria-label="Search all projects" placeholder="Search all projects" autocomplete="off" aria-keyshortcuts="/"><kbd>/</kbd><button type="button" aria-label="Clear search" title="Clear search" hidden>{}</button></search>
<p class="results" role="status"></p>"#,
            icon("search"),
            icon("close")
        );
    }
    for (id, title, cards) in sections {
        if cards.is_empty() {
            continue;
        }
        let _ = write!(
            out,
            r#"<section id="{id}" aria-labelledby="{id}-title"><h2 id="{id}-title">{title}</h2>"#
        );
        if id == "integrations" {
            let addons = cards
                .iter()
                .filter(|c| c.badges.iter().any(|s| s == "Add-on"))
                .count();
            let integrations = cards.len() - addons;
            let _ = write!(
                out,
                r#"<p class="note">{integrations} integration{} and {addons} add-on{}</p>"#,
                if integrations == 1 { "" } else { "s" },
                if addons == 1 { "" } else { "s" }
            );
        }
        out.push_str("<ul>\n");
        for card in cards {
            Project::new(card, display).tile(&mut out, id);
        }
        out.push_str("</ul></section>\n");
    }
    let _ = writeln!(
        out,
        r##"</div></main>
<footer class="wrap"><div><strong>{}</strong><p>{}</p></div>
<div><a href="{profile}">github.com/{}{}</a><p>Updated {} UTC</p></div>
<a href="#top">Back to top{}</a></footer>
<script>{}</script>
</body></html>"##,
        esc(&page.eyebrow),
        esc(&page.summary),
        esc(&page.owner),
        icon("up"),
        esc(&page.built),
        icon("up"),
        include_str!("../assets/site.js")
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escaping_covers_markup_and_both_quotes() {
        assert_eq!(
            esc(r#"<a href="x">Tom & 'Jerry'</a>"#),
            "&lt;a href=&quot;x&quot;&gt;Tom &amp; &#39;Jerry&#39;&lt;/a&gt;"
        );
        assert_eq!(esc("plain"), "plain");
    }

    fn page(input: &Page) -> String {
        super::page(input, &DisplayMap::new())
    }

    fn card(name: &str) -> Card {
        Card {
            name: name.into(),
            url: format!("https://github.com/o/{name}"),
            desc: "D".into(),
            tag: None,
            badges: Vec::new(),
            image: Some(Image {
                thumbnail: None,
                src: format!("img/{name}.png"),
                alt: "A".into(),
            }),
        }
    }

    fn page_of(featured: Vec<Card>, ha: Vec<Card>, major: Vec<Card>, more: Vec<Card>) -> Page {
        Page {
            owner: "o".into(),
            name: "N".into(),
            eyebrow: "E".into(),
            headline: "H".into(),
            summary: "S".into(),
            featured,
            home_assistant: ha,
            major,
            more,
            built: "2026-10-29 00:00".into(),
        }
    }

    #[test]
    fn responsive_images_keep_the_original_feed_and_fallback() {
        let mut logo = card("logo");
        let mut shot = card("app");
        for (card, width) in [(&mut logo, 88), (&mut shot, 700)] {
            card.image.as_mut().unwrap().thumbnail = Some(Thumbnail {
                src: format!("img/{}-small.png", card.name),
                width,
                original_width: width * 2,
            });
        }
        let site = page_of(vec![shot.clone()], vec![logo], vec![shot], vec![]);
        let html = page(&site);
        assert!(html.contains(r#"src="img/logo-small.png""#));
        assert_eq!(html.matches(r#"src="img/app.png""#).count(), 2);
        assert_eq!(
            html.matches(r#"srcset="img/app-small.png 700w, img/app.png 1400w""#)
                .count(),
            2
        );
        let feed = serde_json::to_string(&site.portfolio()).unwrap();
        assert!(feed.contains("img/logo.png"));
        assert!(feed.contains("img/app.png"));
        assert!(!feed.contains("thumbnail"));
        assert!(!feed.contains("-small"));
    }

    #[test]
    fn projects_json_lists_each_repository_once_and_raw() {
        let page = page_of(
            vec![card("a<b"), card("ha-x")],
            vec![card("ha-x"), card("ha-y")],
            vec![card("a<b"), card("big")],
            vec![card("small")],
        );
        let value = serde_json::to_value(page.portfolio()).unwrap();
        let names = |section: &str| -> Vec<String> {
            value[section]
                .as_array()
                .unwrap()
                .iter()
                .map(|c| c["name"].as_str().unwrap().to_string())
                .collect()
        };
        assert_eq!(names("featured"), ["a<b", "ha-x"], "not HTML-escaped");
        assert_eq!(names("home_assistant"), ["ha-y"]);
        assert_eq!(names("major"), ["big"]);
        assert_eq!(names("more"), ["small"]);
        assert_eq!(value["featured"][0]["image"]["src"], "img/a<b.png");
        assert_eq!(value["built"], "2026-10-29 00:00");
    }

    #[test]
    fn sections_keep_carousel_repositories_and_slides_link_to_them() {
        let html = page(&page_of(
            vec![card("big"), card("ha-x")],
            vec![card("ha-x")],
            vec![card("big")],
            vec![card("small")],
        ));
        let at = |needle: &str| html.find(needle).unwrap_or_else(|| panic!("{needle}"));
        assert!(at("id=\"featured\"") < at("id=\"integrations\""));
        assert!(at("id=\"integrations\"") < at("id=\"major\""));
        assert!(at("id=\"major\"") < at("id=\"more\""));
        assert!(html.contains("<h2 id=\"major-title\">Major projects</h2>"));
        assert!(html.contains("href=\"#major\">Major projects</a>"));
        assert!(html.contains("<a class=\"slide\" href=\"https://github.com/o/big\">"));
        assert_eq!(html.matches("class=\"slide\"").count(), 2);
        assert_eq!(html.matches("data-dot=\"").count(), 2);
        // The carousel repositories also stay in their sections.
        assert_eq!(html.matches("href=\"https://github.com/o/big\"").count(), 2);
        assert_eq!(
            html.matches("href=\"https://github.com/o/ha-x\"").count(),
            2
        );
        assert!(html.contains(r#"aria-roledescription="carousel""#));
        assert!(html.contains(r#"aria-roledescription="slide" aria-label="1 of 2""#));
        assert!(html.contains(r#"aria-label="Next project""#));
        assert_eq!(
            html.matches(r#"height="450" fetchpriority="high""#).count(),
            1
        );
        assert!(html.contains("prefers-reduced-motion"));
        assert!(at("</footer>") < at("prefers-reduced-motion"));
    }

    #[test]
    fn streamed_page_reserves_the_controls_before_the_directory_arrives() {
        let html = page(&page_of(
            vec![card("a"), card("b")],
            vec![card("c")],
            vec![],
            vec![],
        ));
        let at = |part: &str| html.find(part).unwrap();
        assert!(at(r#"classList.add("js")"#) < at("</head>"));
        assert!(at(r#"class="wrap showcase" data-controls"#) < at(r#"class="track""#));
        assert!(at(r#"classList.add("ready")"#) > at("</footer>"));
        for part in [
            r#"class="menu""#,
            r#"id="theme-toggle""#,
            r#"class="controls""#,
            "<search",
        ] {
            let element = html[at(part)..].split_once('>').unwrap().0;
            assert!(!element.contains("hidden"), "{element}");
        }
    }

    #[test]
    fn one_slide_gets_no_controls() {
        let html = page(&page_of(vec![card("big")], vec![], vec![], vec![]));
        assert_eq!(html.matches("class=\"slide\"").count(), 1);
        assert!(!html.contains("data-dot=\""));
        assert!(!html.contains("class=\"controls\""));
        assert!(!html.contains("data-controls"));
    }

    #[test]
    fn values_from_github_are_escaped_in_the_page() {
        let hostile = Card {
            name: "<script>alert(1)</script>".into(),
            url: "https://github.com/o/r\"onmouseover=\"x".into(),
            desc: "A & B <b>bold</b>".into(),
            tag: Some("C<#>".into()),
            badges: vec!["<i>".into()],
            image: Some(Image {
                thumbnail: None,
                src: "img/a\".png".into(),
                alt: "alt\" onerror=\"x".into(),
            }),
        };
        let more = Card {
            image: None,
            ..hostile.clone()
        };
        let html = page(&page_of(
            vec![hostile.clone(), more.clone()],
            vec![hostile.clone()],
            vec![hostile],
            vec![more],
        ));
        assert!(!html.contains("<script>alert"));
        assert!(!html.contains("<b>bold"));
        assert!(!html.contains("<i>"));
        assert!(!html.contains("\"onmouseover"));
        assert!(!html.contains("\" onerror"));
        assert!(!html.contains("Show <script>"));
        assert!(html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
        assert!(html.contains("A &amp; B &lt;b&gt;bold&lt;/b&gt;"));
    }

    #[test]
    fn display_copy_is_escaped_in_both_locations_and_keeps_the_feed_raw() {
        let item = card("Web-Access");
        let page = page_of(vec![item.clone()], vec![], vec![item], vec![card("new")]);
        let display = DisplayMap::from([(
            "web-access".into(),
            crate::config::Display {
                title: "Web & Desktop".into(),
                summary: "Open a <desktop>.".into(),
            },
        )]);
        let html = super::page(&page, &display);
        assert!(html.contains("<h2>Web &amp; Desktop</h2>"));
        assert!(html.contains("<h3>Web &amp; Desktop</h3>"));
        assert_eq!(html.matches("Open a &lt;desktop&gt;.").count(), 2);
        assert!(html.contains(r#"data-repo="Web-Access""#));
        assert!(html.contains("<h3>new</h3>"));
        let feed = page.portfolio();
        assert_eq!(feed.featured[0].name, "Web-Access");
        assert_eq!(feed.featured[0].desc, "D");
    }

    #[test]
    fn empty_sections_have_no_dead_links_or_controls() {
        let html = page(&page_of(vec![], vec![], vec![], vec![]));
        for id in ["featured", "integrations", "major", "more"] {
            assert!(!html.contains(&format!("href=\"#{id}\"")));
        }
        assert!(!html.contains("<search"));
        assert!(!html.contains("class=\"track\""));
    }

    #[test]
    fn directory_counts_use_actual_badges_and_missing_icons_get_initials() {
        let mut addon = card("ha-sample");
        addon.badges.push("Add-on".into());
        addon.image = None;
        let mut integration = card("ha-demo");
        integration.badges = vec!["Integration".into(), "HACS".into()];
        let html = page(&page_of(vec![], vec![addon, integration], vec![], vec![]));
        assert!(html.contains("1 integration and 1 add-on"));
        assert!(html.contains(r#"class="logo fallback" aria-hidden="true">S</span>"#));
        assert!(html.contains(r##"href="#integrations""##));
        assert!(!html.contains(r##"href="#major""##));
    }

    #[test]
    fn counts_read_as_words() {
        assert_eq!(
            counted(10, "integration", "integrations"),
            "ten integrations"
        );
        assert_eq!(counted(1, "add-on", "add-ons"), "one add-on");
        assert_eq!(counted(42, "x", "xs"), "42 xs");
        assert_eq!(capitalise("ten things"), "Ten things");
    }
}

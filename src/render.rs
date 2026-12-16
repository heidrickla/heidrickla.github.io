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

fn major_card(out: &mut String, card: &Card) {
    let _ = write!(
        out,
        "<a class=\"card feature\" href=\"{}\">",
        esc(&card.url)
    );
    match &card.image {
        Some(image) => {
            let _ = write!(
                out,
                "<span class=\"shot\"><img src=\"{}\" alt=\"{}\" loading=\"lazy\"></span>",
                esc(&image.src),
                esc(&image.alt)
            );
        }
        None => {
            let _ = write!(
                out,
                "<span class=\"shot shot-empty\" aria-hidden=\"true\">{}</span>",
                initial(&card.name)
            );
        }
    }
    let _ = write!(
        out,
        "<span class=\"feature-body\"><span class=\"feature-head\"><span class=\"name\">{}</span>",
        esc(&card.name)
    );
    if let Some(tag) = &card.tag {
        let _ = write!(out, "<span class=\"tag tag-accent\">{}</span>", esc(tag));
    }
    let _ = writeln!(
        out,
        "</span><span class=\"desc\">{}</span></span></a>",
        esc(&card.desc)
    );
}

/// One large slide per card. Without script the track is a swipeable, snapping row; the
/// script adds the buttons, the dots and the timed advance.
fn carousel(out: &mut String, cards: &[Card]) {
    let total = cards.len();
    out.push_str("<div class=\"carousel\" data-carousel aria-roledescription=\"carousel\" aria-label=\"Featured projects\">\n<div class=\"carousel-track\">\n");
    for (i, card) in cards.iter().enumerate() {
        let _ = write!(
            out,
            "<a class=\"slide\" href=\"{}\" aria-roledescription=\"slide\" aria-label=\"{} of {}: {}\">",
            esc(&card.url),
            i + 1,
            total,
            esc(&card.name)
        );
        match &card.image {
            Some(image) => {
                let _ = write!(
                    out,
                    "<span class=\"slide-shot\"><img src=\"{}\" alt=\"{}\"{}></span>",
                    esc(&image.src),
                    esc(&image.alt),
                    if i == 0 { "" } else { " loading=\"lazy\"" }
                );
            }
            None => {
                let _ = write!(
                    out,
                    "<span class=\"slide-shot shot-empty\" aria-hidden=\"true\">{}</span>",
                    initial(&card.name)
                );
            }
        }
        let _ = write!(
            out,
            "<span class=\"slide-body\"><span class=\"feature-head\"><span class=\"name\">{}</span>",
            esc(&card.name)
        );
        if let Some(tag) = &card.tag {
            let _ = write!(out, "<span class=\"tag tag-accent\">{}</span>", esc(tag));
        }
        let _ = writeln!(
            out,
            "</span><span class=\"desc\">{}</span></span></a>",
            esc(&card.desc)
        );
    }
    out.push_str("</div>\n");
    if total > 1 {
        out.push_str("<div class=\"carousel-controls\"><button type=\"button\" class=\"carousel-button\" data-prev aria-label=\"Previous project\">Previous</button><span class=\"carousel-dots\">");
        for (i, card) in cards.iter().enumerate() {
            let _ = write!(
                out,
                "<button type=\"button\" class=\"carousel-dot\" data-dot=\"{i}\" aria-label=\"Show {}\"></button>",
                esc(&card.name)
            );
        }
        out.push_str("</span><span class=\"carousel-actions\"><button type=\"button\" class=\"carousel-button\" data-pause aria-pressed=\"false\">Pause</button><button type=\"button\" class=\"carousel-button\" data-next aria-label=\"Next project\">Next</button></span></div>\n");
    }
    out.push_str("</div>\n");
}

fn home_assistant_card(out: &mut String, card: &Card) {
    let _ = write!(out, "<a class=\"card ha\" href=\"{}\">", esc(&card.url));
    match &card.image {
        Some(icon) => {
            let _ = write!(
                out,
                "<img class=\"icon\" src=\"{}\" alt=\"\" width=\"40\" height=\"40\">",
                esc(&icon.src)
            );
        }
        None => {
            let _ = write!(
                out,
                "<span class=\"icon icon-initial\" aria-hidden=\"true\">{}</span>",
                initial(&card.name)
            );
        }
    }
    let _ = write!(
        out,
        "<span class=\"ha-body\"><span class=\"ha-head\"><span class=\"name\">{}</span>",
        esc(&card.name)
    );
    for badge in &card.badges {
        let _ = write!(out, "<span class=\"badge\">{}</span>", esc(badge));
    }
    let _ = writeln!(
        out,
        "</span><span class=\"desc\">{}</span></span></a>",
        esc(&card.desc)
    );
}

fn more_card(out: &mut String, card: &Card) {
    let _ = write!(
        out,
        "<a class=\"card more\" href=\"{}\"><span class=\"more-head\"><span class=\"name\">{}</span>",
        esc(&card.url),
        esc(&card.name)
    );
    if let Some(tag) = &card.tag {
        let _ = write!(out, "<span class=\"tag\">{}</span>", esc(tag));
    }
    let _ = writeln!(
        out,
        "</span><span class=\"desc\">{}</span></a>",
        esc(&card.desc)
    );
}

const THEME_BOOT: &str = r#"<script>try{var t=localStorage.getItem("theme");if(t==="light"||t==="dark")document.documentElement.setAttribute("data-theme",t)}catch(e){}</script>"#;

const THEME_TOGGLE: &str = r#"<script>
(function(){
  var root=document.documentElement,button=document.getElementById("theme-toggle");
  function show(){var dark=root.getAttribute("data-theme")!=="light";button.textContent=dark?"Light theme":"Dark theme";button.setAttribute("aria-pressed",dark?"false":"true");}
  button.addEventListener("click",function(){
    var next=root.getAttribute("data-theme")==="light"?"dark":"light";
    root.setAttribute("data-theme",next);
    try{localStorage.setItem("theme",next)}catch(e){}
    show();
  });
  show();
})();
</script>"#;

/// Advances the carousel every six seconds; stops while the pointer or focus is on it, while
/// the tab is hidden, after Pause, and from the start when reduced motion is asked for.
const CAROUSEL: &str = r#"<script>
(function(){
  var root=document.querySelector("[data-carousel]");
  if(!root)return;
  var track=root.querySelector(".carousel-track"),slides=track.children,n=slides.length;
  if(n<2)return;
  root.classList.add("carousel-live");
  var dots=root.querySelectorAll("[data-dot]"),pause=root.querySelector("[data-pause]");
  var reduce=window.matchMedia("(prefers-reduced-motion: reduce)");
  var index=0,paused=reduce.matches,held=false,scrolling=null,timer=null;
  function mark(){
    for(var k=0;k<n;k++){
      var on=k===index;
      slides[k].setAttribute("aria-hidden",on?"false":"true");
      slides[k].tabIndex=on?0:-1;
      if(on)dots[k].setAttribute("aria-current","true");else dots[k].removeAttribute("aria-current");
    }
    pause.textContent=paused?"Play":"Pause";
    pause.setAttribute("aria-pressed",paused?"true":"false");
  }
  function show(k,smooth){
    var next=(k+n)%n,near=Math.abs(next-index)===1;
    index=next;
    track.scrollTo({left:slides[index].offsetLeft,behavior:smooth&&near&&!reduce.matches?"smooth":"auto"});
    mark();
  }
  function tick(){if(!paused&&!held&&!document.hidden)show(index+1,true)}
  function restart(){clearInterval(timer);timer=setInterval(tick,6000)}
  function go(k){show(k,true);restart()}
  root.querySelector("[data-prev]").addEventListener("click",function(){go(index-1)});
  root.querySelector("[data-next]").addEventListener("click",function(){go(index+1)});
  for(var d=0;d<n;d++)dots[d].addEventListener("click",(function(k){return function(){go(k)}})(d));
  pause.addEventListener("click",function(){paused=!paused;mark();restart()});
  root.addEventListener("mouseenter",function(){held=true});
  root.addEventListener("mouseleave",function(){held=false});
  root.addEventListener("focusin",function(){held=true});
  root.addEventListener("focusout",function(e){if(!root.contains(e.relatedTarget))held=false});
  root.addEventListener("keydown",function(e){
    if(e.key==="ArrowLeft"){go(index-1);e.preventDefault()}
    else if(e.key==="ArrowRight"){go(index+1);e.preventDefault()}
  });
  track.addEventListener("scroll",function(){
    clearTimeout(scrolling);
    scrolling=setTimeout(function(){
      var k=Math.round(track.scrollLeft/track.clientWidth);
      if(k!==index&&k>=0&&k<n){index=k;mark()}
    },120);
  });
  window.addEventListener("resize",function(){show(index,false)});
  restart();
  mark();
})();
</script>"#;

pub fn page(page: &Page) -> String {
    let profile = format!("https://github.com/{}", page.owner);
    let mut out = String::with_capacity(64 * 1024);
    let _ = writeln!(
        out,
        "<!doctype html>\n<html lang=\"en\" data-theme=\"dark\">\n<head>\n<meta charset=\"utf-8\">\n\
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
<title>{name}, projects</title>\n<meta name=\"description\" content=\"{summary}\">\n\
<meta name=\"color-scheme\" content=\"dark light\">\n{THEME_BOOT}\n\
<link rel=\"icon\" href=\"favicon.svg\" type=\"image/svg+xml\">\n\
<link rel=\"preconnect\" href=\"https://fonts.googleapis.com\">\n\
<link rel=\"preconnect\" href=\"https://fonts.gstatic.com\" crossorigin>\n\
<link rel=\"stylesheet\" href=\"https://fonts.googleapis.com/css2?family=Manrope:wght@400;500;600;700&amp;display=swap\">\n\
<link rel=\"stylesheet\" href=\"style.css\">\n</head>\n<body>\n<div class=\"page\">",
        name = esc(&page.name),
        summary = esc(&page.summary),
    );

    let _ = write!(
        out,
        "<nav class=\"nav\" aria-label=\"Site\"><span class=\"brand\">{}</span><span class=\"nav-links\">",
        esc(&page.name)
    );
    let sections = [
        ("featured", "Featured", !page.featured.is_empty()),
        (
            "integrations",
            "Home Assistant",
            !page.home_assistant.is_empty(),
        ),
        ("major", "Major projects", !page.major.is_empty()),
        ("more", "More", !page.more.is_empty()),
    ];
    for (id, label, shown) in sections {
        if shown {
            let _ = write!(out, "<a class=\"nav-link\" href=\"#{id}\">{label}</a>");
        }
    }
    let _ = writeln!(
        out,
        "<a class=\"nav-link nav-outline\" href=\"{}\">GitHub</a>\
<button type=\"button\" class=\"nav-link nav-outline theme-toggle\" id=\"theme-toggle\" aria-pressed=\"false\">Light theme</button>\
</span></nav>",
        esc(&profile)
    );

    let _ = writeln!(
        out,
        "<header class=\"intro\"><p class=\"eyebrow\">{}</p><h1>{}</h1><p class=\"lead\">{}</p></header>\n<main>",
        esc(&page.eyebrow),
        esc(&page.headline),
        esc(&page.summary)
    );

    if !page.featured.is_empty() {
        out.push_str("<section id=\"featured\" class=\"section\" aria-labelledby=\"featured-title\">\n<h2 id=\"featured-title\" class=\"label\">Featured</h2>\n");
        carousel(&mut out, &page.featured);
        out.push_str("</section>\n");
    }
    if !page.home_assistant.is_empty() {
        out.push_str("<section id=\"integrations\" class=\"section\" aria-labelledby=\"ha-title\">\n<div class=\"section-head\"><h2 id=\"ha-title\">Home Assistant</h2><span class=\"note\">Integrations install through HACS; add-ons through the add-on store</span></div>\n<div class=\"grid\">\n");
        for card in &page.home_assistant {
            home_assistant_card(&mut out, card);
        }
        out.push_str("</div>\n</section>\n");
    }
    if !page.major.is_empty() {
        out.push_str("<section id=\"major\" class=\"section\" aria-labelledby=\"major-title\">\n<h2 id=\"major-title\">Major projects</h2>\n<div class=\"grid grid-major\">\n");
        for card in &page.major {
            major_card(&mut out, card);
        }
        out.push_str("</div>\n</section>\n");
    }
    if !page.more.is_empty() {
        out.push_str("<section id=\"more\" class=\"section\" aria-labelledby=\"more-title\">\n<h2 id=\"more-title\">More projects</h2>\n<div class=\"grid\">\n");
        for card in &page.more {
            more_card(&mut out, card);
        }
        out.push_str("</div>\n</section>\n");
    }

    let _ = writeln!(
        out,
        "</main>\n<footer class=\"footer\"><span>Rebuilt every day from public repositories. Last built {} UTC.</span>\
<a href=\"{}\">github.com/{}</a></footer>\n</div>\n{THEME_TOGGLE}\n{CAROUSEL}\n</body>\n</html>",
        esc(&page.built),
        esc(&profile),
        esc(&page.owner)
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

    fn card(name: &str) -> Card {
        Card {
            name: name.into(),
            url: format!("https://github.com/o/{name}"),
            desc: "D".into(),
            tag: None,
            badges: Vec::new(),
            image: Some(Image {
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
        assert!(html.contains(
            "<a class=\"slide\" href=\"https://github.com/o/big\" aria-roledescription=\"slide\" aria-label=\"1 of 2: big\">"
        ));
        assert_eq!(html.matches("class=\"slide\"").count(), 2);
        assert_eq!(html.matches("data-dot=\"").count(), 2);
        // The carousel repositories also stay in their sections.
        assert_eq!(html.matches("href=\"https://github.com/o/big\"").count(), 2);
        assert_eq!(
            html.matches("href=\"https://github.com/o/ha-x\"").count(),
            2
        );
        assert!(html.contains("data-carousel"));
        assert!(html.contains("prefers-reduced-motion"));
    }

    #[test]
    fn one_slide_gets_no_controls() {
        let html = page(&page_of(vec![card("big")], vec![], vec![], vec![]));
        assert_eq!(html.matches("class=\"slide\"").count(), 1);
        assert!(!html.contains("data-dot=\""));
        assert!(!html.contains("class=\"carousel-controls\""));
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

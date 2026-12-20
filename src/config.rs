use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SiteConfig {
    pub owner: String,
    pub name: String,
    pub eyebrow: String,
    pub headline: String,
    pub summary: String,
    /// Carousel slides first, in this order; major projects with a screenshot follow.
    #[serde(default)]
    pub featured: Vec<Featured>,
    /// Large applications outside Home Assistant, in display order, shown in their own
    /// section and in the carousel.
    #[serde(default)]
    pub major: Vec<Featured>,
    /// Optional portfolio copy, keyed by lowercase repository name.
    #[serde(default)]
    pub display: std::collections::HashMap<String, Display>,
    // preserve_order keeps the table in file order, which is the display order.
    #[serde(default)]
    pub groups: toml::Table,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Display {
    pub title: String,
    pub summary: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Featured {
    pub repo: String,
    pub image: Option<String>,
}

impl SiteConfig {
    pub fn parse(text: &str) -> Result<Self, String> {
        let config: SiteConfig = toml::from_str(text).map_err(|e| e.to_string())?;
        for (title, value) in &config.groups {
            let ok = value
                .as_array()
                .is_some_and(|a| a.iter().all(|v| v.is_str()));
            if !ok {
                return Err(format!(
                    "group {title:?} must be a list of repository names"
                ));
            }
        }
        Ok(config)
    }

    pub fn image_for(&self, name: &str) -> Option<&str> {
        self.featured
            .iter()
            .chain(&self.major)
            .filter(|entry| entry.repo.eq_ignore_ascii_case(name))
            .find_map(|entry| entry.image.as_deref())
    }

    /// Group titles in file order with their repository names.
    pub fn groups(&self) -> Vec<(String, Vec<String>)> {
        self.groups
            .iter()
            .map(|(title, value)| {
                let names = value
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .filter_map(|v| v.as_str().map(String::from))
                            .collect()
                    })
                    .unwrap_or_default();
                (title.clone(), names)
            })
            .collect()
    }

    pub fn group_of(&self, repo: &str) -> Option<(usize, String)> {
        self.groups()
            .into_iter()
            .enumerate()
            .find(|(_, (_, names))| names.iter().any(|n| n.eq_ignore_ascii_case(repo)))
            .map(|(i, (title, _))| (i, title))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipped_site_toml_parses_with_groups_in_file_order() {
        let config = SiteConfig::parse(include_str!("../site.toml")).unwrap();
        assert_eq!(config.featured[0].repo, "airgap-secops");
        assert!(config.major.iter().any(|m| m.repo == "diagnostic-tool"));
        let titles: Vec<String> = config.groups().into_iter().map(|(t, _)| t).collect();
        assert_eq!(titles, ["Firmware", "Reverse engineering", "Research"]);
        assert_eq!(
            config.group_of("glkvm-firmware"),
            Some((0, "Firmware".into()))
        );
        assert_eq!(config.group_of("crossword"), None);
    }

    #[test]
    fn featured_without_an_image_keeps_the_major_project_override() {
        let mut config = SiteConfig::parse(include_str!("../site.toml")).unwrap();
        assert_eq!(
            config.image_for("Web-Access"),
            Some("docs/screenshots/servers.png")
        );
        config
            .featured
            .iter_mut()
            .find(|p| p.repo == "web-access")
            .unwrap()
            .image = Some("alternate.png".into());
        assert_eq!(config.image_for("web-access"), Some("alternate.png"));
        assert_eq!(config.image_for("unknown"), None);
    }

    #[test]
    fn a_group_that_is_not_a_list_of_names_is_refused() {
        let text = "owner='a'\nname='a'\neyebrow='a'\nheadline='a'\nsummary='a'\n[groups]\nX = 3\n";
        assert!(SiteConfig::parse(text).is_err());
    }
}

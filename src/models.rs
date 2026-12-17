use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RepoMeta {
    pub full_name: String,
    pub html_url: String,
    pub description: Option<String>,
    pub homepage: Option<String>,
    pub language: Option<String>,
    pub stargazers_count: u64,
    pub forks_count: u64,
    pub subscribers_count: u64,
    pub open_issues_count: u64,
    pub pushed_at: Option<String>,
    pub updated_at: Option<String>,
    pub created_at: Option<String>,
    pub archived: bool,
    pub fork: bool,
    pub license: Option<License>,
    #[serde(default)]
    pub topics: Vec<String>,
    pub owner: Owner,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Owner {
    pub login: String,
    pub avatar_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct License {
    pub name: Option<String>,
    pub spdx_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Contributor {
    pub login: Option<String>,
    pub contributions: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Release {
    pub tag_name: Option<String>,
    pub name: Option<String>,
    pub published_at: Option<String>,
    pub draft: bool,
    pub prerelease: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubScore {
    pub key: String,
    pub title: String,
    pub score: u8,
    pub weight: u8,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Analysis {
    pub repo: RepoMeta,
    pub score: u8,
    pub verdict: String,
    pub verdict_detail: String,
    pub subscores: Vec<SubScore>,
    pub strengths: Vec<String>,
    pub risks: Vec<String>,
    pub top_contributor: Option<String>,
    pub top_contributor_share: Option<f64>,
    pub contributors_sampled: usize,
    pub releases_count: usize,
    pub latest_release: Option<String>,
    pub share_text: String,
    pub analyzed_at: i64,
    pub cached: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecentItem {
    pub repo: String,
    pub score: u8,
    pub verdict: String,
    pub analyzed_at: i64,
}

/// هوية النسخة القابلة للتخصيص من صفحة الإعدادات (محلية لهذه النسخة).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub app_name: String,
    pub tagline: String,
    pub accent1: String,
    pub accent2: String,
    pub has_custom_logo: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            app_name: "RepoPulse".to_string(),
            tagline: "Open Source · Project Pulse".to_string(),
            accent1: "#6C4CF1".to_string(),
            accent2: "#14C8C0".to_string(),
            has_custom_logo: false,
        }
    }
}

/// لون hex صالح بصيغة #RRGGBB.
pub fn valid_hex_color(s: &str) -> bool {
    let s = s.trim();
    s.len() == 7
        && s.starts_with('#')
        && s[1..].chars().all(|c| c.is_ascii_hexdigit())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WatchItem {
    pub repo: String,
    pub added_at: i64,
    pub last_score: Option<u8>,
    pub last_analyzed_at: Option<i64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Stats {
    pub analyses_count: usize,
    pub avg_score: Option<f64>,
    pub top_repo: Option<String>,
    pub top_score: Option<u8>,
    pub last_activity: Option<i64>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_color_validation() {
        assert!(valid_hex_color("#6C4CF1"));
        assert!(valid_hex_color("#14c8c0"));
        assert!(!valid_hex_color("6C4CF1"));
        assert!(!valid_hex_color("#12345"));
        assert!(!valid_hex_color("#GGGGGG"));
        assert!(!valid_hex_color("red;}</style><script>"));
    }
}

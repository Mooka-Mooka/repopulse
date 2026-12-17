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

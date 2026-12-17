use crate::i18n::{fill, Lang};
use crate::models::{Contributor, Release, RepoMeta};
use serde::de::DeserializeOwned;

#[derive(Clone)]
pub struct GithubClient {
    http: reqwest::Client,
    token: Option<String>,
    base: String,
}

#[derive(Debug)]
pub enum GithubError {
    NotFound(String),
    RateLimited,
    Invalid(String),
    /// تفصيل تقني محايد اللغة (رسالة شبكة مثلًا) يُلفّ بقالب مترجم عند العرض.
    Upstream(String),
    Forbidden,
    Status(u16),
    BadResponse(String),
}

impl GithubError {
    pub fn message(&self, lang: Lang) -> String {
        let t = lang.texts();
        match self {
            GithubError::NotFound(repo) => fill(t.err_not_found_tpl, &[("repo", repo)]),
            GithubError::RateLimited => t.err_rate_limited.to_string(),
            GithubError::Invalid(m) => m.clone(),
            GithubError::Upstream(m) => fill(t.err_upstream_tpl, &[("detail", m)]),
            GithubError::Forbidden => t.err_forbidden.to_string(),
            GithubError::Status(code) => {
                fill(t.err_status_tpl, &[("status", &code.to_string())])
            }
            GithubError::BadResponse(m) => fill(t.err_bad_response_tpl, &[("detail", m)]),
        }
    }
    pub fn status(&self) -> u16 {
        match self {
            GithubError::NotFound(_) => 404,
            GithubError::RateLimited => 429,
            GithubError::Invalid(_) => 400,
            _ => 502,
        }
    }
}

impl GithubClient {
    pub fn new() -> Self {
        let token = std::env::var("GITHUB_TOKEN")
            .ok()
            .filter(|t| !t.trim().is_empty());
        Self {
            http: reqwest::Client::builder()
                .user_agent("RepoPulse-MOOKA/0.1")
                .timeout(std::time::Duration::from_secs(20))
                .build()
                .expect("reqwest client"),
            token,
            base: std::env::var("GITHUB_API_BASE")
                .unwrap_or_else(|_| "https://api.github.com".to_string()),
        }
    }

    async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T, GithubError> {
        let mut req = self
            .http
            .get(format!("{}{}", self.base, path))
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28");
        if let Some(token) = &self.token {
            req = req.bearer_auth(token);
        }
        let resp = req
            .send()
            .await
            .map_err(|e| GithubError::Upstream(e.to_string()))?;
        let status = resp.status();
        if status.as_u16() == 404 {
            return Err(GithubError::NotFound(path.to_string()));
        }
        if status.as_u16() == 403 || status.as_u16() == 429 {
            let remaining = resp
                .headers()
                .get("x-ratelimit-remaining")
                .and_then(|v| v.to_str().ok())
                .unwrap_or("");
            if remaining == "0" || status.as_u16() == 429 {
                return Err(GithubError::RateLimited);
            }
return Err(GithubError::Forbidden);
        }
        if !status.is_success() {
return Err(GithubError::Status(status.as_u16()));
        }
        resp.json::<T>()
            .await
            .map_err(|e| GithubError::BadResponse(e.to_string()))
    }

    pub async fn fetch_all(
        &self,
        owner: &str,
        repo: &str,
    ) -> Result<(RepoMeta, Vec<Contributor>, Vec<Release>), GithubError> {
        let slug = format!("{owner}/{repo}");
        let meta: RepoMeta = self
            .get(&format!("/repos/{owner}/{repo}"))
            .await
            .map_err(|e| match e {
                GithubError::NotFound(_) => GithubError::NotFound(slug.clone()),
                other => other,
            })?;
        // المساهمون والإصدارات: فشلهما لا يُسقط التحليل كله
        let contributors: Vec<Contributor> = self
            .get(&format!("/repos/{owner}/{repo}/contributors?per_page=100"))
            .await
            .unwrap_or_default();
        let releases: Vec<Release> = self
            .get(&format!("/repos/{owner}/{repo}/releases?per_page=30"))
            .await
            .unwrap_or_default();
        Ok((meta, contributors, releases))
    }
}

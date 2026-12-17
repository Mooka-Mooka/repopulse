mod db;
mod github;
mod i18n;
mod logo;
mod models;
mod scoring;
mod views;

use axum::{
    extract::{Query, State},
    http::{header, HeaderMap, StatusCode},
    response::{Html, IntoResponse, Json, Response},
    routing::get,
    Form, Router,
};
use serde::Deserialize;
use std::sync::Arc;

use db::Db;
use github::{GithubClient, GithubError};
use i18n::Lang;
use models::Analysis;

const CACHE_TTL_SECS: i64 = 3600;
const LOGO_PNG: &[u8] = logo::LOGO_PNG;
const LANG_COOKIE: &str = "repopulse_lang";

#[derive(Clone)]
struct AppState {
    github: GithubClient,
    db: Arc<Db>,
}

#[derive(Deserialize)]
struct AnalyzeQuery {
    repo: Option<String>,
    lang: Option<String>,
}

#[derive(Deserialize)]
struct AnalyzeForm {
    repo: String,
    lang: Option<String>,
}

#[derive(Deserialize)]
struct LangQuery {
    lang: Option<String>,
}

fn now_epoch() -> i64 {
    chrono::Utc::now().timestamp()
}

/// ترتيب اختيار اللغة: معامل `lang` في الرابط/النموذج، ثم كوكي الاختيار
/// المحفوظ، ثم ترويسة Accept-Language، ثم العربية افتراضيًا.
fn resolve_lang(param: Option<&str>, headers: &HeaderMap) -> (Lang, bool) {
    if let Some(lang) = param.and_then(Lang::parse) {
        return (lang, true);
    }
    if let Some(cookie) = headers
        .get(header::COOKIE)
        .and_then(|v| v.to_str().ok())
    {
        for part in cookie.split(';') {
            if let Some(value) = part.trim().strip_prefix(&format!("{LANG_COOKIE}=")) {
                if let Some(lang) = Lang::parse(value) {
                    return (lang, false);
                }
            }
        }
    }
    if let Some(accept) = headers
        .get(header::ACCEPT_LANGUAGE)
        .and_then(|v| v.to_str().ok())
    {
        if let Some(lang) = Lang::from_accept_language(accept) {
            return (lang, false);
        }
    }
    (Lang::Ar, false)
}

/// عند اختيار لغة صراحة عبر الرابط نحفظها في كوكي لسنة.
fn with_lang_cookie(mut resp: Response, lang: Lang, explicit: bool) -> Response {
    if explicit {
        if let Ok(value) = format!(
            "{LANG_COOKIE}={}; Path=/; Max-Age=31536000; SameSite=Lax",
            lang.code()
        )
        .parse()
        {
            resp.headers_mut().insert(header::SET_COOKIE, value);
        }
    }
    resp
}

async fn analyze_repo(
    state: &AppState,
    input: &str,
    lang: Lang,
) -> Result<Analysis, GithubError> {
    let (owner, repo) =
        scoring::parse_repo_input(input, lang).map_err(GithubError::Invalid)?;
    // مفتاح التخزين المؤقت يشمل اللغة لأن النصوص المترجمة داخل الحمولة
    let key = format!("{owner}/{repo}|{}", lang.code()).to_lowercase();
    if let Some(cached) = state.db.get_fresh(&key, CACHE_TTL_SECS, now_epoch()) {
        return Ok(cached);
    }
    let (meta, contributors, releases) = state.github.fetch_all(&owner, &repo).await?;
    let analysis = scoring::analyze(meta, &contributors, &releases, now_epoch(), lang);
    state.db.save(&key, &analysis);
    Ok(analysis)
}

async fn home(
    State(state): State<AppState>,
    Query(q): Query<LangQuery>,
    headers: HeaderMap,
) -> Response {
    let (lang, explicit) = resolve_lang(q.lang.as_deref(), &headers);
    let resp = Html(views::home(lang, &state.db.recent(8), None)).into_response();
    with_lang_cookie(resp, lang, explicit)
}

async fn analyze_get(
    State(state): State<AppState>,
    Query(q): Query<AnalyzeQuery>,
    headers: HeaderMap,
) -> Response {
    let (lang, explicit) = resolve_lang(q.lang.as_deref(), &headers);
    let resp = match q.repo.filter(|r| !r.trim().is_empty()) {
        None => Html(views::home(
            lang,
            &state.db.recent(8),
            Some(lang.texts().enter_repo_error),
        ))
        .into_response(),
        Some(repo) => match analyze_repo(&state, &repo, lang).await {
            Ok(analysis) => Html(views::result(lang, &analysis)).into_response(),
            Err(e) => (
                StatusCode::from_u16(e.status()).unwrap_or(StatusCode::BAD_GATEWAY),
                Html(views::error_page(lang, &e.message(lang))),
            )
                .into_response(),
        },
    };
    with_lang_cookie(resp, lang, explicit)
}

async fn analyze_post(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<AnalyzeForm>,
) -> Response {
    let (lang, explicit) = resolve_lang(form.lang.as_deref(), &headers);
    let resp = match analyze_repo(&state, &form.repo, lang).await {
        Ok(analysis) => Html(views::result(lang, &analysis)).into_response(),
        Err(e) => (
            StatusCode::from_u16(e.status()).unwrap_or(StatusCode::BAD_GATEWAY),
            Html(views::error_page(lang, &e.message(lang))),
        )
            .into_response(),
    };
    with_lang_cookie(resp, lang, explicit)
}

async fn api_analyze(
    State(state): State<AppState>,
    Query(q): Query<AnalyzeQuery>,
    headers: HeaderMap,
) -> Response {
    let (lang, explicit) = resolve_lang(q.lang.as_deref(), &headers);
    let resp = match q.repo.filter(|r| !r.trim().is_empty()) {
        None => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": lang.texts().err_api_repo_required})),
        )
            .into_response(),
        Some(repo) => match analyze_repo(&state, &repo, lang).await {
            Ok(analysis) => {
                Json(serde_json::to_value(&analysis).unwrap_or_default()).into_response()
            }
            Err(e) => (
                StatusCode::from_u16(e.status()).unwrap_or(StatusCode::BAD_GATEWAY),
                Json(serde_json::json!({"error": e.message(lang)})),
            )
                .into_response(),
        },
    };
    with_lang_cookie(resp, lang, explicit)
}

async fn healthz() -> Json<serde_json::Value> {
    Json(serde_json::json!({"status": "ok", "service": "repopulse"}))
}

async fn logo() -> Response {
    (
        [
            (header::CONTENT_TYPE, "image/png"),
            (header::CACHE_CONTROL, "public, max-age=86400"),
        ],
        LOGO_PNG,
    )
        .into_response()
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);
    let db_path = std::env::var("DATABASE_PATH").unwrap_or_else(|_| "repopulse.db".to_string());
    let state = AppState {
        github: GithubClient::new(),
        db: Arc::new(Db::open(&db_path)?),
    };
    let app = Router::new()
        .route("/", get(home))
        .route("/analyze", get(analyze_get).post(analyze_post))
        .route("/api/analyze", get(api_analyze))
        .route("/healthz", get(healthz))
        .route("/assets/logo.png", get(logo))
        .with_state(state);
    let addr = format!("0.0.0.0:{port}");
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    println!("RepoPulse يعمل على http://{addr}  (قاعدة البيانات: {db_path})");
    axum::serve(listener, app).await?;
    Ok(())
}

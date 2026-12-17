mod db;
mod github;
mod i18n;
mod logo;
mod models;
mod scoring;
mod views;

use axum::{
    extract::{DefaultBodyLimit, Multipart, Query, State},
    http::{header, HeaderMap, StatusCode},
    response::{Html, IntoResponse, Json, Redirect, Response},
    routing::{get, post},
    Form, Router,
};
use serde::Deserialize;
use std::sync::Arc;

use db::Db;
use github::{GithubClient, GithubError};
use i18n::Lang;
use models::{valid_hex_color, Analysis, Settings};

const CACHE_TTL_SECS: i64 = 3600;
const LOGO_PNG: &[u8] = logo::LOGO_PNG;
const LANG_COOKIE: &str = "repopulse_lang";
const MAX_LOGO_BYTES: usize = 1024 * 1024;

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

#[derive(Deserialize)]
struct CompareQuery {
    a: Option<String>,
    b: Option<String>,
    lang: Option<String>,
}

#[derive(Deserialize)]
struct HistoryQuery {
    q: Option<String>,
    sort: Option<String>,
    lang: Option<String>,
}

#[derive(Deserialize)]
struct SettingsQuery {
    lang: Option<String>,
    saved: Option<String>,
}

#[derive(Deserialize)]
struct ExportQuery {
    repo: Option<String>,
    format: Option<String>,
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
    if let Some(cookie) = headers.get(header::COOKIE).and_then(|v| v.to_str().ok()) {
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
        state
            .db
            .watch_update_score(&cached.repo.full_name, cached.score, cached.analyzed_at);
        return Ok(cached);
    }
    let (meta, contributors, releases) = state.github.fetch_all(&owner, &repo).await?;
    let analysis = scoring::analyze(meta, &contributors, &releases, now_epoch(), lang);
    state.db.save(&key, &analysis);
    state
        .db
        .watch_update_score(&analysis.repo.full_name, analysis.score, analysis.analyzed_at);
    Ok(analysis)
}

fn error_response(
    state: &AppState,
    lang: Lang,
    explicit: bool,
    e: &GithubError,
) -> Response {
    let settings = state.db.settings();
    let resp = (
        StatusCode::from_u16(e.status()).unwrap_or(StatusCode::BAD_GATEWAY),
        Html(views::error_page(lang, &settings, &e.message(lang))),
    )
        .into_response();
    with_lang_cookie(resp, lang, explicit)
}

async fn home(
    State(state): State<AppState>,
    Query(q): Query<LangQuery>,
    headers: HeaderMap,
) -> Response {
    let (lang, explicit) = resolve_lang(q.lang.as_deref(), &headers);
    let settings = state.db.settings();
    let resp = Html(views::home(
        lang,
        &settings,
        &state.db.recent(8),
        &state.db.stats(),
        None,
    ))
    .into_response();
    with_lang_cookie(resp, lang, explicit)
}

async fn analyze_get(
    State(state): State<AppState>,
    Query(q): Query<AnalyzeQuery>,
    headers: HeaderMap,
) -> Response {
    let (lang, explicit) = resolve_lang(q.lang.as_deref(), &headers);
    let settings = state.db.settings();
    let resp = match q.repo.filter(|r| !r.trim().is_empty()) {
        None => Html(views::home(
            lang,
            &settings,
            &state.db.recent(8),
            &state.db.stats(),
            Some(lang.texts().enter_repo_error),
        ))
        .into_response(),
        Some(repo) => match analyze_repo(&state, &repo, lang).await {
            Ok(analysis) => Html(views::result(lang, &settings, &analysis)).into_response(),
            Err(e) => return error_response(&state, lang, explicit, &e),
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
    let settings = state.db.settings();
    let resp = match analyze_repo(&state, &form.repo, lang).await {
        Ok(analysis) => Html(views::result(lang, &settings, &analysis)).into_response(),
        Err(e) => return error_response(&state, lang, explicit, &e),
    };
    with_lang_cookie(resp, lang, explicit)
}

async fn compare(
    State(state): State<AppState>,
    Query(q): Query<CompareQuery>,
    headers: HeaderMap,
) -> Response {
    let (lang, explicit) = resolve_lang(q.lang.as_deref(), &headers);
    let settings = state.db.settings();
    let a_input = q.a.clone().unwrap_or_default();
    let b_input = q.b.clone().unwrap_or_default();
    let resp = if a_input.trim().is_empty() || b_input.trim().is_empty() {
        Html(views::compare(lang, &settings, &a_input, &b_input, None, None)).into_response()
    } else {
        match (
            analyze_repo(&state, &a_input, lang).await,
            analyze_repo(&state, &b_input, lang).await,
        ) {
            (Ok(a), Ok(b)) => Html(views::compare(
                lang,
                &settings,
                &a_input,
                &b_input,
                Some((&a, &b)),
                None,
            ))
            .into_response(),
            (Err(e), _) | (_, Err(e)) => {
                let status =
                    StatusCode::from_u16(e.status()).unwrap_or(StatusCode::BAD_GATEWAY);
                (
                    status,
                    Html(views::compare(
                        lang,
                        &settings,
                        &a_input,
                        &b_input,
                        None,
                        Some(&e.message(lang)),
                    )),
                )
                    .into_response()
            }
        }
    };
    with_lang_cookie(resp, lang, explicit)
}

async fn watchlist(
    State(state): State<AppState>,
    Query(q): Query<LangQuery>,
    headers: HeaderMap,
) -> Response {
    let (lang, explicit) = resolve_lang(q.lang.as_deref(), &headers);
    let settings = state.db.settings();
    let resp = Html(views::watchlist(
        lang,
        &settings,
        &state.db.watch_list(),
        None,
    ))
    .into_response();
    with_lang_cookie(resp, lang, explicit)
}

async fn watch_add(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<AnalyzeForm>,
) -> Response {
    let (lang, explicit) = resolve_lang(form.lang.as_deref(), &headers);
    let settings = state.db.settings();
    let resp = match scoring::parse_repo_input(&form.repo, lang) {
        Ok((owner, repo)) => {
            state
                .db
                .watch_add(&format!("{owner}/{repo}"), now_epoch());
            Redirect::to(&format!("/watchlist?lang={}", lang.code())).into_response()
        }
        Err(msg) => (
            StatusCode::BAD_REQUEST,
            Html(views::watchlist(
                lang,
                &settings,
                &state.db.watch_list(),
                Some(&msg),
            )),
        )
            .into_response(),
    };
    with_lang_cookie(resp, lang, explicit)
}

async fn watch_remove(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<AnalyzeForm>,
) -> Response {
    let (lang, explicit) = resolve_lang(form.lang.as_deref(), &headers);
    state.db.watch_remove(form.repo.trim());
    let resp = Redirect::to(&format!("/watchlist?lang={}", lang.code())).into_response();
    with_lang_cookie(resp, lang, explicit)
}

async fn history(
    State(state): State<AppState>,
    Query(q): Query<HistoryQuery>,
    headers: HeaderMap,
) -> Response {
    let (lang, explicit) = resolve_lang(q.lang.as_deref(), &headers);
    let settings = state.db.settings();
    let query = q.q.clone().unwrap_or_default();
    let sort = q.sort.clone().unwrap_or_else(|| "recent".to_string());
    let items = state.db.history(&query, &sort);
    let resp = Html(views::history(lang, &settings, &items, &query, &sort)).into_response();
    with_lang_cookie(resp, lang, explicit)
}

async fn history_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<AnalyzeForm>,
) -> Response {
    let (lang, explicit) = resolve_lang(form.lang.as_deref(), &headers);
    state.db.history_delete(form.repo.trim());
    let resp = Redirect::to(&format!("/history?lang={}", lang.code())).into_response();
    with_lang_cookie(resp, lang, explicit)
}

#[derive(Deserialize)]
struct LangForm {
    lang: Option<String>,
}

async fn history_clear(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<LangForm>,
) -> Response {
    let (lang, explicit) = resolve_lang(form.lang.as_deref(), &headers);
    state.db.history_clear();
    let resp = Redirect::to(&format!("/history?lang={}", lang.code())).into_response();
    with_lang_cookie(resp, lang, explicit)
}

async fn settings_get(
    State(state): State<AppState>,
    Query(q): Query<SettingsQuery>,
    headers: HeaderMap,
) -> Response {
    let (lang, explicit) = resolve_lang(q.lang.as_deref(), &headers);
    let settings = state.db.settings();
    let saved = q.saved.as_deref() == Some("1");
    let resp = Html(views::settings_page(lang, &settings, saved, None)).into_response();
    with_lang_cookie(resp, lang, explicit)
}

/// كشف نوع الشعار من بصمة الملف لا من ادعاء المتصفح.
fn sniff_logo(data: &[u8]) -> Option<&'static str> {
    if data.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        Some("image/png")
    } else if data.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("image/jpeg")
    } else if data.len() >= 12 && &data[0..4] == b"RIFF" && &data[8..12] == b"WEBP" {
        Some("image/webp")
    } else {
        let text = String::from_utf8_lossy(&data[..data.len().min(4096)]);
        let head = text.trim_start_matches('\u{feff}').trim_start();
        if (head.starts_with("<svg") || head.starts_with("<?xml"))
            && text.to_lowercase().contains("<svg")
        {
            Some("image/svg+xml")
        } else {
            None
        }
    }
}

async fn settings_post(
    State(state): State<AppState>,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> Response {
    let mut lang_param: Option<String> = None;
    let mut app_name = String::new();
    let mut tagline = String::new();
    let mut accent1 = String::new();
    let mut accent2 = String::new();
    let mut logo_data: Vec<u8> = Vec::new();
    while let Ok(Some(field)) = multipart.next_field().await {
        let name = field.name().unwrap_or("").to_string();
        match name.as_str() {
            "logo" => {
                if let Ok(bytes) = field.bytes().await {
                    logo_data = bytes.to_vec();
                }
            }
            _ => {
                let value = field.text().await.unwrap_or_default();
                match name.as_str() {
                    "lang" => lang_param = Some(value),
                    "app_name" => app_name = value,
                    "tagline" => tagline = value,
                    "accent1" => accent1 = value,
                    "accent2" => accent2 = value,
                    _ => {}
                }
            }
        }
    }
    let (lang, explicit) = resolve_lang(lang_param.as_deref(), &headers);
    let v = lang.v2();
    let current = state.db.settings();
    let fail = |msg: &str| -> Response {
        let resp = (
            StatusCode::BAD_REQUEST,
            Html(views::settings_page(lang, &current, false, Some(msg))),
        )
            .into_response();
        with_lang_cookie(resp, lang, explicit)
    };
    let app_name = app_name.trim().to_string();
    let tagline = tagline.trim().to_string();
    if app_name.is_empty()
        || app_name.chars().count() > 60
        || tagline.chars().count() > 120
    {
        return fail(v.settings_err_name);
    }
    let accent1 = accent1.trim().to_uppercase();
    let accent2 = accent2.trim().to_uppercase();
    if !valid_hex_color(&accent1) || !valid_hex_color(&accent2) {
        return fail(v.settings_err_color);
    }
    if !logo_data.is_empty() {
        if logo_data.len() > MAX_LOGO_BYTES {
            return fail(v.settings_err_logo_size);
        }
        match sniff_logo(&logo_data) {
            Some(mime) => state.db.save_logo(mime, &logo_data, now_epoch()),
            None => return fail(v.settings_err_logo_type),
        }
    }
    let settings = Settings {
        app_name,
        tagline,
        accent1,
        accent2,
        has_custom_logo: current.has_custom_logo || !logo_data.is_empty(),
    };
    state.db.save_settings(&settings);
    let resp =
        Redirect::to(&format!("/settings?lang={}&saved=1", lang.code())).into_response();
    with_lang_cookie(resp, lang, explicit)
}

async fn settings_reset(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<LangForm>,
) -> Response {
    let (lang, explicit) = resolve_lang(form.lang.as_deref(), &headers);
    state.db.reset_settings();
    let resp =
        Redirect::to(&format!("/settings?lang={}&saved=1", lang.code())).into_response();
    with_lang_cookie(resp, lang, explicit)
}

async fn settings_logo_reset(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<LangForm>,
) -> Response {
    let (lang, explicit) = resolve_lang(form.lang.as_deref(), &headers);
    state.db.delete_logo();
    let resp =
        Redirect::to(&format!("/settings?lang={}&saved=1", lang.code())).into_response();
    with_lang_cookie(resp, lang, explicit)
}

async fn methodology(
    State(state): State<AppState>,
    Query(q): Query<LangQuery>,
    headers: HeaderMap,
) -> Response {
    let (lang, explicit) = resolve_lang(q.lang.as_deref(), &headers);
    let settings = state.db.settings();
    let resp = Html(views::methodology(lang, &settings)).into_response();
    with_lang_cookie(resp, lang, explicit)
}

async fn api_docs(
    State(state): State<AppState>,
    Query(q): Query<LangQuery>,
    headers: HeaderMap,
) -> Response {
    let (lang, explicit) = resolve_lang(q.lang.as_deref(), &headers);
    let settings = state.db.settings();
    let resp = Html(views::api_docs(lang, &settings)).into_response();
    with_lang_cookie(resp, lang, explicit)
}

fn csv_escape(s: &str) -> String {
    if s.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn analysis_csv(a: &Analysis) -> String {
    let license = a
        .repo
        .license
        .as_ref()
        .and_then(|l| l.spdx_id.clone().or_else(|| l.name.clone()))
        .unwrap_or_default();
    let mut out = String::from(
        "repo,score,verdict,stars,forks,language,license,top_contributor,top_contributor_share_pct,latest_release,analyzed_at\n",
    );
    let row = [
        a.repo.full_name.clone(),
        a.score.to_string(),
        a.verdict.clone(),
        a.repo.stargazers_count.to_string(),
        a.repo.forks_count.to_string(),
        a.repo.language.clone().unwrap_or_default(),
        license,
        a.top_contributor.clone().unwrap_or_default(),
        a.top_contributor_share
            .map(|s| format!("{:.1}", s * 100.0))
            .unwrap_or_default(),
        a.latest_release.clone().unwrap_or_default(),
        a.analyzed_at.to_string(),
    ];
    out.push_str(
        &row.iter()
            .map(|c| csv_escape(c))
            .collect::<Vec<_>>()
            .join(","),
    );
    out.push_str("\n\nsubscore,score,weight,detail\n");
    for s in &a.subscores {
        out.push_str(&format!(
            "{},{},{},{}\n",
            csv_escape(&s.key),
            s.score,
            s.weight,
            csv_escape(&s.detail)
        ));
    }
    out
}

async fn export(
    State(state): State<AppState>,
    Query(q): Query<ExportQuery>,
    headers: HeaderMap,
) -> Response {
    let (lang, explicit) = resolve_lang(q.lang.as_deref(), &headers);
    let format = q.format.clone().unwrap_or_else(|| "json".to_string());
    if !format.eq_ignore_ascii_case("json") && !format.eq_ignore_ascii_case("csv") {
        let resp = (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": lang.texts().err_export_format})),
        )
            .into_response();
        return with_lang_cookie(resp, lang, explicit);
    }
    let resp = match q.repo.filter(|r| !r.trim().is_empty()) {
        None => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": lang.texts().err_api_repo_required})),
        )
            .into_response(),
        Some(repo) => match analyze_repo(&state, &repo, lang).await {
            Ok(analysis) => {
                let slug = analysis.repo.full_name.replace('/', "-");
                if format.eq_ignore_ascii_case("csv") {
                    (
                        [
                            (header::CONTENT_TYPE, "text/csv; charset=utf-8".to_string()),
                            (
                                header::CONTENT_DISPOSITION,
                                format!("attachment; filename=\"repopulse-{slug}.csv\""),
                            ),
                        ],
                        analysis_csv(&analysis),
                    )
                        .into_response()
                } else {
                    let body =
                        serde_json::to_string_pretty(&analysis).unwrap_or_default();
                    (
                        [
                            (
                                header::CONTENT_TYPE,
                                "application/json; charset=utf-8".to_string(),
                            ),
                            (
                                header::CONTENT_DISPOSITION,
                                format!("attachment; filename=\"repopulse-{slug}.json\""),
                            ),
                        ],
                        body,
                    )
                        .into_response()
                }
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
    Json(serde_json::json!({"status": "ok", "service": "repopulse", "version": env!("CARGO_PKG_VERSION")}))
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

async fn custom_logo(State(state): State<AppState>) -> Response {
    match state.db.custom_logo() {
        Some((mime, data)) => (
            [
                (header::CONTENT_TYPE, mime),
                (
                    header::CACHE_CONTROL,
                    "no-cache".to_string(),
                ),
                (
                    header::CONTENT_SECURITY_POLICY,
                    "sandbox".to_string(),
                ),
                (
                    header::X_CONTENT_TYPE_OPTIONS,
                    "nosniff".to_string(),
                ),
            ],
            data,
        )
            .into_response(),
        None => logo().await,
    }
}

async fn not_found(
    State(state): State<AppState>,
    Query(q): Query<LangQuery>,
    headers: HeaderMap,
) -> Response {
    let (lang, explicit) = resolve_lang(q.lang.as_deref(), &headers);
    let settings = state.db.settings();
    let resp = (
        StatusCode::NOT_FOUND,
        Html(views::error_page(lang, &settings, lang.texts().err_page_not_found)),
    )
        .into_response();
    with_lang_cookie(resp, lang, explicit)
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
        .route("/compare", get(compare))
        .route("/watchlist", get(watchlist))
        .route("/watchlist/add", post(watch_add))
        .route("/watchlist/remove", post(watch_remove))
        .route("/history", get(history))
        .route("/history/delete", post(history_delete))
        .route("/history/clear", post(history_clear))
        .route(
            "/settings",
            get(settings_get)
                .post(settings_post)
                .layer(DefaultBodyLimit::max(MAX_LOGO_BYTES + 256 * 1024)),
        )
        .route("/settings/reset", post(settings_reset))
        .route("/settings/logo/reset", post(settings_logo_reset))
        .route("/methodology", get(methodology))
        .route("/api-docs", get(api_docs))
        .route("/export", get(export))
        .route("/api/analyze", get(api_analyze))
        .route("/healthz", get(healthz))
        .route("/assets/logo.png", get(logo))
        .route("/assets/custom-logo", get(custom_logo))
        .route("/favicon.ico", get(logo))
        .fallback(not_found)
        .with_state(state);
    let addr = format!("0.0.0.0:{port}");
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    println!("RepoPulse يعمل على http://{addr}  (قاعدة البيانات: {db_path})");
    axum::serve(listener, app).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sniff_logo_by_magic_bytes() {
        assert_eq!(
            sniff_logo(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0]),
            Some("image/png")
        );
        assert_eq!(sniff_logo(&[0xFF, 0xD8, 0xFF, 0xE0]), Some("image/jpeg"));
        let mut webp = b"RIFF\0\0\0\0WEBP".to_vec();
        webp.extend_from_slice(&[1, 2]);
        assert_eq!(sniff_logo(&webp), Some("image/webp"));
        assert_eq!(
            sniff_logo(b"<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>"),
            Some("image/svg+xml")
        );
        assert_eq!(sniff_logo(b"not an image at all"), None);
        assert_eq!(sniff_logo(b"<html><script>alert(1)</script>"), None);
    }

    #[test]
    fn csv_escaping() {
        assert_eq!(csv_escape("plain"), "plain");
        assert_eq!(csv_escape("a,b"), "\"a,b\"");
        assert_eq!(csv_escape("say \"hi\""), "\"say \"\"hi\"\"\"");
    }
}

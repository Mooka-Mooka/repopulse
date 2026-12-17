use crate::i18n::{fill, verdict_for, Lang};
use crate::models::{Analysis, RecentItem, Settings, Stats, WatchItem};
use crate::scoring::fmt_num;

pub fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

pub fn url_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

pub fn fmt_date(epoch: i64) -> String {
    chrono::DateTime::from_timestamp(epoch, 0)
        .map(|d| d.format("%Y-%m-%d %H:%M").to_string())
        .unwrap_or_else(|| "—".to_string())
}

/// أيقونات خطية SVG مرسومة بالكود، سماكة موحدة، داخل بلاطات داكنة.
fn icon(name: &str) -> &'static str {
    match name {
        "pulse" => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M3 12h4l2.5-6 4 12L16 12h5"/></svg>"#,
        "activity" => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 3"/></svg>"#,
        "users" => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="9" cy="8" r="3.5"/><path d="M3 20c0-3.3 2.7-5.5 6-5.5s6 2.2 6 5.5"/><path d="M16 5.2a3.5 3.5 0 0 1 0 6.1M18.5 14.9c1.6.8 2.5 2.4 2.5 5.1"/></svg>"#,
        "wrench" => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M14.7 6.3a4.5 4.5 0 0 0-6 6L3 18l3 3 5.7-5.7a4.5 4.5 0 0 0 6-6L14 13l-3-3 3.7-3.7z"/></svg>"#,
        "shield" => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3l7 3v5c0 4.6-3 8.4-7 10-4-1.6-7-5.4-7-10V6l7-3z"/><path d="M9 12l2 2 4-4"/></svg>"#,
        "tag" => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M3 12V4a1 1 0 0 1 1-1h8l9 9-9 9-9-9z"/><circle cx="8" cy="8" r="1.6"/></svg>"#,
        "book" => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M5 4a2 2 0 0 1 2-2h12v18H7a2 2 0 0 0-2 2V4z"/><path d="M5 20a2 2 0 0 1 2-2h12"/></svg>"#,
        "star" => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3l2.7 5.6 6.1.8-4.5 4.3 1.1 6.1L12 17l-5.4 2.8 1.1-6.1L3.2 9.4l6.1-.8L12 3z"/></svg>"#,
        "check" => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 12.5l5 5L20 6.5"/></svg>"#,
        "alert" => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3L2.5 20h19L12 3z"/><path d="M12 10v4M12 17.5v.5"/></svg>"#,
        "search" => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><circle cx="11" cy="11" r="7"/><path d="M20 20l-3.8-3.8"/></svg>"#,
        "copy" => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="9" y="9" width="11" height="11" rx="2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/></svg>"#,
        "external" => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M14 4h6v6M20 4L10 14M9 5H6a2 2 0 0 0-2 2v11a2 2 0 0 0 2 2h11a2 2 0 0 0 2-2v-3"/></svg>"#,
        "grid" => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="8" height="8" rx="2"/><rect x="13" y="3" width="8" height="8" rx="2"/><rect x="3" y="13" width="8" height="8" rx="2"/><rect x="13" y="13" width="8" height="8" rx="2"/></svg>"#,
        "compare" => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M8 3v18M16 3v18M3 8h5M3 16h5M16 8h5M16 16h5"/></svg>"#,
        "eye" => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M2.5 12S6 5 12 5s9.5 7 9.5 7-3.5 7-9.5 7S2.5 12 2.5 12z"/><circle cx="12" cy="12" r="3"/></svg>"#,
        "history" => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M3.5 12a8.5 8.5 0 1 1 2.5 6"/><path d="M3.5 12H8M3.5 12V7.5M12 8v4.5l3 2"/></svg>"#,
        "sliders" => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><path d="M4 7h9M17 7h3M4 17h3M11 17h9"/><circle cx="15" cy="7" r="2.2"/><circle cx="9" cy="17" r="2.2"/></svg>"#,
        "code" => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M8 6l-5 6 5 6M16 6l5 6-5 6"/></svg>"#,
        "menu" => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M4 7h16M4 12h16M4 17h16"/></svg>"#,
        "download" => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3v12M7 10.5l5 5 5-5M4 21h16"/></svg>"#,
        "trash" => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13M10 11v6M14 11v6"/></svg>"#,
        "refresh" => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M20 12a8 8 0 1 1-2.3-5.6M20 3.5V8h-4.5"/></svg>"#,
        "plus" => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M12 5v14M5 12h14"/></svg>"#,
        "trophy" => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M7 4h10v5a5 5 0 0 1-10 0V4zM7 5H4a3 3 0 0 0 3.4 3M17 5h3a3 3 0 0 1-3.4 3M12 14v4M8.5 21h7M12 18l-1.8 3h3.6L12 18z"/></svg>"#,
        "palette" => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3a9 9 0 1 0 0 18c1.4 0 2-1 2-2.2 0-1.5 1.2-2.3 2.7-2.3H18a3.5 3.5 0 0 0 3.5-3.5C21.5 7.4 17.2 3 12 3z"/><circle cx="7.5" cy="10.5" r="1.2"/><circle cx="12" cy="7.5" r="1.2"/><circle cx="16.5" cy="10.5" r="1.2"/></svg>"#,
        "image" => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="4" width="18" height="16" rx="2"/><circle cx="9" cy="10" r="2"/><path d="M3 17l5-4 4 3 3.5-2.5L21 17"/></svg>"#,
        "type" => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M4 6V4h16v2M12 4v16M8.5 20h7"/></svg>"#,
        _ => "",
    }
}

fn icon_for_key(key: &str) -> &'static str {
    match key {
        "activity" => icon("activity"),
        "community" => icon("users"),
        "maintenance" => icon("wrench"),
        "bus" => icon("shield"),
        "releases" => icon("tag"),
        "docs" => icon("book"),
        _ => icon("pulse"),
    }
}

const CSS: &str = include_str!("../assets/style.css");

fn lang_switcher(lang: Lang, current_path: &str) -> String {
    let links: String = Lang::ALL
        .iter()
        .map(|l| {
            let active = if *l == lang { " lang-active" } else { "" };
            format!(
                r#"<a class="lang-link{active}" href="{current_path}lang={code}" hreflang="{html_lang}" lang="{html_lang}">{name}</a>"#,
                code = l.code(),
                html_lang = l.html_lang(),
                name = l.native_name()
            )
        })
        .collect();
    format!(r#"<nav class="lang-switch" dir="ltr" aria-label="Language">{links}</nav>"#)
}

fn sidebar(lang: Lang, settings: &Settings, active: &str) -> String {
    let v = lang.v2();
    let code = lang.code();
    let items = [
        ("dashboard", "/", "grid", v.nav_dashboard),
        ("compare", "/compare", "compare", v.nav_compare),
        ("watchlist", "/watchlist", "eye", v.nav_watchlist),
        ("history", "/history", "history", v.nav_history),
        ("settings", "/settings", "sliders", v.nav_settings),
        ("methodology", "/methodology", "book", v.nav_methodology),
        ("api", "/api-docs", "code", v.nav_api),
    ];
    let links: String = items
        .iter()
        .map(|(key, path, ic, label)| {
            let cls = if *key == active { "nav-link nav-active" } else { "nav-link" };
            format!(
                r#"<a class="{cls}" href="{path}?lang={code}"><span class="nav-icon">{}</span><span class="nav-label">{}</span></a>"#,
                icon(ic),
                esc(label)
            )
        })
        .collect();
    let logo_src = if settings.has_custom_logo {
        "/assets/custom-logo"
    } else {
        "/assets/logo.png"
    };
    format!(
        r#"<aside class="sidebar" id="sidebar">
  <a class="brand" href="/?lang={code}">
    <img class="brand-logo" src="{logo_src}" alt="{app_name}">
    <span class="brand-name">{app_name}</span>
    <span class="brand-tagline">{tagline}</span>
  </a>
  <nav class="side-nav">{links}</nav>
  <div class="side-foot"><span class="side-chip">{chip}</span></div>
</aside>
<div class="nav-overlay" id="nav-overlay"></div>"#,
        app_name = esc(&settings.app_name),
        tagline = esc(&settings.tagline),
        chip = esc(lang.texts().chip),
    )
}

fn layout(
    lang: Lang,
    settings: &Settings,
    active: &str,
    title: &str,
    body: &str,
    current_path: &str,
) -> String {
    let t = lang.texts();
    format!(
        r#"<!DOCTYPE html>
<html lang="{html_lang}" dir="{dir}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title} — {app_name}</title>
<meta name="description" content="{meta_description}">
<link rel="icon" type="image/png" href="/assets/logo.png">
<style>{CSS}</style>
<style>:root{{--violet:{accent1};--teal:{accent2}}}</style>
</head>
<body data-copied="{copied}" data-analyzing="{analyzing}">
<div class="bg-glow bg-glow-a"></div><div class="bg-glow bg-glow-b"></div>
<div class="shell">
{sidebar}
<div class="main-col">
<header class="topbar">
  <button type="button" class="menu-btn" id="menu-btn" aria-label="{menu_label}">{menu_icon}</button>
  <div class="topbar-side">
    {switcher}
    <span class="chip chip-top">{chip}</span>
  </div>
</header>
<main class="wrap">
{body}
</main>
<footer class="footer" dir="ltr">
  <span><i class="dot d1"></i><i class="dot d2"></i><i class="dot d3"></i><i class="dot d4"></i> MOOKA · Web Developer</span>
  <span>{app_name} · Open Source Pulse</span>
</footer>
</div>
</div>
<script>
document.querySelectorAll('[data-copy]').forEach(function(btn){{
  btn.addEventListener('click', function(){{
    var text = btn.getAttribute('data-copy');
    function done(){{ var old = btn.innerHTML; btn.textContent = document.body.getAttribute('data-copied'); setTimeout(function(){{ btn.innerHTML = old; }}, 1800); }}
    if (navigator.clipboard && navigator.clipboard.writeText) {{ navigator.clipboard.writeText(text).then(done); }}
    else {{ var ta=document.createElement('textarea'); ta.value=text; document.body.appendChild(ta); ta.select(); document.execCommand('copy'); ta.remove(); done(); }}
  }});
}});
var form = document.getElementById('analyze-form');
if (form) {{ form.addEventListener('submit', function(){{ var b=document.getElementById('analyze-btn'); if(b){{ b.disabled=true; b.textContent=document.body.getAttribute('data-analyzing'); }} }}); }}
var menuBtn = document.getElementById('menu-btn');
var overlay = document.getElementById('nav-overlay');
if (menuBtn) {{ menuBtn.addEventListener('click', function(){{ document.body.classList.toggle('nav-open'); }}); }}
if (overlay) {{ overlay.addEventListener('click', function(){{ document.body.classList.remove('nav-open'); }}); }}
document.querySelectorAll('[data-confirm]').forEach(function(el){{
  el.addEventListener('submit', function(ev){{ if (!window.confirm(el.getAttribute('data-confirm'))) ev.preventDefault(); }});
}});
['accent1','accent2'].forEach(function(id){{
  var picker = document.getElementById(id + '-picker');
  var text = document.getElementById(id);
  if (picker && text) {{
    picker.addEventListener('input', function(){{ text.value = picker.value.toUpperCase(); previewColors(); }});
    text.addEventListener('input', function(){{ if (/^#[0-9a-fA-F]{{6}}$/.test(text.value)) {{ picker.value = text.value; previewColors(); }} }});
  }}
}});
function previewColors(){{
  var a = document.getElementById('accent1'), b = document.getElementById('accent2');
  if (a && /^#[0-9a-fA-F]{{6}}$/.test(a.value)) document.documentElement.style.setProperty('--violet', a.value);
  if (b && /^#[0-9a-fA-F]{{6}}$/.test(b.value)) document.documentElement.style.setProperty('--teal', b.value);
}}
var logoInput = document.getElementById('logo-file');
if (logoInput) {{ logoInput.addEventListener('change', function(){{
  var f = logoInput.files && logoInput.files[0];
  var img = document.getElementById('logo-preview');
  if (f && img) {{ img.src = URL.createObjectURL(f); }}
}}); }}
var nameInput = document.getElementById('app-name');
if (nameInput) {{ nameInput.addEventListener('input', function(){{
  var p = document.getElementById('name-preview'); if (p) p.textContent = nameInput.value;
}}); }}
</script>
</body>
</html>"#,
        html_lang = lang.html_lang(),
        dir = lang.dir(),
        title = esc(title),
        app_name = esc(&settings.app_name),
        meta_description = esc(t.meta_description),
        accent1 = esc(&settings.accent1),
        accent2 = esc(&settings.accent2),
        copied = esc(t.copied),
        analyzing = esc(t.analyzing_btn),
        sidebar = sidebar(lang, settings, active),
        menu_label = esc(lang.v2().menu_label),
        menu_icon = icon("menu"),
        switcher = lang_switcher(lang, current_path),
        chip = esc(t.chip),
    )
}

fn score_class(score: u8) -> &'static str {
    match score {
        80..=100 => "s-great",
        60..=79 => "s-good",
        40..=59 => "s-warn",
        _ => "s-bad",
    }
}

fn search_form(lang: Lang, prefill: &str) -> String {
    let t = lang.texts();
    format!(
        r#"<form id="analyze-form" class="search glass" action="/analyze" method="get">
  <input type="hidden" name="lang" value="{code}">
  <label class="search-label" for="repo">{label}</label>
  <div class="search-row">
    <input id="repo" name="repo" type="text" dir="ltr" placeholder="gofiber/fiber" value="{prefill}" required autocomplete="off" spellcheck="false">
    <button id="analyze-btn" class="btn btn-primary" type="submit"><span class="btn-icon">{search}</span>{analyze_btn}</button>
  </div>
  <div class="examples">
    <span>{try_examples}</span>
    <a class="example" dir="ltr" href="/analyze?repo=gofiber%2Ffiber&lang={code}">gofiber/fiber</a>
    <a class="example" dir="ltr" href="/analyze?repo=Zaneris%2Fpassenger&lang={code}">Zaneris/passenger</a>
  </div>
</form>"#,
        code = lang.code(),
        label = esc(t.search_label),
        prefill = esc(prefill),
        search = icon("search"),
        analyze_btn = esc(t.analyze_btn),
        try_examples = esc(t.try_examples),
    )
}

fn alert_html(error: Option<&str>) -> String {
    error
        .map(|e| format!(r#"<div class="alert glass" role="alert">{}{}</div>"#, icon("alert"), esc(e)))
        .unwrap_or_default()
}

pub fn home(
    lang: Lang,
    settings: &Settings,
    recent: &[RecentItem],
    stats: &Stats,
    error: Option<&str>,
) -> String {
    let t = lang.texts();
    let v = lang.v2();
    let stats_html = if stats.analyses_count == 0 {
        format!(
            r#"<section class="stats glass"><h2>{}</h2><p class="muted">{}</p></section>"#,
            esc(v.stats_title),
            esc(v.stat_none)
        )
    } else {
        let avg = stats
            .avg_score
            .map(|a| format!("{a:.1}"))
            .unwrap_or_else(|| "—".into());
        let top = match (&stats.top_repo, stats.top_score) {
            (Some(repo), Some(score)) => format!(
                r#"<a class="stat-top" dir="ltr" href="/analyze?repo={}&lang={}">{}</a> <span class="{}">{}</span>"#,
                url_encode(repo),
                lang.code(),
                esc(repo),
                score_class(score),
                score
            ),
            _ => "—".to_string(),
        };
        let last = stats
            .last_activity
            .map(fmt_date)
            .unwrap_or_else(|| "—".into());
        format!(
            r#"<section class="stats glass"><h2>{title}</h2>
  <div class="stats-grid">
    <div class="stat"><span class="tile">{pulse}</span><span class="stat-value">{count}</span><span class="stat-label">{l1}</span></div>
    <div class="stat"><span class="tile">{activity}</span><span class="stat-value">{avg}</span><span class="stat-label">{l2}</span></div>
    <div class="stat"><span class="tile">{trophy}</span><span class="stat-value stat-value-sm">{top}</span><span class="stat-label">{l3}</span></div>
    <div class="stat"><span class="tile">{history_ic}</span><span class="stat-value stat-value-sm" dir="ltr">{last}</span><span class="stat-label">{l4}</span></div>
  </div>
</section>"#,
            title = esc(v.stats_title),
            pulse = icon("pulse"),
            count = stats.analyses_count,
            l1 = esc(v.stat_analyses),
            activity = icon("activity"),
            l2 = esc(v.stat_avg),
            trophy = icon("trophy"),
            l3 = esc(v.stat_top),
            history_ic = icon("history"),
            l4 = esc(v.stat_last),
        )
    };
    let recent_html = if recent.is_empty() {
        String::new()
    } else {
        let items: String = recent
            .iter()
            .map(|r| {
                let verdict = verdict_for(r.score, lang).0;
                format!(
                    r#"<a class="recent-item glass" href="/analyze?repo={}&lang={}">
                      <span class="recent-repo" dir="ltr">{}</span>
                      <span class="recent-verdict">{}</span>
                      <span class="recent-score {}">{}</span>
                    </a>"#,
                    url_encode(&r.repo),
                    lang.code(),
                    esc(&r.repo),
                    esc(verdict),
                    score_class(r.score),
                    r.score
                )
            })
            .collect();
        format!(
            r#"<section class="recent"><h2>{}</h2><div class="recent-grid">{items}</div></section>"#,
            esc(t.recent_title)
        )
    };
    let body = format!(
        r#"<section class="hero">
  <div class="hero-icon">{pulse}</div>
  <h1>{before}<span class="accent">{accent}</span>{after}</h1>
  <p class="hero-sub">{hero_sub}</p>
  {error_html}
  {form}
</section>
{stats_html}
<section class="how">
  <div class="how-card glass"><span class="tile">{a}</span><h3>{how1_title}</h3><p>{how1_body}</p></div>
  <div class="how-card glass"><span class="tile">{u}</span><h3>{how2_title}</h3><p>{how2_body}</p></div>
  <div class="how-card glass"><span class="tile">{tg}</span><h3>{how3_title}</h3><p>{how3_body}</p></div>
</section>
{recent_html}"#,
        pulse = icon("pulse"),
        before = esc(t.hero_before),
        accent = esc(t.hero_accent),
        after = esc(t.hero_after),
        hero_sub = esc(t.hero_sub),
        error_html = alert_html(error),
        form = search_form(lang, ""),
        a = icon("activity"),
        u = icon("users"),
        tg = icon("tag"),
        how1_title = esc(t.how1_title),
        how1_body = esc(t.how1_body),
        how2_title = esc(t.how2_title),
        how2_body = esc(t.how2_body),
        how3_title = esc(t.how3_title),
        how3_body = esc(t.how3_body),
    );
    layout(lang, settings, "dashboard", t.home_title, &body, "/?")
}

pub fn result(lang: Lang, settings: &Settings, a: &Analysis) -> String {
    let t = lang.texts();
    let v = lang.v2();
    let repo = &a.repo;
    let circumference = 2.0 * std::f64::consts::PI * 84.0;
    let filled = circumference * a.score as f64 / 100.0;
    let license = repo
        .license
        .as_ref()
        .and_then(|l| l.spdx_id.clone().or_else(|| l.name.clone()))
        .unwrap_or_else(|| t.no_license.into());
    let language = repo.language.clone().unwrap_or_else(|| "—".into());
    let description = repo
        .description
        .clone()
        .unwrap_or_else(|| t.no_description.into());
    let topics: String = repo
        .topics
        .iter()
        .take(8)
        .map(|tp| format!(r#"<span class="topic" dir="ltr">{}</span>"#, esc(tp)))
        .collect();
    let cached_note = if a.cached {
        format!(r#"<span class="cached">{}</span>"#, esc(t.cached_note))
    } else {
        String::new()
    };
    let x_intent = format!(
        "https://x.com/intent/post?text={}",
        url_encode(&a.share_text)
    );
    let gauge_aria = fill(t.gauge_aria_tpl, &[("score", &a.score.to_string())]);

    let subscores: String = a
        .subscores
        .iter()
        .map(|s| {
            format!(
                r#"<article class="sub glass">
                  <div class="sub-head"><span class="tile">{icon}</span><h3>{title}</h3><span class="sub-score {cls}">{score}</span></div>
                  <div class="bar"><span class="bar-fill {cls}" style="width:{score}%"></span></div>
                  <p>{detail}</p>
                  <span class="weight">{weight_label}</span>
                </article>"#,
                icon = icon_for_key(&s.key),
                title = esc(&s.title),
                score = s.score,
                cls = score_class(s.score),
                detail = esc(&s.detail),
                weight_label = esc(&fill(
                    t.weight_tpl,
                    &[("weight", &s.weight.to_string())]
                )),
            )
        })
        .collect();

    let strengths: String = a
        .strengths
        .iter()
        .map(|s| format!("<li>{}{}</li>", icon("check"), esc(s)))
        .collect();
    let risks: String = a
        .risks
        .iter()
        .map(|s| format!("<li>{}{}</li>", icon("alert"), esc(s)))
        .collect();

    let body = format!(
        r#"<section class="result-head">
  <a class="back" href="/?lang={code}">{back}</a>
  {cached_note}
</section>
<section class="pulse-card glass">
  <div class="gauge-wrap">
    <svg class="gauge" viewBox="0 0 200 200" role="img" aria-label="{gauge_aria}">
      <circle class="gauge-track" cx="100" cy="100" r="84"/>
      <circle class="gauge-value {cls}" cx="100" cy="100" r="84" stroke-dasharray="{filled:.1} {circ:.1}"/>
    </svg>
    <div class="gauge-center"><span class="gauge-score">{score}</span><span class="gauge-of">{gauge_of}</span></div>
  </div>
  <div class="pulse-info">
    <span class="chip chip-inline">{card_chip}</span>
    <h1 class="repo-name">{full_name}</h1>
    <p class="verdict {cls}">{verdict}</p>
    <p class="verdict-detail">{verdict_detail}</p>
    <p class="repo-desc">{description}</p>
    <div class="meta-row">
      <span class="meta">{star} {stars} {stars_word}</span>
      <span class="meta">{fork_icon} {forks} {forks_word}</span>
      <span class="meta">{language_label}: <bdi>{language}</bdi></span>
      <span class="meta">{license_label}: <bdi>{license}</bdi></span>
    </div>
    <div class="topics">{topics}</div>
    <div class="actions">
      <button type="button" class="btn btn-primary" data-copy="{share_attr}">{copy} {copy_share}</button>
      <a class="btn btn-ghost" href="{x_intent}" target="_blank" rel="noopener">{share_x}</a>
      <a class="btn btn-ghost" href="{html_url}" target="_blank" rel="noopener">{external} {source_github}</a>
      <form class="inline-form" action="/watchlist/add" method="post">
        <input type="hidden" name="repo" value="{full_name}">
        <input type="hidden" name="lang" value="{code}">
        <button type="submit" class="btn btn-ghost">{eye} {watch_add}</button>
      </form>
      <a class="btn btn-ghost" href="/export?repo={repo_enc}&format=json&lang={code}">{download} {export_json}</a>
      <a class="btn btn-ghost" href="/export?repo={repo_enc}&format=csv&lang={code}">{download} {export_csv}</a>
    </div>
  </div>
</section>
<section class="subs">{subscores}</section>
<section class="lists">
  <article class="list-card glass strengths"><h2>{strengths_title}</h2><ul>{strengths}</ul></article>
  <article class="list-card glass risks"><h2>{risks_title}</h2><ul>{risks}</ul></article>
</section>
<section class="again">{form}</section>
<p class="method-note">{method_note}</p>"#,
        code = lang.code(),
        back = esc(t.back),
        gauge_aria = esc(&gauge_aria),
        score = a.score,
        cls = score_class(a.score),
        filled = filled,
        circ = circumference,
        gauge_of = esc(t.gauge_of),
        card_chip = esc(t.card_chip),
        full_name = esc(&repo.full_name),
        verdict = esc(&a.verdict),
        verdict_detail = esc(&a.verdict_detail),
        description = esc(&description),
        star = icon("star"),
        stars = fmt_num(repo.stargazers_count),
        stars_word = esc(t.stars_word),
        fork_icon = icon("users"),
        forks = fmt_num(repo.forks_count),
        forks_word = esc(t.forks_word),
        language_label = esc(t.language_label),
        language = esc(&language),
        license_label = esc(t.license_label),
        license = esc(&license),
        share_attr = esc(&a.share_text),
        copy = icon("copy"),
        copy_share = esc(t.copy_share),
        share_x = esc(t.share_x),
        external = icon("external"),
        source_github = esc(t.source_github),
        html_url = esc(&repo.html_url),
        eye = icon("eye"),
        watch_add = esc(v.watch_add_from_result),
        download = icon("download"),
        export_json = esc(v.export_json),
        export_csv = esc(v.export_csv),
        repo_enc = url_encode(&repo.full_name),
        strengths_title = esc(t.strengths_title),
        risks_title = esc(t.risks_title),
        form = search_form(lang, &repo.full_name),
        method_note = esc(t.method_note),
    );
    let title = fill(t.result_title_tpl, &[("repo", &repo.full_name)]);
    let current = format!("/analyze?repo={}&", url_encode(&repo.full_name));
    layout(lang, settings, "dashboard", &title, &body, &current)
}

pub fn error_page(lang: Lang, settings: &Settings, message: &str) -> String {
    let t = lang.texts();
    let body = format!(
        r#"<section class="hero">
  <div class="hero-icon">{pulse}</div>
  <h1>{before}<span class="accent">{accent}</span>{after}</h1>
  {error_html}
  {form}
</section>"#,
        pulse = icon("pulse"),
        before = esc(t.hero_before),
        accent = esc(t.hero_accent),
        after = esc(t.hero_after),
        error_html = alert_html(Some(message)),
        form = search_form(lang, ""),
    );
    layout(lang, settings, "dashboard", t.home_title, &body, "/?")
}

/// نتيجة المقارنة الإجمالية: (رقم المتفوق 0/1 أو None للتعادل، الفارق).
pub fn compare_outcome(a: u8, b: u8) -> (Option<usize>, u8) {
    match a.cmp(&b) {
        std::cmp::Ordering::Greater => (Some(0), a - b),
        std::cmp::Ordering::Less => (Some(1), b - a),
        std::cmp::Ordering::Equal => (None, 0),
    }
}

pub fn compare(
    lang: Lang,
    settings: &Settings,
    a_input: &str,
    b_input: &str,
    pair: Option<(&Analysis, &Analysis)>,
    error: Option<&str>,
) -> String {
    let v = lang.v2();
    let code = lang.code();
    let result_html = match pair {
        None => String::new(),
        Some((a, b)) => {
            let (winner, diff) = compare_outcome(a.score, b.score);
            let summary = match winner {
                Some(i) => {
                    let name = if i == 0 { &a.repo.full_name } else { &b.repo.full_name };
                    fill(
                        v.compare_winner_tpl,
                        &[("winner", name), ("diff", &diff.to_string())],
                    )
                }
                None => v.compare_tie.to_string(),
            };
            let cell = |score: u8, other: u8| -> String {
                let win = if score > other { " cell-win" } else { "" };
                format!(
                    r#"<td class="cmp-score {}{}">{}</td>"#,
                    score_class(score),
                    win,
                    score
                )
            };
            let mut rows = format!(
                r#"<tr class="cmp-total"><th>{} {}</th>{}{}<td class="cmp-diff">{}</td></tr>"#,
                icon("pulse"),
                esc(v.compare_total),
                cell(a.score, b.score),
                cell(b.score, a.score),
                diff
            );
            for (sa, sb) in a.subscores.iter().zip(b.subscores.iter()) {
                let d = (sa.score as i16 - sb.score as i16).abs();
                rows.push_str(&format!(
                    r#"<tr><th><span class="cmp-metric"><span class="tile tile-sm">{}</span><span>{}</span><span class="weight">{}%</span></span></th>{}{}<td class="cmp-diff">{}</td></tr>"#,
                    icon_for_key(&sa.key),
                    esc(&sa.title),
                    sa.weight,
                    cell(sa.score, sb.score),
                    cell(sb.score, sa.score),
                    d
                ));
            }
            let head = |x: &Analysis| -> String {
                format!(
                    r#"<th class="cmp-repo"><a dir="ltr" href="/analyze?repo={}&lang={}">{}</a><span class="cmp-verdict {}">{}</span></th>"#,
                    url_encode(&x.repo.full_name),
                    code,
                    esc(&x.repo.full_name).replace("/", "/<wbr>"),
                    score_class(x.score),
                    esc(&x.verdict)
                )
            };
            format!(
                r#"<section class="compare-result glass">
  <p class="compare-summary">{trophy} {summary}</p>
  <div class="table-scroll"><table class="cmp-table">
    <thead><tr><th>{criterion}</th>{ha}{hb}<th>{diff_label}</th></tr></thead>
    <tbody>{rows}</tbody>
  </table></div>
</section>"#,
                trophy = icon("trophy"),
                summary = esc(&summary),
                criterion = esc(v.compare_criterion),
                ha = head(a),
                hb = head(b),
                diff_label = esc(v.compare_diff),
            )
        }
    };
    let body = format!(
        r#"<section class="page-head">
  <span class="tile">{compare_ic}</span>
  <div><h1>{title}</h1><p>{sub}</p></div>
</section>
{error_html}
<form class="compare-form glass" action="/compare" method="get">
  <input type="hidden" name="lang" value="{code}">
  <div class="compare-inputs">
    <div class="field">
      <label for="repo-a">{a_label}</label>
      <input id="repo-a" name="a" type="text" dir="ltr" placeholder="gofiber/fiber" value="{a_input}" required autocomplete="off" spellcheck="false">
    </div>
    <span class="vs" aria-hidden="true">VS</span>
    <div class="field">
      <label for="repo-b">{b_label}</label>
      <input id="repo-b" name="b" type="text" dir="ltr" placeholder="Zaneris/passenger" value="{b_input}" required autocomplete="off" spellcheck="false">
    </div>
  </div>
  <button type="submit" class="btn btn-primary">{compare_ic} {compare_btn}</button>
</form>
{result_html}"#,
        compare_ic = icon("compare"),
        title = esc(v.compare_title),
        sub = esc(v.compare_sub),
        error_html = alert_html(error),
        a_label = esc(v.compare_a_label),
        a_input = esc(a_input),
        b_label = esc(v.compare_b_label),
        b_input = esc(b_input),
        compare_btn = esc(v.compare_btn),
    );
    let current = if a_input.is_empty() && b_input.is_empty() {
        "/compare?".to_string()
    } else {
        format!(
            "/compare?a={}&b={}&",
            url_encode(a_input),
            url_encode(b_input)
        )
    };
    layout(lang, settings, "compare", v.compare_title, &body, &current)
}

pub fn watchlist(
    lang: Lang,
    settings: &Settings,
    items: &[WatchItem],
    error: Option<&str>,
) -> String {
    let v = lang.v2();
    let code = lang.code();
    let list_html = if items.is_empty() {
        format!(r#"<p class="muted empty-note">{}</p>"#, esc(v.watch_empty))
    } else {
        let cards: String = items
            .iter()
            .map(|w| {
                let score_html = match w.last_score {
                    Some(s) => format!(
                        r#"<span class="watch-score {}">{}</span><span class="watch-verdict">{}</span>"#,
                        score_class(s),
                        s,
                        esc(verdict_for(s, lang).0)
                    ),
                    None => format!(r#"<span class="watch-verdict">{}</span>"#, esc(v.watch_never)),
                };
                let checked = w
                    .last_analyzed_at
                    .map(|ts| format!("{}: <span dir=\"ltr\">{}</span>", esc(v.watch_last_checked), fmt_date(ts)))
                    .unwrap_or_default();
                format!(
                    r#"<article class="watch-card glass">
  <div class="watch-main">
    <a class="watch-repo" dir="ltr" href="/analyze?repo={enc}&lang={code}">{repo}</a>
    <span class="watch-meta">{checked}</span>
  </div>
  <div class="watch-side"><span class="watch-score-label">{last_score_label}</span>{score_html}</div>
  <div class="watch-actions">
    <a class="btn btn-ghost btn-sm" href="/analyze?repo={enc}&lang={code}">{refresh} {reanalyze}</a>
    <form class="inline-form" action="/watchlist/remove" method="post">
      <input type="hidden" name="repo" value="{repo}">
      <input type="hidden" name="lang" value="{code}">
      <button type="submit" class="btn btn-ghost btn-sm btn-danger">{trash} {remove}</button>
    </form>
  </div>
</article>"#,
                    enc = url_encode(&w.repo),
                    repo = esc(&w.repo),
                    last_score_label = esc(v.watch_last_score),
                    refresh = icon("refresh"),
                    reanalyze = esc(v.watch_reanalyze),
                    trash = icon("trash"),
                    remove = esc(v.watch_remove),
                )
            })
            .collect();
        format!(r#"<section class="watch-grid">{cards}</section>"#)
    };
    let body = format!(
        r#"<section class="page-head">
  <span class="tile">{eye}</span>
  <div><h1>{title}</h1><p>{sub}</p></div>
</section>
{error_html}
<form class="add-form glass" action="/watchlist/add" method="post">
  <input type="hidden" name="lang" value="{code}">
  <div class="field">
    <label for="watch-repo">{add_label}</label>
    <div class="search-row">
      <input id="watch-repo" name="repo" type="text" dir="ltr" placeholder="gofiber/fiber" required autocomplete="off" spellcheck="false">
      <button type="submit" class="btn btn-primary">{plus} {add_btn}</button>
    </div>
  </div>
</form>
{list_html}"#,
        eye = icon("eye"),
        title = esc(v.watch_title),
        sub = esc(v.watch_sub),
        error_html = alert_html(error),
        add_label = esc(v.watch_add_label),
        plus = icon("plus"),
        add_btn = esc(v.watch_add_btn),
    );
    layout(lang, settings, "watchlist", v.watch_title, &body, "/watchlist?")
}

pub fn history(
    lang: Lang,
    settings: &Settings,
    items: &[RecentItem],
    query: &str,
    sort: &str,
) -> String {
    let v = lang.v2();
    let code = lang.code();
    let selected = |value: &str| if value == sort { " selected" } else { "" };
    let table_html = if items.is_empty() {
        format!(r#"<p class="muted empty-note">{}</p>"#, esc(v.history_empty))
    } else {
        let rows: String = items
            .iter()
            .map(|r| {
                format!(
                    r#"<tr>
  <td><a class="hist-repo" dir="ltr" href="/analyze?repo={enc}&lang={code}">{repo}</a></td>
  <td class="cmp-score {cls}">{score}</td>
  <td class="hist-col-verdict">{verdict}</td>
  <td class="hist-col-date" dir="ltr">{date}</td>
  <td class="hist-actions">
    <a class="btn btn-ghost btn-sm" href="/analyze?repo={enc}&lang={code}">{view}</a>
    <form class="inline-form" action="/history/delete" method="post">
      <input type="hidden" name="repo" value="{repo}">
      <input type="hidden" name="lang" value="{code}">
      <button type="submit" class="btn btn-ghost btn-sm btn-danger">{trash} {delete}</button>
    </form>
  </td>
</tr>"#,
                    enc = url_encode(&r.repo),
                    repo = esc(&r.repo),
                    cls = score_class(r.score),
                    score = r.score,
                    verdict = esc(verdict_for(r.score, lang).0),
                    date = fmt_date(r.analyzed_at),
                    view = esc(v.history_view),
                    trash = icon("trash"),
                    delete = esc(v.history_delete),
                )
            })
            .collect();
        format!(
            r#"<section class="glass table-card"><div class="table-scroll"><table class="hist-table">
  <thead><tr><th>{repo_h}</th><th>{score_h}</th><th class="hist-col-verdict">{verdict_h}</th><th class="hist-col-date">{date_h}</th><th>{actions_h}</th></tr></thead>
  <tbody>{rows}</tbody>
</table></div></section>"#,
            repo_h = esc(v.history_repo),
            score_h = esc(v.history_score),
            verdict_h = esc(lang.texts().card_chip),
            date_h = esc(v.history_date),
            actions_h = esc(v.history_actions),
        )
    };
    let body = format!(
        r#"<section class="page-head">
  <span class="tile">{history_ic}</span>
  <div><h1>{title}</h1><p>{sub}</p></div>
</section>
<form class="history-tools glass" action="/history" method="get">
  <input type="hidden" name="lang" value="{code}">
  <div class="search-row">
    <input name="q" type="search" dir="auto" placeholder="{search_ph}" value="{query}" autocomplete="off">
    <select name="sort" aria-label="sort">
      <option value="recent"{s_recent}>{sort_recent}</option>
      <option value="score_desc"{s_desc}>{sort_desc}</option>
      <option value="score_asc"{s_asc}>{sort_asc}</option>
      <option value="name"{s_name}>{sort_name}</option>
    </select>
    <button type="submit" class="btn btn-primary">{search} {apply}</button>
  </div>
</form>
{table_html}
<form class="clear-form" action="/history/clear" method="post" data-confirm="{clear_confirm}">
  <input type="hidden" name="lang" value="{code}">
  <button type="submit" class="btn btn-ghost btn-danger">{trash} {clear}</button>
</form>"#,
        history_ic = icon("history"),
        title = esc(v.history_title),
        sub = esc(v.history_sub),
        search_ph = esc(v.history_search_ph),
        query = esc(query),
        s_recent = selected("recent"),
        s_desc = selected("score_desc"),
        s_asc = selected("score_asc"),
        s_name = selected("name"),
        sort_recent = esc(v.history_sort_recent),
        sort_desc = esc(v.history_sort_score_desc),
        sort_asc = esc(v.history_sort_score_asc),
        sort_name = esc(v.history_sort_name),
        search = icon("search"),
        apply = esc(v.history_apply),
        clear_confirm = esc(v.history_clear_confirm),
        trash = icon("trash"),
        clear = esc(v.history_clear),
    );
    let current = format!("/history?q={}&sort={}&", url_encode(query), url_encode(sort));
    layout(lang, settings, "history", v.history_title, &body, &current)
}

pub fn settings_page(
    lang: Lang,
    settings: &Settings,
    saved: bool,
    error: Option<&str>,
) -> String {
    let v = lang.v2();
    let code = lang.code();
    let saved_html = if saved {
        format!(
            r#"<div class="alert glass alert-ok" role="status">{}{}</div>"#,
            icon("check"),
            esc(v.settings_saved)
        )
    } else {
        String::new()
    };
    let logo_src = if settings.has_custom_logo {
        "/assets/custom-logo"
    } else {
        "/assets/logo.png"
    };
    let logo_current = if settings.has_custom_logo {
        v.settings_logo_current_custom
    } else {
        v.settings_logo_current_default
    };
    let body = format!(
        r#"<section class="page-head">
  <span class="tile">{sliders}</span>
  <div><h1>{title}</h1><p>{sub}</p></div>
</section>
{saved_html}
{error_html}
<p class="local-note glass">{alert_ic} {local_note}</p>
<form class="settings-form glass" action="/settings" method="post" enctype="multipart/form-data">
  <input type="hidden" name="lang" value="{code}">
  <fieldset>
    <legend>{type_ic} {identity_title}</legend>
    <div class="field">
      <label for="app-name">{app_name_label}</label>
      <input id="app-name" name="app_name" type="text" maxlength="60" value="{app_name}" required>
    </div>
    <div class="field">
      <label for="tagline">{tagline_label}</label>
      <input id="tagline" name="tagline" type="text" maxlength="120" value="{tagline}">
    </div>
  </fieldset>
  <fieldset>
    <legend>{palette} {colors_title}</legend>
    <div class="color-grid">
      <div class="field">
        <label for="accent1">{accent1_label}</label>
        <div class="color-row">
          <input id="accent1-picker" type="color" value="{accent1}">
          <input id="accent1" name="accent1" type="text" dir="ltr" value="{accent1}" pattern='#[0-9a-fA-F]{{6}}' required>
        </div>
      </div>
      <div class="field">
        <label for="accent2">{accent2_label}</label>
        <div class="color-row">
          <input id="accent2-picker" type="color" value="{accent2}">
          <input id="accent2" name="accent2" type="text" dir="ltr" value="{accent2}" pattern='#[0-9a-fA-F]{{6}}' required>
        </div>
      </div>
    </div>
  </fieldset>
  <fieldset>
    <legend>{image_ic} {logo_title}</legend>
    <p class="muted">{logo_current}</p>
    <div class="field">
      <label for="logo-file">{logo_label}</label>
      <input id="logo-file" name="logo" type="file" accept="image/png,image/jpeg,image/webp,image/svg+xml">
      <span class="hint">{logo_hint}</span>
    </div>
  </fieldset>
  <div class="preview glass">
    <span class="preview-label">{preview_label}</span>
    <img id="logo-preview" class="brand-logo" src="{logo_src}" alt="">
    <span id="name-preview" class="brand-name">{app_name}</span>
    <span class="chip">{tagline}</span>
    <button type="button" class="btn btn-primary btn-sm">{pulse} {analyze_btn}</button>
  </div>
  <button type="submit" class="btn btn-primary">{check} {save}</button>
</form>
<div class="settings-danger glass">
  <form class="inline-form" action="/settings/logo/reset" method="post">
    <input type="hidden" name="lang" value="{code}">
    <button type="submit" class="btn btn-ghost">{refresh} {reset_logo}</button>
  </form>
  <form class="inline-form" action="/settings/reset" method="post">
    <input type="hidden" name="lang" value="{code}">
    <button type="submit" class="btn btn-ghost btn-danger">{trash} {reset_identity}</button>
  </form>
</div>"#,
        sliders = icon("sliders"),
        title = esc(v.settings_title),
        sub = esc(v.settings_sub),
        error_html = alert_html(error),
        alert_ic = icon("alert"),
        local_note = esc(v.settings_local_note),
        type_ic = icon("type"),
        identity_title = esc(v.settings_identity_title),
        app_name_label = esc(v.settings_app_name),
        app_name = esc(&settings.app_name),
        tagline_label = esc(v.settings_tagline),
        tagline = esc(&settings.tagline),
        palette = icon("palette"),
        colors_title = esc(v.settings_colors_title),
        accent1_label = esc(v.settings_accent1),
        accent1 = esc(&settings.accent1),
        accent2_label = esc(v.settings_accent2),
        accent2 = esc(&settings.accent2),
        image_ic = icon("image"),
        logo_title = esc(v.settings_logo_title),
        logo_current = esc(logo_current),
        logo_label = esc(v.settings_logo),
        logo_hint = esc(v.settings_logo_hint),
        preview_label = esc(v.settings_preview),
        pulse = icon("pulse"),
        analyze_btn = esc(lang.texts().analyze_btn),
        check = icon("check"),
        save = esc(v.settings_save),
        refresh = icon("refresh"),
        reset_logo = esc(v.settings_reset_logo),
        trash = icon("trash"),
        reset_identity = esc(v.settings_reset_identity),
    );
    layout(lang, settings, "settings", v.settings_title, &body, "/settings?")
}

pub fn methodology(lang: Lang, settings: &Settings) -> String {
    let t = lang.texts();
    let v = lang.v2();
    let subs = [
        ("activity", t.sub_activity, 25, v.sub_desc_activity),
        ("community", t.sub_community, 20, v.sub_desc_community),
        ("maintenance", t.sub_maintenance, 15, v.sub_desc_maintenance),
        ("bus", t.sub_bus, 15, v.sub_desc_bus),
        ("releases", t.sub_releases, 15, v.sub_desc_releases),
        ("docs", t.sub_docs, 10, v.sub_desc_docs),
    ];
    let cards: String = subs
        .iter()
        .map(|(key, title, weight, desc)| {
            format!(
                r#"<article class="sub glass">
  <div class="sub-head"><span class="tile">{}</span><h3>{}</h3><span class="sub-score s-good">{}%</span></div>
  <div class="bar"><span class="bar-fill" style="width:{}%"></span></div>
  <p>{}</p>
</article>"#,
                icon_for_key(key),
                esc(title),
                weight,
                weight * 4,
                esc(desc)
            )
        })
        .collect();
    let body = format!(
        r#"<section class="page-head">
  <span class="tile">{book}</span>
  <div><h1>{title}</h1><p>{sub}</p></div>
</section>
<h2 class="section-title">{weights_title}</h2>
<section class="subs">{cards}</section>
<section class="lists">
  <article class="list-card glass"><h2>{bands_title}</h2><ul>
    <li>{check} <span class="s-great">{band_great}</span></li>
    <li>{check} <span class="s-good">{band_good}</span></li>
    <li>{check} <span class="s-warn">{band_warn}</span></li>
    <li>{check} <span class="s-bad">{band_bad}</span></li>
  </ul></article>
  <article class="list-card glass"><h2>{limits_title}</h2><p class="muted">{limits_body}</p>
  <p class="method-note method-note-start">{method_note}</p></article>
</section>"#,
        book = icon("book"),
        title = esc(v.method_title),
        sub = esc(v.method_sub),
        weights_title = esc(v.method_weights_title),
        bands_title = esc(v.method_bands_title),
        check = icon("check"),
        band_great = esc(v.method_band_great),
        band_good = esc(v.method_band_good),
        band_warn = esc(v.method_band_warn),
        band_bad = esc(v.method_band_bad),
        limits_title = esc(v.method_limits_title),
        limits_body = esc(v.method_limits_body),
        method_note = esc(t.method_note),
    );
    layout(lang, settings, "methodology", v.method_title, &body, "/methodology?")
}

pub fn api_docs(lang: Lang, settings: &Settings) -> String {
    let v = lang.v2();
    let code = lang.code();
    let body = format!(
        r#"<section class="page-head">
  <span class="tile">{code_ic}</span>
  <div><h1>{title}</h1><p>{sub}</p></div>
</section>
<section class="glass table-card"><div class="table-scroll"><table class="hist-table api-table">
  <thead><tr><th>{endpoints}</th><th>{params}</th></tr></thead>
  <tbody>
    <tr>
      <td><code dir="ltr">GET /api/analyze?repo=owner/repo&amp;lang={code}</code><p class="muted">{analyze_desc}</p></td>
      <td><code dir="ltr">repo</code> — {repo_param}<br><code dir="ltr">lang</code> — {lang_param}</td>
    </tr>
    <tr>
      <td><code dir="ltr">GET /export?repo=owner/repo&amp;format=json|csv&amp;lang={code}</code><p class="muted">{export_desc}</p></td>
      <td><code dir="ltr">repo</code> — {repo_param}<br><code dir="ltr">format</code> — {format_param}<br><code dir="ltr">lang</code> — {lang_param}</td>
    </tr>
    <tr>
      <td><code dir="ltr">GET /healthz</code><p class="muted">{health_desc}</p></td>
      <td>—</td>
    </tr>
  </tbody>
</table></div></section>
<h2 class="section-title">{example_title}</h2>
<pre class="code-block glass" dir="ltr">curl "http://localhost:8080/api/analyze?repo=gofiber/fiber&amp;lang={code}"

{{
  "score": 95,
  "verdict": "…",
  "subscores": [{{ "key": "activity", "score": 100, "weight": 25 }}],
  "strengths": ["…"],
  "risks": ["…"],
  "cached": false
}}</pre>"#,
        code_ic = icon("code"),
        title = esc(v.api_title),
        sub = esc(v.api_sub),
        endpoints = esc(v.api_endpoints_title),
        params = esc(v.api_params_title),
        analyze_desc = esc(v.api_analyze_desc),
        export_desc = esc(v.api_export_desc),
        health_desc = esc(v.api_health_desc),
        repo_param = esc(v.api_repo_param),
        lang_param = esc(v.api_lang_param),
        format_param = esc(v.api_format_param),
        example_title = esc(v.api_example_title),
    );
    layout(lang, settings, "api", v.api_title, &body, "/api-docs?")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compare_outcome_picks_winner_and_diff() {
        assert_eq!(compare_outcome(95, 76), (Some(0), 19));
        assert_eq!(compare_outcome(76, 95), (Some(1), 19));
        assert_eq!(compare_outcome(80, 80), (None, 0));
    }
}

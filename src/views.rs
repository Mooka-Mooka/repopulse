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
        "globe" => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3c2.5 2.6 3.8 5.7 3.8 9S14.5 18.4 12 21c-2.5-2.6-3.8-5.7-3.8-9S9.5 5.6 12 3z"/></svg>"#,
        "chevron" => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M6 9.5l6 6 6-6"/></svg>"#,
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

const CSS: &str = include_str!("../assets/tailwind.css");

fn lang_switcher(lang: Lang, current_path: &str) -> String {
    let label = lang.v2().language_label;
    let options: String = Lang::ALL
        .iter()
        .map(|l| {
            let active = *l == lang;
            let cls = if active { "lang-option is-active" } else { "lang-option" };
            let check = if active { icon("check") } else { "" };
            format!(
                r#"<a class="{cls}" role="option" aria-selected="{active}" href="{current_path}lang={code}" hreflang="{html_lang}" lang="{html_lang}"><span class="min-w-0 flex-1 truncate">{name}</span><span class="lang-code" dir="ltr">{code_upper}</span><span class="lang-check" aria-hidden="true">{check}</span></a>"#,
                code = l.code(),
                code_upper = l.code().to_uppercase(),
                html_lang = l.html_lang(),
                name = l.native_name(),
            )
        })
        .collect();
    format!(
        r#"<div class="lang-select" id="lang-select">
  <button type="button" class="lang-btn" id="lang-btn" aria-haspopup="listbox" aria-expanded="false" aria-controls="lang-menu" aria-label="{label}: {current}">{globe}<span class="lang-btn-name" lang="{html_lang}">{current}</span><span class="lang-chevron" aria-hidden="true">{chevron}</span></button>
  <div class="lang-menu" id="lang-menu" role="listbox" aria-label="{label}" hidden>{options}</div>
</div>"#,
        label = esc(label),
        current = lang.native_name(),
        html_lang = lang.html_lang(),
        globe = icon("globe"),
        chevron = icon("chevron"),
    )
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
  <a class="flex min-w-0 flex-col items-start gap-2 text-ink no-underline" href="/?lang={code}">
    <img class="brand-logo" src="{logo_src}" alt="{app_name}">
    <span class="brand-name">{app_name}</span>
    <span class="brand-tagline">{tagline}</span>
  </a>
  <nav class="flex flex-col gap-2">{links}</nav>
  <div class="mt-auto"><span class="side-chip">{chip}</span></div>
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
    let v = lang.v2();
    let (page_icon, page_title, page_sub) = match active {
        "compare" => ("compare", v.nav_compare, v.compare_sub),
        "watchlist" => ("eye", v.nav_watchlist, v.watch_sub),
        "history" => ("history", v.nav_history, v.history_sub),
        "settings" => ("sliders", v.nav_settings, v.settings_sub),
        "methodology" => ("book", v.nav_methodology, v.method_sub),
        "api" => ("code", v.nav_api, v.api_sub),
        _ => ("grid", v.nav_dashboard, t.home_title),
    };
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
<div class="flex min-w-0 flex-col">
<header class="app-header h-[72px] max-xs:h-16">
  <div class="mx-auto flex h-full w-full max-w-[calc(1120px+2*var(--page-pad))] items-center gap-3 px-(--page-pad) max-xs:gap-2">
    <button type="button" class="menu-btn" id="menu-btn" aria-label="{menu_label}" aria-expanded="false" aria-controls="sidebar">{menu_icon}</button>
    <span class="tile tile-sm max-xs:hidden" aria-hidden="true">{page_icon}</span>
    <div class="min-w-0 flex-1">
      <p class="header-title">{page_title}</p>
      <p class="header-sub max-xs:hidden">{page_sub}</p>
    </div>
    <span class="version-badge max-tab:hidden" dir="ltr">v{version}</span>
    <a class="header-link max-desk:hidden" href="https://github.com/Mooka-Mooka/repopulse" target="_blank" rel="noopener"><span dir="ltr">GitHub</span>{external_icon}</a>
    {switcher}
  </div>
</header>
<main class="relative z-[1] mx-auto w-full max-w-[calc(1120px+2*var(--page-pad))] flex-1 px-(--page-pad) pt-6 pb-16">
{body}
</main>
<footer class="relative z-[1] flex flex-wrap justify-between gap-x-6 gap-y-3 border-t border-line/45 px-(--page-pad) pt-6 pb-8 text-sm text-faint max-xs:flex-col max-xs:gap-2" dir="ltr">
  <span><i class="me-1 inline-block size-2 rounded-full bg-violet-light"></i><i class="me-1 inline-block size-2 rounded-full bg-brand-red"></i><i class="me-1 inline-block size-2 rounded-full bg-brand-orange"></i><i class="me-1 inline-block size-2 rounded-full bg-[#19c2c2]"></i> MOOKA · Web Developer</span>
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
if (menuBtn) {{ menuBtn.addEventListener('click', function(){{ var open = document.body.classList.toggle('nav-open'); menuBtn.setAttribute('aria-expanded', open ? 'true' : 'false'); }}); }}
if (overlay) {{ overlay.addEventListener('click', function(){{ document.body.classList.remove('nav-open'); if (menuBtn) menuBtn.setAttribute('aria-expanded', 'false'); }}); }}
var langBtn = document.getElementById('lang-btn');
var langMenu = document.getElementById('lang-menu');
function closeLang(focusBtn) {{
  if (!langMenu || langMenu.hidden) return;
  langMenu.hidden = true;
  langBtn.setAttribute('aria-expanded', 'false');
  if (focusBtn) langBtn.focus();
}}
function openLang() {{
  langMenu.hidden = false;
  langBtn.setAttribute('aria-expanded', 'true');
}}
if (langBtn && langMenu) {{
  var langOptions = Array.prototype.slice.call(langMenu.querySelectorAll('.lang-option'));
  langBtn.addEventListener('click', function(ev) {{
    ev.stopPropagation();
    if (langMenu.hidden) openLang(); else closeLang(false);
  }});
  langBtn.addEventListener('keydown', function(ev) {{
    if (ev.key === 'ArrowDown' || ev.key === 'ArrowUp') {{
      ev.preventDefault();
      openLang();
      var target = ev.key === 'ArrowDown' ? langOptions[0] : langOptions[langOptions.length - 1];
      if (target) target.focus();
    }}
  }});
  langMenu.addEventListener('keydown', function(ev) {{
    var i = langOptions.indexOf(document.activeElement);
    if (ev.key === 'Escape') {{ ev.preventDefault(); closeLang(true); }}
    else if (ev.key === 'ArrowDown') {{ ev.preventDefault(); langOptions[(i + 1) % langOptions.length].focus(); }}
    else if (ev.key === 'ArrowUp') {{ ev.preventDefault(); langOptions[(i - 1 + langOptions.length) % langOptions.length].focus(); }}
    else if (ev.key === 'Home') {{ ev.preventDefault(); langOptions[0].focus(); }}
    else if (ev.key === 'End') {{ ev.preventDefault(); langOptions[langOptions.length - 1].focus(); }}
    else if (ev.key === 'Tab') {{ closeLang(false); }}
  }});
  document.addEventListener('click', function(ev) {{
    if (!langMenu.hidden && !ev.target.closest('#lang-select')) closeLang(false);
  }});
  document.addEventListener('keydown', function(ev) {{
    if (ev.key === 'Escape') closeLang(false);
  }});
}}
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
        page_icon = icon(page_icon),
        page_title = esc(page_title),
        page_sub = esc(page_sub),
        version = env!("CARGO_PKG_VERSION"),
        external_icon = icon("external"),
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
        r#"<form id="analyze-form" class="glass mx-auto max-w-[840px] p-(--card-pad) text-start" action="/analyze" method="get">
  <input type="hidden" name="lang" value="{code}">
  <label class="mb-3 block leading-normal font-bold" for="repo">{label}</label>
  <div class="flex items-stretch gap-3 max-xs:flex-col [&>input]:min-w-0 [&>input]:flex-1 [&>.btn]:flex-none max-xs:[&>.btn]:w-full">
    <input class="input" id="repo" name="repo" type="text" dir="ltr" placeholder="gofiber/fiber" value="{prefill}" required autocomplete="off" spellcheck="false">
    <button id="analyze-btn" class="btn btn-primary" type="submit"><span class="btn-icon">{search}</span>{analyze_btn}</button>
  </div>
  <div class="mt-4 flex flex-wrap items-center gap-2 text-[0.9375rem] text-muted">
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
            r#"<section class="glass mt-12 p-(--card-pad)"><h2 class="mb-6 text-[1.3125rem] font-extrabold">{}</h2><p class="text-muted">{}</p></section>"#,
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
                r#"<a class="font-mono break-words text-mint no-underline hover:underline" dir="ltr" href="/analyze?repo={}&lang={}">{}</a> <span class="{}">{}</span>"#,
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
            r#"<section class="glass mt-12 p-(--card-pad)"><h2 class="mb-6 text-[1.3125rem] font-extrabold">{title}</h2>
  <div class="grid grid-cols-4 gap-4 max-desk:grid-cols-2 max-xs:grid-cols-1">
    <div class="flex min-w-0 flex-col items-start gap-3 rounded-[20px] border border-line/60 bg-(--panel-inset) p-6 max-xs:flex-row max-xs:flex-wrap max-xs:items-center"><span class="tile">{pulse}</span><span class="flex min-h-[2.4rem] max-w-full items-center text-[2rem] leading-tight font-extrabold max-xs:min-h-0">{count}</span><span class="mt-auto text-sm leading-relaxed text-muted max-xs:mt-0 max-xs:w-full">{l1}</span></div>
    <div class="flex min-w-0 flex-col items-start gap-3 rounded-[20px] border border-line/60 bg-(--panel-inset) p-6 max-xs:flex-row max-xs:flex-wrap max-xs:items-center"><span class="tile">{activity}</span><span class="flex min-h-[2.4rem] max-w-full items-center text-[2rem] leading-tight font-extrabold max-xs:min-h-0">{avg}</span><span class="mt-auto text-sm leading-relaxed text-muted max-xs:mt-0 max-xs:w-full">{l2}</span></div>
    <div class="flex min-w-0 flex-col items-start gap-3 rounded-[20px] border border-line/60 bg-(--panel-inset) p-6 max-xs:flex-row max-xs:flex-wrap max-xs:items-center"><span class="tile">{trophy}</span><span class="flex min-h-[2.4rem] max-w-full items-center text-base leading-normal break-words max-xs:min-h-0">{top}</span><span class="mt-auto text-sm leading-relaxed text-muted max-xs:mt-0 max-xs:w-full">{l3}</span></div>
    <div class="flex min-w-0 flex-col items-start gap-3 rounded-[20px] border border-line/60 bg-(--panel-inset) p-6 max-xs:flex-row max-xs:flex-wrap max-xs:items-center"><span class="tile">{history_ic}</span><span class="flex min-h-[2.4rem] max-w-full items-center text-base leading-normal break-words max-xs:min-h-0" dir="ltr">{last}</span><span class="mt-auto text-sm leading-relaxed text-muted max-xs:mt-0 max-xs:w-full">{l4}</span></div>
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
                    r#"<a class="glass grid min-h-[72px] grid-cols-[minmax(0,1fr)_auto_auto] items-center gap-3 px-6 py-4 text-ink no-underline transition hover:border-accent max-xs:grid-cols-[minmax(0,1fr)_auto]" href="/analyze?repo={}&lang={}">
                      <span class="overflow-hidden font-mono font-bold text-ellipsis whitespace-nowrap" dir="ltr">{}</span>
                      <span class="text-sm whitespace-nowrap text-muted max-xs:hidden">{}</span>
                      <span class="text-[1.375rem] leading-none font-extrabold {}">{}</span>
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
            r#"<section class="mt-12"><h2 class="mb-4 text-h2 font-extrabold">{}</h2><div class="grid grid-cols-[repeat(auto-fill,minmax(min(320px,100%),1fr))] gap-4">{items}</div></section>"#,
            esc(t.recent_title)
        )
    };
    let body = format!(
        r#"<section class="px-0 pt-10 pb-2 text-center max-xs:pt-8">
  <div class="mx-auto mb-6 grid size-[88px] animate-pulse-glow place-items-center rounded-full border-[1.5px] border-accent/65 text-accent max-xs:mb-4 max-xs:size-[72px] [&_svg]:size-11 max-xs:[&_svg]:size-9">{pulse}</div>
  <h1 class="mx-auto max-w-[840px] text-hero font-extrabold text-balance">{before}<span class="text-accent [text-shadow:0_0_26px_color-mix(in_srgb,var(--teal)_55%,transparent)]">{accent}</span>{after}</h1>
  <p class="mx-auto mt-4 mb-8 max-w-[760px] text-[1.0625rem] text-balance text-muted">{hero_sub}</p>
  {error_html}
  {form}
</section>
{stats_html}
<section class="mt-12 grid grid-cols-3 gap-6 max-wide:grid-cols-[repeat(auto-fit,minmax(min(280px,100%),1fr))]">
  <div class="glass flex flex-col items-start p-(--card-pad)"><span class="tile">{a}</span><h3 class="mt-4 mb-2 text-h3">{how1_title}</h3><p class="text-muted">{how1_body}</p></div>
  <div class="glass flex flex-col items-start p-(--card-pad)"><span class="tile">{u}</span><h3 class="mt-4 mb-2 text-h3">{how2_title}</h3><p class="text-muted">{how2_body}</p></div>
  <div class="glass flex flex-col items-start p-(--card-pad)"><span class="tile">{tg}</span><h3 class="mt-4 mb-2 text-h3">{how3_title}</h3><p class="text-muted">{how3_body}</p></div>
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
        format!(r#"<span class="rounded-full border border-line px-3 py-1 text-[0.8125rem] leading-relaxed text-muted">{}</span>"#, esc(t.cached_note))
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
                r#"<article class="glass flex min-w-0 flex-col p-(--card-pad)">
                  <div class="flex min-h-14 items-center gap-3"><span class="tile">{icon}</span><h3 class="min-w-0 text-h3 break-words">{title}</h3><span class="ms-auto flex-none text-[1.625rem] leading-none font-extrabold {cls}">{score}</span></div>
                  <div class="bar"><span class="bar-fill {cls}" style="width:{score}%"></span></div>
                  <p class="text-[0.9375rem] break-words text-muted">{detail}</p>
                  <span class="mt-auto block pt-3 text-[0.8125rem] text-faint">{weight_label}</span>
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
        r#"<section class="mt-4 mb-6 flex flex-wrap items-center gap-x-4 gap-y-3">
  <a class="inline-flex min-h-11 items-center font-bold whitespace-nowrap text-mint no-underline hover:underline" href="/?lang={code}">{back}</a>
  {cached_note}
</section>
<section class="glass grid grid-cols-[256px_minmax(0,1fr)] items-center gap-10 px-(--card-pad) py-10 max-desk:grid-cols-1 max-desk:gap-8 max-desk:text-center">
  <div class="relative mx-auto size-[232px] max-xs:size-[208px]">
    <svg class="gauge" viewBox="0 0 200 200" role="img" aria-label="{gauge_aria}">
      <circle class="gauge-track" cx="100" cy="100" r="84"/>
      <circle class="gauge-value {cls}" cx="100" cy="100" r="84" stroke-dasharray="{filled:.1} {circ:.1}"/>
    </svg>
    <div class="absolute inset-0 flex flex-col items-center justify-center gap-1"><span class="text-[4.25rem] leading-none font-extrabold max-xs:text-6xl">{score}</span><span class="text-[0.9375rem] text-muted">{gauge_of}</span></div>
  </div>
  <div class="min-w-0 text-start max-desk:text-center">
    <span class="chip mb-3">{card_chip}</span>
    <h1 class="text-start text-[clamp(1.625rem,3.6vw,2.5rem)] leading-snug font-extrabold break-words [unicode-bidi:isolate] max-desk:text-center">{full_name}</h1>
    <p class="mt-2 text-[1.625rem] leading-snug font-extrabold {cls}">{verdict}</p>
    <p class="mt-1 max-w-[640px] text-muted max-desk:mx-auto">{verdict_detail}</p>
    <p class="mt-4 text-start break-words text-[#e7e9ff] max-desk:text-center">{description}</p>
    <div class="mt-4 flex flex-wrap gap-x-6 gap-y-2 text-muted max-desk:justify-center">
      <span class="inline-flex items-center gap-2 leading-normal [&_svg]:size-[18px] [&_svg]:flex-none [&_svg]:text-accent [&_bdi]:font-bold [&_bdi]:text-ink">{star} {stars} {stars_word}</span>
      <span class="inline-flex items-center gap-2 leading-normal [&_svg]:size-[18px] [&_svg]:flex-none [&_svg]:text-accent [&_bdi]:font-bold [&_bdi]:text-ink">{fork_icon} {forks} {forks_word}</span>
      <span class="inline-flex items-center gap-2 leading-normal [&_svg]:size-[18px] [&_svg]:flex-none [&_svg]:text-accent [&_bdi]:font-bold [&_bdi]:text-ink">{language_label}: <bdi>{language}</bdi></span>
      <span class="inline-flex items-center gap-2 leading-normal [&_svg]:size-[18px] [&_svg]:flex-none [&_svg]:text-accent [&_bdi]:font-bold [&_bdi]:text-ink">{license_label}: <bdi>{license}</bdi></span>
    </div>
    <div class="mt-4 flex flex-wrap gap-2 max-desk:justify-center">{topics}</div>
    <div class="mt-8 grid grid-cols-3 gap-3 max-desk:grid-cols-2 max-xs:grid-cols-1 [&>*]:flex [&>*]:min-w-0 [&_.btn]:flex-1 [&_.btn]:text-balance">
      <button type="button" class="btn btn-primary" data-copy="{share_attr}">{copy} {copy_share}</button>
      <a class="btn btn-ghost" href="{x_intent}" target="_blank" rel="noopener">{share_x}</a>
      <a class="btn btn-ghost" href="{html_url}" target="_blank" rel="noopener">{external} {source_github}</a>
      <form class="inline-flex min-w-0" action="/watchlist/add" method="post">
        <input type="hidden" name="repo" value="{full_name}">
        <input type="hidden" name="lang" value="{code}">
        <button type="submit" class="btn btn-ghost">{eye} {watch_add}</button>
      </form>
      <a class="btn btn-ghost" href="/export?repo={repo_enc}&format=json&lang={code}">{download} {export_json}</a>
      <a class="btn btn-ghost" href="/export?repo={repo_enc}&format=csv&lang={code}">{download} {export_csv}</a>
    </div>
  </div>
</section>
<section class="mt-6 grid grid-cols-3 gap-6 max-wide:grid-cols-2 max-tab:grid-cols-1">{subscores}</section>
<section class="mt-6 grid grid-cols-2 gap-6 max-shell:grid-cols-1">
  <article class="glass min-w-0 p-(--card-pad) [&_li_svg]:text-accent"><h2 class="mb-4 text-h2 font-extrabold">{strengths_title}</h2><ul class="flex list-none flex-col gap-3 [&_li]:flex [&_li]:min-w-0 [&_li]:items-start [&_li]:gap-3 [&_li]:text-[#e7e9ff] [&_li_svg]:mt-[5px] [&_li_svg]:size-5 [&_li_svg]:flex-none">{strengths}</ul></article>
  <article class="glass min-w-0 p-(--card-pad) [&_li_svg]:text-brand-orange"><h2 class="mb-4 text-h2 font-extrabold">{risks_title}</h2><ul class="flex list-none flex-col gap-3 [&_li]:flex [&_li]:min-w-0 [&_li]:items-start [&_li]:gap-3 [&_li]:text-[#e7e9ff] [&_li_svg]:mt-[5px] [&_li_svg]:size-5 [&_li_svg]:flex-none">{risks}</ul></article>
</section>
<section class="mt-12">{form}</section>
<p class="mx-auto mt-8 max-w-[860px] text-center text-sm text-balance text-faint">{method_note}</p>"#,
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
        r#"<section class="px-0 pt-10 pb-2 text-center max-xs:pt-8">
  <div class="mx-auto mb-6 grid size-[88px] animate-pulse-glow place-items-center rounded-full border-[1.5px] border-accent/65 text-accent max-xs:mb-4 max-xs:size-[72px] [&_svg]:size-11 max-xs:[&_svg]:size-9">{pulse}</div>
  <h1 class="mx-auto max-w-[840px] text-hero font-extrabold text-balance">{before}<span class="text-accent [text-shadow:0_0_26px_color-mix(in_srgb,var(--teal)_55%,transparent)]">{accent}</span>{after}</h1>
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
                    r#"<tr><th><span class="flex min-w-0 items-center gap-2 [&_.weight]:m-0 [&_.weight]:p-0 [&_.weight]:whitespace-nowrap"><span class="tile tile-sm">{}</span><span>{}</span><span class="mt-auto block pt-3 text-[0.8125rem] text-faint">{}%</span></span></th>{}{}<td class="cmp-diff">{}</td></tr>"#,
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
                    r#"<th class="cmp-repo"><a dir="ltr" href="/analyze?repo={}&lang={}">{}</a><span class="mt-1 block text-sm leading-normal {}">{}</span></th>"#,
                    url_encode(&x.repo.full_name),
                    code,
                    esc(&x.repo.full_name).replace("/", "/<wbr>"),
                    score_class(x.score),
                    esc(&x.verdict)
                )
            };
            format!(
                r#"<section class="glass mt-6 p-(--card-pad)">
  <p class="mb-6 flex items-center gap-3 text-lg leading-relaxed font-extrabold text-balance [&_svg]:size-[26px] [&_svg]:flex-none [&_svg]:text-accent">{trophy} {summary}</p>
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
        r#"<section class="mt-4 mb-8 flex items-start gap-4 max-tab:gap-3">
  <span class="tile">{compare_ic}</span>
  <div class="min-w-0"><h1 class="text-h1 font-extrabold">{title}</h1><p class="mt-1 max-w-[720px] text-muted">{sub}</p></div>
</section>
{error_html}
<form class="glass p-(--card-pad)" action="/compare" method="get">
  <input type="hidden" name="lang" value="{code}">
  <div class="mb-6 grid grid-cols-[minmax(0,1fr)_auto_minmax(0,1fr)] items-end gap-4 max-tab:grid-cols-1">
    <div class="field">
      <label for="repo-a">{a_label}</label>
      <input class="input" id="repo-a" name="a" type="text" dir="ltr" placeholder="gofiber/fiber" value="{a_input}" required autocomplete="off" spellcheck="false">
    </div>
    <span class="grid size-[52px] place-items-center rounded-full border-[1.5px] border-accent/60 font-extrabold text-accent shadow-[0_0_22px_color-mix(in_srgb,var(--teal)_30%,transparent)] max-tab:mx-auto" aria-hidden="true">VS</span>
    <div class="field">
      <label for="repo-b">{b_label}</label>
      <input class="input" id="repo-b" name="b" type="text" dir="ltr" placeholder="Zaneris/passenger" value="{b_input}" required autocomplete="off" spellcheck="false">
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
        format!(r#"<p class="p-(--card-pad) text-center text-muted">{}</p>"#, esc(v.watch_empty))
    } else {
        let cards: String = items
            .iter()
            .map(|w| {
                let score_html = match w.last_score {
                    Some(s) => format!(
                        r#"<span class="text-[2.125rem] leading-none font-extrabold {}">{}</span><span class="font-bold text-muted">{}</span>"#,
                        score_class(s),
                        s,
                        esc(verdict_for(s, lang).0)
                    ),
                    None => format!(r#"<span class="font-bold text-muted">{}</span>"#, esc(v.watch_never)),
                };
                let checked = w
                    .last_analyzed_at
                    .map(|ts| format!("{}: <span dir=\"ltr\">{}</span>", esc(v.watch_last_checked), fmt_date(ts)))
                    .unwrap_or_default();
                format!(
                    r#"<article class="glass flex min-w-0 flex-col gap-4 p-(--card-pad)">
  <div class="flex min-w-0 flex-col gap-1">
    <a class="font-mono leading-normal font-extrabold break-words text-white no-underline [unicode-bidi:isolate] hover:underline" dir="ltr" href="/analyze?repo={enc}&lang={code}">{repo}</a>
    <span class="min-h-[1.3rem] text-[0.8125rem] leading-relaxed text-faint">{checked}</span>
  </div>
  <div class="flex flex-wrap items-baseline gap-3 border-t border-line/45 pt-4"><span class="text-[0.8125rem] font-bold text-faint">{last_score_label}</span>{score_html}</div>
  <div class="mt-auto flex flex-wrap gap-2 [&>*]:flex [&>*]:flex-[1_1_140px] [&_.btn]:flex-1">
    <a class="btn btn-ghost btn-sm" href="/analyze?repo={enc}&lang={code}">{refresh} {reanalyze}</a>
    <form class="inline-flex min-w-0" action="/watchlist/remove" method="post">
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
        format!(r#"<section class="grid grid-cols-[repeat(auto-fill,minmax(min(320px,100%),1fr))] gap-6">{cards}</section>"#)
    };
    let body = format!(
        r#"<section class="mt-4 mb-8 flex items-start gap-4 max-tab:gap-3">
  <span class="tile">{eye}</span>
  <div class="min-w-0"><h1 class="text-h1 font-extrabold">{title}</h1><p class="mt-1 max-w-[720px] text-muted">{sub}</p></div>
</section>
{error_html}
<form class="glass mb-6 p-(--card-pad)" action="/watchlist/add" method="post">
  <input type="hidden" name="lang" value="{code}">
  <div class="field">
    <label for="watch-repo">{add_label}</label>
    <div class="flex items-stretch gap-3 max-xs:flex-col [&>input]:min-w-0 [&>input]:flex-1 [&>.btn]:flex-none max-xs:[&>.btn]:w-full">
      <input class="input" id="watch-repo" name="repo" type="text" dir="ltr" placeholder="gofiber/fiber" required autocomplete="off" spellcheck="false">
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
        format!(r#"<p class="p-(--card-pad) text-center text-muted">{}</p>"#, esc(v.history_empty))
    } else {
        let rows: String = items
            .iter()
            .map(|r| {
                format!(
                    r#"<tr>
  <td><a class="hist-repo" dir="ltr" href="/analyze?repo={enc}&lang={code}">{repo}</a></td>
  <td class="cmp-score {cls}">{score}</td>
  <td class="hist-col-verdict">{verdict}</td>
  <td class="hist-col-date whitespace-nowrap" dir="ltr">{date}</td>
  <td class="flex flex-wrap gap-2">
    <a class="btn btn-ghost btn-sm" href="/analyze?repo={enc}&lang={code}">{view}</a>
    <form class="inline-flex min-w-0" action="/history/delete" method="post">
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
            r#"<section class="glass px-4 py-3"><div class="table-scroll"><table class="hist-table">
  <thead><tr><th>{repo_h}</th><th>{score_h}</th><th class="hist-col-verdict">{verdict_h}</th><th class="hist-col-date whitespace-nowrap">{date_h}</th><th>{actions_h}</th></tr></thead>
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
        r#"<section class="mt-4 mb-8 flex items-start gap-4 max-tab:gap-3">
  <span class="tile">{history_ic}</span>
  <div class="min-w-0"><h1 class="text-h1 font-extrabold">{title}</h1><p class="mt-1 max-w-[720px] text-muted">{sub}</p></div>
</section>
<form class="glass mb-6 p-(--card-pad) [&_select]:w-auto [&_select]:flex-[0_1_240px] max-xs:[&_select]:w-full max-xs:[&_select]:flex-1" action="/history" method="get">
  <input type="hidden" name="lang" value="{code}">
  <div class="flex items-stretch gap-3 max-xs:flex-col [&>input]:min-w-0 [&>input]:flex-1 [&>.btn]:flex-none max-xs:[&>.btn]:w-full">
    <input class="input" name="q" type="search" dir="auto" placeholder="{search_ph}" value="{query}" autocomplete="off">
    <select class="input" name="sort" aria-label="sort">
      <option value="recent"{s_recent}>{sort_recent}</option>
      <option value="score_desc"{s_desc}>{sort_desc}</option>
      <option value="score_asc"{s_asc}>{sort_asc}</option>
      <option value="name"{s_name}>{sort_name}</option>
    </select>
    <button type="submit" class="btn btn-primary">{search} {apply}</button>
  </div>
</form>
{table_html}
<form class="mt-6 flex justify-end" action="/history/clear" method="post" data-confirm="{clear_confirm}">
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
        r#"<section class="mt-4 mb-8 flex items-start gap-4 max-tab:gap-3">
  <span class="tile">{sliders}</span>
  <div class="min-w-0"><h1 class="text-h1 font-extrabold">{title}</h1><p class="mt-1 max-w-[720px] text-muted">{sub}</p></div>
</section>
{saved_html}
{error_html}
<p class="glass mb-6 flex items-start gap-3 border-brand-orange/50 px-6 py-4 text-[#ffe9c9] [&_svg]:mt-[3px] [&_svg]:size-[22px] [&_svg]:flex-none [&_svg]:text-brand-orange">{alert_ic} {local_note}</p>
<form class="settings-form glass flex flex-col gap-6 p-(--card-pad)" action="/settings" method="post" enctype="multipart/form-data">
  <input type="hidden" name="lang" value="{code}">
  <fieldset>
    <legend>{type_ic} {identity_title}</legend>
    <div class="field">
      <label for="app-name">{app_name_label}</label>
      <input class="input" id="app-name" name="app_name" type="text" maxlength="60" value="{app_name}" required>
    </div>
    <div class="field">
      <label for="tagline">{tagline_label}</label>
      <input class="input" id="tagline" name="tagline" type="text" maxlength="120" value="{tagline}">
    </div>
  </fieldset>
  <fieldset>
    <legend>{palette} {colors_title}</legend>
    <div class="grid grid-cols-2 gap-6 max-tab:grid-cols-1">
      <div class="field">
        <label for="accent1">{accent1_label}</label>
        <div class="flex min-w-0 items-center gap-3 [&>input[type=text]]:min-w-0 [&>input[type=text]]:flex-1">
          <input id="accent1-picker" type="color" value="{accent1}">
          <input class="input" id="accent1" name="accent1" type="text" dir="ltr" value="{accent1}" pattern='#[0-9a-fA-F]{{6}}' required>
        </div>
      </div>
      <div class="field">
        <label for="accent2">{accent2_label}</label>
        <div class="flex min-w-0 items-center gap-3 [&>input[type=text]]:min-w-0 [&>input[type=text]]:flex-1">
          <input id="accent2-picker" type="color" value="{accent2}">
          <input class="input" id="accent2" name="accent2" type="text" dir="ltr" value="{accent2}" pattern='#[0-9a-fA-F]{{6}}' required>
        </div>
      </div>
    </div>
  </fieldset>
  <fieldset>
    <legend>{image_ic} {logo_title}</legend>
    <p class="text-muted">{logo_current}</p>
    <div class="field">
      <label for="logo-file">{logo_label}</label>
      <input id="logo-file" name="logo" type="file" accept="image/png,image/jpeg,image/webp,image/svg+xml">
      <span class="hint">{logo_hint}</span>
    </div>
  </fieldset>
  <div class="glass flex flex-wrap items-center gap-4 p-6">
    <span class="w-full text-[0.8125rem] font-bold text-faint">{preview_label}</span>
    <img id="logo-preview" class="brand-logo" src="{logo_src}" alt="">
    <span id="name-preview" class="brand-name">{app_name}</span>
    <span class="chip">{tagline}</span>
    <button type="button" class="btn btn-primary btn-sm">{pulse} {analyze_btn}</button>
  </div>
  <button type="submit" class="btn btn-primary">{check} {save}</button>
</form>
<div class="glass mt-6 flex flex-wrap gap-3 p-6 [&>*]:flex [&>*]:flex-[1_1_240px] [&_.btn]:flex-1">
  <form class="inline-flex min-w-0" action="/settings/logo/reset" method="post">
    <input type="hidden" name="lang" value="{code}">
    <button type="submit" class="btn btn-ghost">{refresh} {reset_logo}</button>
  </form>
  <form class="inline-flex min-w-0" action="/settings/reset" method="post">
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
                r#"<article class="glass flex min-w-0 flex-col p-(--card-pad)">
  <div class="flex min-h-14 items-center gap-3"><span class="tile">{}</span><h3>{}</h3><span class="ms-auto flex-none text-[1.625rem] leading-none font-extrabold s-good">{}%</span></div>
  <div class="bar"><span class="bar-fill" style="width:{}%"></span></div>
  <p class="text-[0.9375rem] break-words text-muted">{}</p>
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
        r#"<section class="mt-4 mb-8 flex items-start gap-4 max-tab:gap-3">
  <span class="tile">{book}</span>
  <div class="min-w-0"><h1 class="text-h1 font-extrabold">{title}</h1><p class="mt-1 max-w-[720px] text-muted">{sub}</p></div>
</section>
<h2 class="mt-10 mb-4 text-h2 font-extrabold">{weights_title}</h2>
<section class="mt-6 grid grid-cols-3 gap-6 max-wide:grid-cols-2 max-tab:grid-cols-1">{cards}</section>
<section class="mt-6 grid grid-cols-2 gap-6 max-shell:grid-cols-1">
  <article class="glass min-w-0 p-(--card-pad)"><h2 class="mb-4 text-h2 font-extrabold">{bands_title}</h2><ul class="flex list-none flex-col gap-3 [&_li]:flex [&_li]:min-w-0 [&_li]:items-start [&_li]:gap-3 [&_li]:text-[#e7e9ff] [&_li_svg]:mt-[5px] [&_li_svg]:size-5 [&_li_svg]:flex-none [&_li_svg]:text-accent">
    <li>{check} <span class="s-great">{band_great}</span></li>
    <li>{check} <span class="s-good">{band_good}</span></li>
    <li>{check} <span class="s-warn">{band_warn}</span></li>
    <li>{check} <span class="s-bad">{band_bad}</span></li>
  </ul></article>
  <article class="glass min-w-0 p-(--card-pad)"><h2 class="mb-4 text-h2 font-extrabold">{limits_title}</h2><p class="text-muted">{limits_body}</p>
  <p class="mt-4 text-start text-sm text-faint">{method_note}</p></article>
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
        r#"<section class="mt-4 mb-8 flex items-start gap-4 max-tab:gap-3">
  <span class="tile">{code_ic}</span>
  <div class="min-w-0"><h1 class="text-h1 font-extrabold">{title}</h1><p class="mt-1 max-w-[720px] text-muted">{sub}</p></div>
</section>
<section class="glass px-4 py-3"><div class="table-scroll"><table class="hist-table api-table">
  <thead><tr><th>{endpoints}</th><th>{params}</th></tr></thead>
  <tbody>
    <tr>
      <td><code dir="ltr">GET /api/analyze?repo=owner/repo&amp;lang={code}</code><p class="text-muted">{analyze_desc}</p></td>
      <td><code dir="ltr">repo</code> — {repo_param}<br><code dir="ltr">lang</code> — {lang_param}</td>
    </tr>
    <tr>
      <td><code dir="ltr">GET /export?repo=owner/repo&amp;format=json|csv&amp;lang={code}</code><p class="text-muted">{export_desc}</p></td>
      <td><code dir="ltr">repo</code> — {repo_param}<br><code dir="ltr">format</code> — {format_param}<br><code dir="ltr">lang</code> — {lang_param}</td>
    </tr>
    <tr>
      <td><code dir="ltr">GET /healthz</code><p class="text-muted">{health_desc}</p></td>
      <td>—</td>
    </tr>
  </tbody>
</table></div></section>
<h2 class="mt-10 mb-4 text-h2 font-extrabold">{example_title}</h2>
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

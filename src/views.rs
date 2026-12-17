use crate::i18n::{fill, verdict_for, Lang};
use crate::models::{Analysis, RecentItem};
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

fn layout(lang: Lang, title: &str, body: &str, current_path: &str) -> String {
    let t = lang.texts();
    // نصوص JS تُحقن عبر سمات بيانات لتجنب كسر القالب
    format!(
        r#"<!DOCTYPE html>
<html lang="{html_lang}" dir="{dir}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title} — {site_name}</title>
<meta name="description" content="{meta_description}">
<style>{CSS}</style>
</head>
<body data-copied="{copied}" data-analyzing="{analyzing}">
<div class="bg-glow bg-glow-a"></div><div class="bg-glow bg-glow-b"></div>
<header class="topbar" dir="ltr">
  <a class="logo" href="/?lang={code}"><img src="/assets/logo.png" alt="MOOKA · Web Developer"></a>
  <div class="topbar-side">
    {switcher}
    <span class="chip">{chip}</span>
  </div>
</header>
<main class="wrap">
{body}
</main>
<footer class="footer" dir="ltr">
  <span><i class="dot d1"></i><i class="dot d2"></i><i class="dot d3"></i><i class="dot d4"></i> MOOKA · Web Developer</span>
  <span>RepoPulse · Open Source Pulse</span>
</footer>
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
</script>
</body>
</html>"#,
        html_lang = lang.html_lang(),
        dir = lang.dir(),
        code = lang.code(),
        title = esc(title),
        site_name = esc(t.site_name),
        meta_description = esc(t.meta_description),
        copied = esc(t.copied),
        analyzing = esc(t.analyzing_btn),
        switcher = lang_switcher(lang, current_path),
        chip = esc(t.chip),
    )
}

fn search_form(lang: Lang, prefill: &str) -> String {
    let t = lang.texts();
    format!(
        r#"<form id="analyze-form" class="search glass" action="/analyze" method="get">
  <input type="hidden" name="lang" value="{code}">
  <label class="search-label" for="repo">{label}</label>
  <div class="search-row">
    <input id="repo" name="repo" type="text" dir="ltr" placeholder="gofiber/fiber" value="{prefill}" required autocomplete="off" spellcheck="false">
    <button id="analyze-btn" type="submit"><span class="btn-icon">{search}</span>{analyze_btn}</button>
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

pub fn home(lang: Lang, recent: &[RecentItem], error: Option<&str>) -> String {
    let t = lang.texts();
    let error_html = error
        .map(|e| format!(r#"<div class="alert glass" role="alert">{}{}</div>"#, icon("alert"), esc(e)))
        .unwrap_or_default();
    let recent_html = if recent.is_empty() {
        String::new()
    } else {
        let items: String = recent
            .iter()
            .map(|r| {
                // الحكم يُعاد حسابه بلغة الواجهة الحالية من الدرجة المحفوظة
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
    layout(lang, t.home_title, &body, "/?")
}

fn score_class(score: u8) -> &'static str {
    match score {
        80..=100 => "s-great",
        60..=79 => "s-good",
        40..=59 => "s-warn",
        _ => "s-bad",
    }
}

pub fn result(lang: Lang, a: &Analysis) -> String {
    let t = lang.texts();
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
    <h1 class="repo-name" dir="ltr">{full_name}</h1>
    <p class="verdict {cls}">{verdict}</p>
    <p class="verdict-detail">{verdict_detail}</p>
    <p class="repo-desc" dir="auto">{description}</p>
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
        strengths_title = esc(t.strengths_title),
        risks_title = esc(t.risks_title),
        form = search_form(lang, &repo.full_name),
        method_note = esc(t.method_note),
    );
    let title = fill(t.result_title_tpl, &[("repo", &repo.full_name)]);
    let current = format!("/analyze?repo={}&", url_encode(&repo.full_name));
    layout(lang, &title, &body, &current)
}

pub fn error_page(lang: Lang, message: &str) -> String {
    home(lang, &[], Some(message))
}

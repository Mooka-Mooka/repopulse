//! منطق درجات «نبض المشروع».
//! الدرجات تقديرية ومبنية فقط على بيانات GitHub العامة، بقواعد واضحة ومعلنة في README.

use crate::i18n::{fill, verdict_for as verdict_i18n, Lang};
use crate::models::{Analysis, Contributor, Release, RepoMeta, SubScore};
use chrono::DateTime;

/// تحليل مدخل المستخدم: رابط GitHub كامل أو `owner/repo`.
/// يعيد (owner, repo) أو رسالة خطأ بلغة الواجهة.
pub fn parse_repo_input(input: &str, lang: Lang) -> Result<(String, String), String> {
    let t = lang.texts();
    let raw = input.trim();
    if raw.is_empty() {
        return Err(t.parse_empty.to_string());
    }
    let mut s = raw
        .trim_end_matches('/')
        .trim_end_matches(".git")
        .to_string();
    for prefix in [
        "https://github.com/",
        "http://github.com/",
        "https://www.github.com/",
        "http://www.github.com/",
        "github.com/",
        "www.github.com/",
        "git@github.com:",
        "ssh://git@github.com/",
    ] {
        if let Some(rest) = s.to_lowercase().strip_prefix(prefix) {
            // نأخذ من النص الأصلي بنفس الطول للحفاظ على حالة الأحرف
            s = s[s.len() - rest.len()..].to_string();
            break;
        }
    }
    // إزالة أي مسار إضافي مثل /issues أو /tree/main وباراميترات الاستعلام
    let s = s.split(['?', '#']).next().unwrap_or("").to_string();
    let parts: Vec<&str> = s.split('/').filter(|p| !p.is_empty()).collect();
    if parts.len() < 2 {
        return Err(t.parse_bad_format.to_string());
    }
    let owner = parts[0].trim();
    let repo = parts[1].trim().trim_end_matches(".git");
    let valid = |v: &str| {
        !v.is_empty()
            && v.len() <= 100
            && v.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
            && !v.starts_with('.')
            && !v.contains("..")
    };
    if !valid(owner) || !valid(repo) {
        return Err(t.parse_bad_chars.to_string());
    }
    Ok((owner.to_string(), repo.to_string()))
}

fn days_since(iso: &Option<String>, now_epoch: i64) -> Option<f64> {
    let iso = iso.as_ref()?;
    let dt = DateTime::parse_from_rfc3339(iso).ok()?;
    Some(((now_epoch - dt.timestamp()) as f64 / 86_400.0).max(0.0))
}

fn clamp100(v: f64) -> u8 {
    v.round().clamp(0.0, 100.0) as u8
}

pub fn verdict_for(score: u8, lang: Lang) -> (&'static str, &'static str) {
    verdict_i18n(score, lang)
}

fn activity_score(repo: &RepoMeta, now: i64, lang: Lang) -> (u8, String) {
    let t = lang.texts();
    if repo.archived {
        return (5, t.activity_archived.into());
    }
    match days_since(&repo.pushed_at, now) {
        Some(d) => {
            let score = if d <= 1.0 {
                100
            } else if d <= 7.0 {
                95
            } else if d <= 30.0 {
                85
            } else if d <= 90.0 {
                70
            } else if d <= 180.0 {
                50
            } else if d <= 365.0 {
                30
            } else {
                12
            };
            let when = if d < 1.0 {
                t.activity_today.to_string()
            } else if d < 2.0 {
                t.activity_yesterday.to_string()
            } else {
                fill(t.activity_days_ago_tpl, &[("days", &(d.round() as i64).to_string())])
            };
            (score, fill(t.activity_last_push_tpl, &[("when", &when)]))
        }
        None => (40, t.activity_no_date.into()),
    }
}

fn community_score(repo: &RepoMeta, lang: Lang) -> (u8, String) {
    let t = lang.texts();
    // مقياس لوغاريتمي: الفرق بين 10 و100 نجمة أهم من الفرق بين 10000 و10090
    let stars = ((repo.stargazers_count as f64 + 1.0).log10() / 5.0).min(1.0) * 70.0;
    let forks = ((repo.forks_count as f64 + 1.0).log10() / 4.0).min(1.0) * 20.0;
    let watchers = ((repo.subscribers_count as f64 + 1.0).log10() / 3.5).min(1.0) * 10.0;
    (
        clamp100(stars + forks + watchers),
        fill(
            t.community_tpl,
            &[
                ("stars", &fmt_num(repo.stargazers_count)),
                ("forks", &fmt_num(repo.forks_count)),
                ("watchers", &fmt_num(repo.subscribers_count)),
            ],
        ),
    )
}

fn maintenance_score(repo: &RepoMeta, lang: Lang) -> (u8, String) {
    let t = lang.texts();
    if repo.archived {
        return (10, t.maintenance_archived.into());
    }
    // عدد المشاكل المفتوحة في GitHub يشمل Pull Requests أيضًا.
    let ratio = repo.open_issues_count as f64 / (repo.stargazers_count as f64 + 50.0);
    let score = clamp100(100.0 - ratio * 220.0);
    (
        score,
        fill(
            t.maintenance_tpl,
            &[
                ("issues", &fmt_num(repo.open_issues_count)),
                ("stars", &fmt_num(repo.stargazers_count)),
            ],
        ),
    )
}

fn bus_factor(contributors: &[Contributor], lang: Lang) -> (u8, String, Option<String>, Option<f64>) {
    let t = lang.texts();
    let total: u64 = contributors.iter().map(|c| c.contributions).sum();
    if total == 0 || contributors.is_empty() {
        return (
            50,
            t.bus_no_data.into(),
            None,
            None,
        );
    }
    let top = contributors
        .iter()
        .max_by_key(|c| c.contributions)
        .expect("non-empty");
    let share = top.contributions as f64 / total as f64;
    let score = if share <= 0.20 {
        100
    } else if share <= 0.35 {
        85
    } else if share <= 0.50 {
        65
    } else if share <= 0.70 {
        40
    } else if share <= 0.90 {
        20
    } else {
        8
    };
    let name = top.login.clone().unwrap_or_else(|| t.bus_contributor_fallback.into());
    (
        score,
        fill(
            t.bus_tpl,
            &[
                ("name", &name),
                ("share", &format!("{:.0}", share * 100.0)),
                ("count", &contributors.len().to_string()),
            ],
        ),
        Some(name),
        Some(share),
    )
}

fn releases_score(releases: &[Release], now: i64, lang: Lang) -> (u8, String, Option<String>) {
    let t = lang.texts();
    let published: Vec<&Release> = releases.iter().filter(|r| !r.draft).collect();
    if published.is_empty() {
        return (
            15,
            t.releases_none.into(),
            None,
        );
    }
    let count_part = (published.len() as f64).min(20.0) / 20.0 * 45.0;
    let latest = published
        .iter()
        .filter_map(|r| r.published_at.clone())
        .max();
    let recency = match days_since(&latest, now) {
        Some(d) if d <= 30.0 => 55.0,
        Some(d) if d <= 90.0 => 45.0,
        Some(d) if d <= 180.0 => 35.0,
        Some(d) if d <= 365.0 => 22.0,
        Some(_) => 10.0,
        None => 15.0,
    };
    let tag = published
        .first()
        .and_then(|r| r.tag_name.clone().or_else(|| r.name.clone()));
    (
        clamp100(count_part + recency),
        fill(
            t.releases_tpl,
            &[
                ("count", &published.len().to_string()),
                ("tag", &tag.clone().unwrap_or_else(|| t.releases_no_tag.into())),
            ],
        ),
        tag,
    )
}

fn docs_score(repo: &RepoMeta, lang: Lang) -> (u8, String) {
    let t = lang.texts();
    let mut score = 0.0;
    let mut notes = Vec::new();
    match &repo.license {
        Some(l) => {
            score += 35.0;
            notes.push(fill(
                t.docs_license_tpl,
                &[(
                    "license",
                    &l.spdx_id
                        .clone()
                        .or_else(|| l.name.clone())
                        .unwrap_or_else(|| t.docs_license_mentioned.into()),
                )],
            ));
        }
        None => notes.push(t.docs_no_license.into()),
    }
    if repo
        .description
        .as_deref()
        .map(|d| d.trim().len() >= 20)
        .unwrap_or(false)
    {
        score += 20.0;
        notes.push(t.docs_clear_description.into());
    }
    score += (repo.topics.len().min(5) as f64) * 4.0;
    if !repo.topics.is_empty() {
        notes.push(fill(t.docs_topics_tpl, &[("count", &repo.topics.len().to_string())]));
    }
    if repo
        .homepage
        .as_deref()
        .map(|h| !h.trim().is_empty())
        .unwrap_or(false)
    {
        score += 15.0;
        notes.push(t.docs_homepage.into());
    }
    if repo.language.is_some() {
        score += 10.0;
    }
    (clamp100(score), notes.join(t.docs_joiner) + t.docs_period)
}

pub fn fmt_num(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

pub fn analyze(
    repo: RepoMeta,
    contributors: &[Contributor],
    releases: &[Release],
    now_epoch: i64,
    lang: Lang,
) -> Analysis {
    let t = lang.texts();
    let (activity, activity_detail) = activity_score(&repo, now_epoch, lang);
    let (community, community_detail) = community_score(&repo, lang);
    let (maintenance, maintenance_detail) = maintenance_score(&repo, lang);
    let (bus, bus_detail, top_name, top_share) = bus_factor(contributors, lang);
    let (releases_s, releases_detail, latest_release) = releases_score(releases, now_epoch, lang);
    let (docs, docs_detail) = docs_score(&repo, lang);

    let subscores = vec![
        SubScore { key: "activity".into(), title: t.sub_activity.into(), score: activity, weight: 25, detail: activity_detail },
        SubScore { key: "community".into(), title: t.sub_community.into(), score: community, weight: 20, detail: community_detail },
        SubScore { key: "maintenance".into(), title: t.sub_maintenance.into(), score: maintenance, weight: 15, detail: maintenance_detail },
        SubScore { key: "bus".into(), title: t.sub_bus.into(), score: bus, weight: 15, detail: bus_detail },
        SubScore { key: "releases".into(), title: t.sub_releases.into(), score: releases_s, weight: 15, detail: releases_detail },
        SubScore { key: "docs".into(), title: t.sub_docs.into(), score: docs, weight: 10, detail: docs_detail },
    ];

    let weighted: f64 = subscores
        .iter()
        .map(|s| s.score as f64 * s.weight as f64)
        .sum::<f64>()
        / 100.0;
    let mut score = clamp100(weighted);
    if repo.archived {
        score = score.min(25);
    }
    let (verdict, verdict_detail) = verdict_for(score, lang);

    // نقاط قوة ومخاطر مولّدة من البيانات الفعلية
    let mut strengths = Vec::new();
    let mut risks = Vec::new();
    if activity >= 85 {
        strengths.push(t.strength_activity.into());
    }
    if community >= 75 {
        strengths.push(fill(
            t.strength_community_tpl,
            &[("stars", &fmt_num(repo.stargazers_count))],
        ));
    }
    if bus >= 85 {
        strengths.push(t.strength_bus.into());
    }
    if releases_s >= 75 {
        strengths.push(t.strength_releases.into());
    }
    if docs >= 80 {
        strengths.push(t.strength_docs.into());
    }
    if maintenance >= 85 {
        strengths.push(t.strength_maintenance.into());
    }

    if repo.archived {
        risks.push(t.risk_archived.into());
    }
    if activity <= 30 && !repo.archived {
        risks.push(t.risk_stale.into());
    }
    if let Some(share) = top_share {
        if share > 0.5 {
            risks.push(fill(
                t.risk_bus_tpl,
                &[("share", &format!("{:.0}", share * 100.0))],
            ));
        }
    }
    if maintenance <= 45 {
        risks.push(fill(
            t.risk_maintenance_tpl,
            &[("issues", &fmt_num(repo.open_issues_count))],
        ));
    }
    if repo.license.is_none() {
        risks.push(t.risk_no_license.into());
    }
    if releases_s <= 30 {
        risks.push(t.risk_releases.into());
    }
    if community <= 35 {
        risks.push(t.risk_community.into());
    }
    if strengths.is_empty() {
        strengths.push(t.no_strengths.into());
    }
    if risks.is_empty() {
        risks.push(t.no_risks.into());
    }

    let language_part = repo
        .language
        .as_ref()
        .map(|l| fill(t.share_language_tpl, &[("language", l)]))
        .unwrap_or_default();
    let share_text = fill(
        t.share_tpl,
        &[
            ("repo", &repo.full_name),
            ("score", &score.to_string()),
            ("verdict", verdict),
            ("stars", &fmt_num(repo.stargazers_count)),
            ("language_part", &language_part),
        ],
    );

    Analysis {
        releases_count: releases.iter().filter(|r| !r.draft).count(),
        contributors_sampled: contributors.len(),
        top_contributor: top_name,
        top_contributor_share: top_share,
        latest_release,
        repo,
        score,
        verdict: verdict.to_string(),
        verdict_detail: verdict_detail.to_string(),
        subscores,
        strengths,
        risks,
        share_text,
        analyzed_at: now_epoch,
        cached: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{License, Owner};

    #[test]
    fn parses_owner_repo() {
        assert_eq!(
            parse_repo_input("gofiber/fiber", Lang::Ar).unwrap(),
            ("gofiber".into(), "fiber".into())
        );
    }

    #[test]
    fn parses_full_url_and_extra_paths() {
        assert_eq!(
            parse_repo_input("https://github.com/Zaneris/passenger", Lang::Ar).unwrap(),
            ("Zaneris".into(), "passenger".into())
        );
        assert_eq!(
            parse_repo_input("https://github.com/gofiber/fiber/issues/12", Lang::Ar).unwrap(),
            ("gofiber".into(), "fiber".into())
        );
        assert_eq!(
            parse_repo_input("git@github.com:gofiber/fiber.git", Lang::Ar).unwrap(),
            ("gofiber".into(), "fiber".into())
        );
    }

    #[test]
    fn rejects_invalid_input() {
        assert!(parse_repo_input("", Lang::Ar).is_err());
        assert!(parse_repo_input("justone", Lang::Ar).is_err());
        assert!(parse_repo_input("bad owner/repo", Lang::Ar).is_err());
        assert!(parse_repo_input("../etc", Lang::Ar).is_err());
    }

    fn sample_repo() -> RepoMeta {
        RepoMeta {
            full_name: "acme/widget".into(),
            html_url: "https://github.com/acme/widget".into(),
            description: Some("A very useful widget library for everyone".into()),
            homepage: Some("https://example.com".into()),
            language: Some("Rust".into()),
            stargazers_count: 20_000,
            forks_count: 1_500,
            subscribers_count: 300,
            open_issues_count: 40,
            pushed_at: Some("2026-12-16T10:00:00Z".into()),
            updated_at: None,
            created_at: None,
            archived: false,
            fork: false,
            license: Some(License {
                name: Some("MIT License".into()),
                spdx_id: Some("MIT".into()),
            }),
            topics: vec!["rust".into(), "web".into()],
            owner: Owner { login: "acme".into(), avatar_url: None },
        }
    }

    #[test]
    fn healthy_repo_scores_high() {
        let now = DateTime::parse_from_rfc3339("2026-12-17T10:00:00Z")
            .unwrap()
            .timestamp();
        let contributors: Vec<Contributor> = (0..10)
            .map(|i| Contributor { login: Some(format!("dev{i}")), contributions: 100 })
            .collect();
        let releases: Vec<Release> = (0..10)
            .map(|i| Release {
                tag_name: Some(format!("v1.{i}.0")),
                name: None,
                published_at: Some("2026-12-01T10:00:00Z".into()),
                draft: false,
                prerelease: false,
            })
            .collect();
        let a = analyze(sample_repo(), &contributors, &releases, now, Lang::Ar);
        assert!(a.score >= 80, "score was {}", a.score);
        assert_eq!(a.verdict, "نابض بقوة");
        assert_eq!(a.subscores.len(), 6);
    }

    #[test]
    fn archived_repo_scores_low() {
        let now = DateTime::parse_from_rfc3339("2026-12-17T10:00:00Z")
            .unwrap()
            .timestamp();
        let mut repo = sample_repo();
        repo.archived = true;
        let a = analyze(repo, &[], &[], now, Lang::Ar);
        assert!(a.score <= 25);
        assert_eq!(a.verdict, "يحتضر");
        assert!(a.risks.iter().any(|r| r.contains("مؤرشف")));
    }

    #[test]
    fn single_contributor_is_bus_risk() {
        let now = DateTime::parse_from_rfc3339("2026-12-17T10:00:00Z")
            .unwrap()
            .timestamp();
        let contributors = vec![Contributor {
            login: Some("solo".into()),
            contributions: 500,
        }];
        let a = analyze(sample_repo(), &contributors, &[], now, Lang::Ar);
        let bus = a.subscores.iter().find(|s| s.key == "bus").unwrap();
        assert!(bus.score <= 20);
        assert!(a.risks.iter().any(|r| r.contains("عامل حافلة")));
    }

    #[test]
    fn verdict_bands() {
        assert_eq!(verdict_for(90, Lang::Ar).0, "نابض بقوة");
        assert_eq!(verdict_for(70, Lang::Ar).0, "حي");
        assert_eq!(verdict_for(50, Lang::Ar).0, "يتباطأ");
        assert_eq!(verdict_for(10, Lang::Ar).0, "يحتضر");
    }

    #[test]
    fn analysis_texts_follow_language() {
        let now = DateTime::parse_from_rfc3339("2026-12-17T10:00:00Z")
            .unwrap()
            .timestamp();
        let contributors: Vec<Contributor> = (0..10)
            .map(|i| Contributor { login: Some(format!("dev{i}")), contributions: 100 })
            .collect();
        let en = analyze(sample_repo(), &contributors, &[], now, Lang::En);
        assert_eq!(en.verdict, "Pulsing strong");
        assert_eq!(en.subscores[0].title, "Activity");
        assert!(en.share_text.contains("Pulse of acme/widget"));
        let ko = analyze(sample_repo(), &contributors, &[], now, Lang::Ko);
        assert_eq!(ko.subscores[3].title, "버스 팩터");
        assert!(parse_repo_input("justone", Lang::Zh).unwrap_err().contains("格式无效"));
    }

    #[test]
    fn formats_numbers() {
        assert_eq!(fmt_num(40746), "40,746");
        assert_eq!(fmt_num(999), "999");
        assert_eq!(fmt_num(1000000), "1,000,000");
    }
}

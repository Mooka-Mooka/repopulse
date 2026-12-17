use crate::models::{Analysis, RecentItem, Settings, Stats, WatchItem};
use rusqlite::{params, Connection};
use std::sync::Mutex;

pub struct Db(pub Mutex<Connection>);

impl Db {
    pub fn open(path: &str) -> anyhow::Result<Self> {
        let conn = Connection::open(path)?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS analyses (
                repo TEXT PRIMARY KEY,
                score INTEGER NOT NULL,
                verdict TEXT NOT NULL,
                payload TEXT NOT NULL,
                analyzed_at INTEGER NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_analyses_time ON analyses(analyzed_at DESC);
            CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS custom_logo (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                mime TEXT NOT NULL,
                data BLOB NOT NULL,
                updated_at INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS watchlist (
                repo TEXT PRIMARY KEY,
                added_at INTEGER NOT NULL,
                last_score INTEGER,
                last_analyzed_at INTEGER
            );",
        )?;
        Ok(Self(Mutex::new(conn)))
    }

    /// تحليل محفوظ ما زال طازجًا ضمن مدة التخزين المؤقت.
    pub fn get_fresh(&self, repo_key: &str, ttl_secs: i64, now: i64) -> Option<Analysis> {
        let conn = self.0.lock().ok()?;
        let payload: Option<String> = conn
            .query_row(
                "SELECT payload FROM analyses WHERE lower(repo) = ?1 AND analyzed_at >= ?2",
                params![repo_key, now - ttl_secs],
                |row| row.get(0),
            )
            .ok();
        let mut analysis: Analysis = serde_json::from_str(&payload?).ok()?;
        analysis.cached = true;
        Some(analysis)
    }

    /// الحفظ بمفتاح يشمل اللغة (owner/repo|lang) لأن النصوص المترجمة داخل الحمولة.
    pub fn save(&self, key: &str, analysis: &Analysis) {
        if let Ok(conn) = self.0.lock() {
            if let Ok(payload) = serde_json::to_string(analysis) {
                let _ = conn.execute(
                    "INSERT INTO analyses (repo, score, verdict, payload, analyzed_at)
                     VALUES (?1, ?2, ?3, ?4, ?5)
                     ON CONFLICT(repo) DO UPDATE SET
                        score = excluded.score,
                        verdict = excluded.verdict,
                        payload = excluded.payload,
                        analyzed_at = excluded.analyzed_at",
                    params![
                        key,
                        analysis.score,
                        analysis.verdict,
                        payload,
                        analysis.analyzed_at
                    ],
                );
            }
        }
    }

    pub fn recent(&self, limit: usize) -> Vec<RecentItem> {
        let Ok(conn) = self.0.lock() else {
            return Vec::new();
        };
        let Ok(mut stmt) = conn.prepare(
            "SELECT repo, score, verdict, analyzed_at FROM analyses
             ORDER BY analyzed_at DESC LIMIT ?1",
        ) else {
            return Vec::new();
        };
        let rows = stmt.query_map(params![(limit * 4) as i64], |row| {
            Ok(RecentItem {
                repo: row.get(0)?,
                score: row.get::<_, i64>(1)? as u8,
                verdict: row.get(2)?,
                analyzed_at: row.get(3)?,
            })
        });
        match rows {
            Ok(iter) => {
                // إزالة لاحقة اللغة من المفتاح وإلغاء تكرار نفس المستودع بلغات مختلفة
                let mut seen = std::collections::HashSet::new();
                iter.filter_map(|r| r.ok())
                    .filter_map(|mut item| {
                        item.repo = item
                            .repo
                            .rsplit_once('|')
                            .map(|(repo, _)| repo.to_string())
                            .unwrap_or(item.repo);
                        seen.insert(item.repo.to_lowercase()).then_some(item)
                    })
                    .take(limit)
                    .collect()
            }
            Err(_) => Vec::new(),
        }
    }
}

/// إزالة لاحقة اللغة `|lang` من مفتاح التحليل.
fn strip_lang(key: &str) -> String {
    key.rsplit_once('|')
        .map(|(repo, _)| repo.to_string())
        .unwrap_or_else(|| key.to_string())
}

impl Db {
    // ---------- إعدادات الهوية ----------
    pub fn settings(&self) -> Settings {
        let mut out = Settings::default();
        if let Ok(conn) = self.0.lock() {
            let get = |k: &str| -> Option<String> {
                conn.query_row("SELECT value FROM settings WHERE key = ?1", params![k], |r| {
                    r.get(0)
                })
                .ok()
            };
            if let Some(v) = get("app_name") {
                out.app_name = v;
            }
            if let Some(v) = get("tagline") {
                out.tagline = v;
            }
            if let Some(v) = get("accent1") {
                out.accent1 = v;
            }
            if let Some(v) = get("accent2") {
                out.accent2 = v;
            }
            out.has_custom_logo = conn
                .query_row("SELECT COUNT(*) FROM custom_logo WHERE id = 1", [], |r| {
                    r.get::<_, i64>(0)
                })
                .map(|c| c > 0)
                .unwrap_or(false);
        }
        out
    }

    pub fn save_settings(&self, s: &Settings) {
        if let Ok(conn) = self.0.lock() {
            for (k, v) in [
                ("app_name", &s.app_name),
                ("tagline", &s.tagline),
                ("accent1", &s.accent1),
                ("accent2", &s.accent2),
            ] {
                let _ = conn.execute(
                    "INSERT INTO settings (key, value) VALUES (?1, ?2)
                     ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                    params![k, v],
                );
            }
        }
    }

    /// إعادة الهوية الافتراضية كاملة بما فيها الشعار.
    pub fn reset_settings(&self) {
        if let Ok(conn) = self.0.lock() {
            let _ = conn.execute("DELETE FROM settings", []);
            let _ = conn.execute("DELETE FROM custom_logo", []);
        }
    }

    pub fn save_logo(&self, mime: &str, data: &[u8], now: i64) {
        if let Ok(conn) = self.0.lock() {
            let _ = conn.execute(
                "INSERT INTO custom_logo (id, mime, data, updated_at) VALUES (1, ?1, ?2, ?3)
                 ON CONFLICT(id) DO UPDATE SET mime = excluded.mime, data = excluded.data,
                    updated_at = excluded.updated_at",
                params![mime, data, now],
            );
        }
    }

    pub fn custom_logo(&self) -> Option<(String, Vec<u8>)> {
        let conn = self.0.lock().ok()?;
        conn.query_row("SELECT mime, data FROM custom_logo WHERE id = 1", [], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, Vec<u8>>(1)?))
        })
        .ok()
    }

    pub fn delete_logo(&self) {
        if let Ok(conn) = self.0.lock() {
            let _ = conn.execute("DELETE FROM custom_logo", []);
        }
    }

    // ---------- قائمة المراقبة ----------
    pub fn watch_add(&self, repo: &str, now: i64) {
        if let Ok(conn) = self.0.lock() {
            let _ = conn.execute(
                "INSERT OR IGNORE INTO watchlist (repo, added_at) VALUES (?1, ?2)",
                params![repo, now],
            );
            // املأ آخر درجة معروفة من السجل إن وُجدت
            let _ = conn.execute(
                "UPDATE watchlist SET
                    last_score = COALESCE(last_score,
                        (SELECT score FROM analyses
                          WHERE lower(repo) LIKE lower(?1) || '|%'
                          ORDER BY analyzed_at DESC LIMIT 1)),
                    last_analyzed_at = COALESCE(last_analyzed_at,
                        (SELECT analyzed_at FROM analyses
                          WHERE lower(repo) LIKE lower(?1) || '|%'
                          ORDER BY analyzed_at DESC LIMIT 1))
                 WHERE lower(repo) = lower(?1)",
                params![repo],
            );
        }
    }

    pub fn watch_remove(&self, repo: &str) {
        if let Ok(conn) = self.0.lock() {
            let _ = conn.execute(
                "DELETE FROM watchlist WHERE lower(repo) = lower(?1)",
                params![repo],
            );
        }
    }

    pub fn watch_list(&self) -> Vec<WatchItem> {
        let Ok(conn) = self.0.lock() else { return Vec::new() };
        let Ok(mut stmt) = conn.prepare(
            "SELECT repo, added_at, last_score, last_analyzed_at FROM watchlist
             ORDER BY added_at DESC",
        ) else {
            return Vec::new();
        };
        let rows = stmt.query_map([], |row| {
            Ok(WatchItem {
                repo: row.get(0)?,
                added_at: row.get(1)?,
                last_score: row.get::<_, Option<i64>>(2)?.map(|v| v as u8),
                last_analyzed_at: row.get(3)?,
            })
        });
        match rows {
            Ok(iter) => iter.filter_map(|r| r.ok()).collect(),
            Err(_) => Vec::new(),
        }
    }

    pub fn watch_update_score(&self, repo: &str, score: u8, analyzed_at: i64) {
        if let Ok(conn) = self.0.lock() {
            let _ = conn.execute(
                "UPDATE watchlist SET last_score = ?2, last_analyzed_at = ?3
                 WHERE lower(repo) = lower(?1)",
                params![repo, score, analyzed_at],
            );
        }
    }

    // ---------- السجل والإحصائيات ----------
    /// كل التحليلات مدمجة حسب المستودع (أحدث نسخة)، مع بحث وترتيب.
    pub fn history(&self, query: &str, sort: &str) -> Vec<RecentItem> {
        let Ok(conn) = self.0.lock() else { return Vec::new() };
        let Ok(mut stmt) = conn.prepare(
            "SELECT repo, score, verdict, analyzed_at FROM analyses ORDER BY analyzed_at DESC",
        ) else {
            return Vec::new();
        };
        let rows = stmt.query_map([], |row| {
            Ok(RecentItem {
                repo: row.get(0)?,
                score: row.get::<_, i64>(1)? as u8,
                verdict: row.get(2)?,
                analyzed_at: row.get(3)?,
            })
        });
        let mut seen = std::collections::HashSet::new();
        let q = query.trim().to_lowercase();
        let mut items: Vec<RecentItem> = match rows {
            Ok(iter) => iter
                .filter_map(|r| r.ok())
                .filter_map(|mut item| {
                    item.repo = strip_lang(&item.repo);
                    seen.insert(item.repo.to_lowercase()).then_some(item)
                })
                .filter(|item| q.is_empty() || item.repo.to_lowercase().contains(&q))
                .collect(),
            Err(_) => Vec::new(),
        };
        match sort {
            "score_desc" => items.sort_by(|a, b| b.score.cmp(&a.score)),
            "score_asc" => items.sort_by(|a, b| a.score.cmp(&b.score)),
            "name" => items.sort_by(|a, b| a.repo.to_lowercase().cmp(&b.repo.to_lowercase())),
            _ => items.sort_by(|a, b| b.analyzed_at.cmp(&a.analyzed_at)),
        }
        items
    }

    pub fn history_delete(&self, repo: &str) {
        if let Ok(conn) = self.0.lock() {
            let _ = conn.execute(
                "DELETE FROM analyses WHERE lower(repo) LIKE lower(?1) || '|%'",
                params![repo],
            );
        }
    }

    pub fn history_clear(&self) {
        if let Ok(conn) = self.0.lock() {
            let _ = conn.execute("DELETE FROM analyses", []);
        }
    }

    pub fn stats(&self) -> Stats {
        let items = self.history("", "recent");
        if items.is_empty() {
            return Stats::default();
        }
        let avg = items.iter().map(|i| i.score as f64).sum::<f64>() / items.len() as f64;
        let top = items.iter().max_by_key(|i| i.score);
        Stats {
            analyses_count: items.len(),
            avg_score: Some((avg * 10.0).round() / 10.0),
            top_repo: top.map(|i| i.repo.clone()),
            top_score: top.map(|i| i.score),
            last_activity: items.iter().map(|i| i.analyzed_at).max(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::RepoMeta;

    fn sample_analysis(repo: &str, score: u8, at: i64) -> Analysis {
        Analysis {
            repo: RepoMeta {
                full_name: repo.to_string(),
                ..Default::default()
            },
            score,
            verdict: "Alive".into(),
            verdict_detail: String::new(),
            subscores: Vec::new(),
            strengths: Vec::new(),
            risks: Vec::new(),
            top_contributor: None,
            top_contributor_share: None,
            contributors_sampled: 0,
            releases_count: 0,
            latest_release: None,
            share_text: String::new(),
            analyzed_at: at,
            cached: false,
        }
    }

    #[test]
    fn settings_save_and_reset() {
        let db = Db::open(":memory:").unwrap();
        assert_eq!(db.settings().app_name, "RepoPulse");
        let mut s = Settings::default();
        s.app_name = "MyPulse".into();
        s.accent1 = "#112233".into();
        db.save_settings(&s);
        db.save_logo("image/png", &[1, 2, 3], 100);
        let got = db.settings();
        assert_eq!(got.app_name, "MyPulse");
        assert_eq!(got.accent1, "#112233");
        assert!(got.has_custom_logo);
        assert_eq!(db.custom_logo().unwrap().0, "image/png");
        db.delete_logo();
        assert!(!db.settings().has_custom_logo);
        db.save_logo("image/svg+xml", b"<svg/>", 101);
        db.reset_settings();
        let def = db.settings();
        assert_eq!(def.app_name, "RepoPulse");
        assert_eq!(def.accent1, "#6C4CF1");
        assert!(!def.has_custom_logo);
    }

    #[test]
    fn watchlist_add_update_remove() {
        let db = Db::open(":memory:").unwrap();
        db.save("gofiber/fiber|en", &sample_analysis("gofiber/fiber", 95, 1000));
        db.watch_add("gofiber/fiber", 900);
        db.watch_add("Zaneris/passenger", 950);
        let list = db.watch_list();
        assert_eq!(list.len(), 2);
        let fiber = list.iter().find(|w| w.repo == "gofiber/fiber").unwrap();
        assert_eq!(fiber.last_score, Some(95));
        db.watch_update_score("Zaneris/passenger", 76, 1100);
        let list = db.watch_list();
        let p = list.iter().find(|w| w.repo == "Zaneris/passenger").unwrap();
        assert_eq!(p.last_score, Some(76));
        assert_eq!(p.last_analyzed_at, Some(1100));
        db.watch_remove("gofiber/fiber");
        assert_eq!(db.watch_list().len(), 1);
    }

    #[test]
    fn history_search_sort_delete_and_stats() {
        let db = Db::open(":memory:").unwrap();
        db.save("gofiber/fiber|en", &sample_analysis("gofiber/fiber", 95, 1000));
        db.save("gofiber/fiber|ar", &sample_analysis("gofiber/fiber", 94, 1200));
        db.save(
            "Zaneris/passenger|en",
            &sample_analysis("Zaneris/passenger", 76, 1100),
        );
        // الدمج حسب المستودع: نسختا fiber تصبحان واحدة بالأحدث
        let all = db.history("", "recent");
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].repo, "gofiber/fiber");
        assert_eq!(all[0].score, 94);
        assert_eq!(db.history("passenger", "recent").len(), 1);
        assert_eq!(db.history("", "score_asc")[0].score, 76);
        let stats = db.stats();
        assert_eq!(stats.analyses_count, 2);
        assert_eq!(stats.top_repo.as_deref(), Some("gofiber/fiber"));
        assert_eq!(stats.last_activity, Some(1200));
        db.history_delete("gofiber/fiber");
        assert_eq!(db.history("", "recent").len(), 1);
        db.history_clear();
        assert_eq!(db.history("", "recent").len(), 0);
        assert_eq!(db.stats().analyses_count, 0);
    }
}

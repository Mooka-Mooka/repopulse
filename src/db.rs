use crate::models::{Analysis, RecentItem};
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
            CREATE INDEX IF NOT EXISTS idx_analyses_time ON analyses(analyzed_at DESC);",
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

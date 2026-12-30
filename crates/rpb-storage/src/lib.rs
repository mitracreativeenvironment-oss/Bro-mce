use rpb_core::AppPaths;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("Database integrity check failed: {0}")]
    Integrity(String),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serde(#[from] serde_json::Error),
    #[error("Backup verification failed: {0}")]
    BackupInvalid(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProfileRecord {
    pub id: String,
    pub name: String,
    pub is_default: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BookmarkRecord {
    pub id: i64,
    pub profile_id: String,
    pub title: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HistoryRecord {
    pub id: i64,
    pub profile_id: String,
    pub url: String,
    pub title: String,
    pub visit_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SessionTabRecord {
    pub url: String,
    pub title: String,
    pub position: i64,
    pub is_pinned: bool,
    pub is_suspended: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct NoteRecord {
    pub id: i64,
    pub profile_id: String,
    pub title: String,
    pub body: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TaskRecord {
    pub id: i64,
    pub profile_id: String,
    pub title: String,
    pub completed: bool,
    pub updated_at: String,
}

pub struct StorageManager {
    pub system_conn: Connection,
    pub browser_conn: Connection,
    pub security_conn: Connection,
    pub workspace_conn: Connection,
    pub intelligence_conn: Connection,
}

impl StorageManager {
    pub fn open(paths: &AppPaths) -> Result<Self, StorageError> {
        paths
            .ensure_dirs()
            .map_err(|e| StorageError::Integrity(e.to_string()))?;
        let system_conn = open_sqlite(&paths.database_dir.join("system.db"))?;
        let browser_conn = open_sqlite(&paths.database_dir.join("browser.db"))?;
        let security_conn = open_sqlite(&paths.database_dir.join("security.db"))?;
        let workspace_conn = open_sqlite(&paths.database_dir.join("workspace.db"))?;
        let intelligence_conn = open_sqlite(&paths.database_dir.join("intelligence.db"))?;

        init_system_schema(&system_conn)?;
        init_browser_schema(&browser_conn)?;
        init_security_schema(&security_conn)?;
        init_workspace_schema(&workspace_conn)?;
        init_intelligence_schema(&intelligence_conn)?;

        Ok(Self {
            system_conn,
            browser_conn,
            security_conn,
            workspace_conn,
            intelligence_conn,
        })
    }

    pub fn add_note(&self, profile_id: &str, title: &str, body: &str) -> Result<i64, StorageError> {
        self.workspace_conn.execute(
            "INSERT INTO notes (profile_id, title, body, updated_at) VALUES (?1, ?2, ?3, datetime('now'))",
            params![profile_id, title, body],
        )?;
        Ok(self.workspace_conn.last_insert_rowid())
    }

    pub fn list_notes(&self, profile_id: &str) -> Result<Vec<NoteRecord>, StorageError> {
        let mut stmt = self.workspace_conn.prepare(
            "SELECT id, profile_id, title, body, updated_at FROM notes
             WHERE profile_id = ?1 ORDER BY id DESC",
        )?;
        let rows = stmt.query_map(params![profile_id], |row| {
            Ok(NoteRecord {
                id: row.get(0)?,
                profile_id: row.get(1)?,
                title: row.get(2)?,
                body: row.get(3)?,
                updated_at: row.get(4)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn delete_note(&self, profile_id: &str, id: i64) -> Result<(), StorageError> {
        self.workspace_conn.execute(
            "DELETE FROM notes WHERE profile_id = ?1 AND id = ?2",
            params![profile_id, id],
        )?;
        Ok(())
    }

    pub fn add_task(&self, profile_id: &str, title: &str) -> Result<i64, StorageError> {
        self.workspace_conn.execute(
            "INSERT INTO tasks (profile_id, title, completed, updated_at) VALUES (?1, ?2, 0, datetime('now'))",
            params![profile_id, title],
        )?;
        Ok(self.workspace_conn.last_insert_rowid())
    }

    pub fn list_tasks(&self, profile_id: &str) -> Result<Vec<TaskRecord>, StorageError> {
        let mut stmt = self.workspace_conn.prepare(
            "SELECT id, profile_id, title, completed, updated_at FROM tasks
             WHERE profile_id = ?1 ORDER BY completed ASC, id DESC",
        )?;
        let rows = stmt.query_map(params![profile_id], |row| {
            Ok(TaskRecord {
                id: row.get(0)?,
                profile_id: row.get(1)?,
                title: row.get(2)?,
                completed: row.get::<_, i32>(3)? != 0,
                updated_at: row.get(4)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn toggle_task(
        &self,
        profile_id: &str,
        id: i64,
        completed: bool,
    ) -> Result<(), StorageError> {
        self.workspace_conn.execute(
            "UPDATE tasks SET completed = ?3, updated_at = datetime('now')
             WHERE profile_id = ?1 AND id = ?2",
            params![profile_id, id, completed as i32],
        )?;
        Ok(())
    }

    pub fn delete_task(&self, profile_id: &str, id: i64) -> Result<(), StorageError> {
        self.workspace_conn.execute(
            "DELETE FROM tasks WHERE profile_id = ?1 AND id = ?2",
            params![profile_id, id],
        )?;
        Ok(())
    }

    pub fn log_security_audit(&self, module_id: &str, action: &str, target: &str) -> Result<i64, StorageError> {
        self.security_conn.execute(
            "INSERT INTO audit_logs (module_id, action, target, created_at) VALUES (?1, ?2, ?3, datetime('now'))",
            params![module_id, action, target],
        )?;
        Ok(self.security_conn.last_insert_rowid())
    }

    pub fn add_knowledge_item(&self, profile_id: &str, title: &str, content: &str) -> Result<i64, StorageError> {
        self.intelligence_conn.execute(
            "INSERT INTO knowledge_items (profile_id, title, content, created_at) VALUES (?1, ?2, ?3, datetime('now'))",
            params![profile_id, title, content],
        )?;
        Ok(self.intelligence_conn.last_insert_rowid())
    }

    pub fn create_profile(&self, id: &str, name: &str, is_default: bool) -> Result<(), StorageError> {
        self.browser_conn.execute(
            "INSERT OR IGNORE INTO profiles (id, name, is_default, created_at) VALUES (?1, ?2, ?3, datetime('now'))",
            params![id, name, is_default as i32],
        )?;
        Ok(())
    }

    pub fn add_bookmark(&self, profile_id: &str, title: &str, url: &str) -> Result<i64, StorageError> {
        self.browser_conn.execute(
            "INSERT INTO bookmarks (profile_id, title, url, created_at) VALUES (?1, ?2, ?3, datetime('now'))",
            params![profile_id, title, url],
        )?;
        Ok(self.browser_conn.last_insert_rowid())
    }

    pub fn list_bookmarks(&self, profile_id: &str) -> Result<Vec<BookmarkRecord>, StorageError> {
        let mut stmt = self.browser_conn.prepare(
            "SELECT id, profile_id, title, url FROM bookmarks WHERE profile_id = ?1 ORDER BY id DESC",
        )?;
        let rows = stmt.query_map(params![profile_id], |row| {
            Ok(BookmarkRecord {
                id: row.get(0)?,
                profile_id: row.get(1)?,
                title: row.get(2)?,
                url: row.get(3)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn record_history(&self, profile_id: &str, url: &str, title: &str) -> Result<(), StorageError> {
        let updated = self.browser_conn.execute(
            "UPDATE history SET title = ?3, visit_count = visit_count + 1, last_visited_at = datetime('now')
             WHERE profile_id = ?1 AND url = ?2",
            params![profile_id, url, title],
        )?;
        if updated == 0 {
            self.browser_conn.execute(
                "INSERT INTO history (profile_id, url, title, visit_count, last_visited_at)
                 VALUES (?1, ?2, ?3, 1, datetime('now'))",
                params![profile_id, url, title],
            )?;
        }
        Ok(())
    }

    pub fn list_history(&self, profile_id: &str, limit: i64) -> Result<Vec<HistoryRecord>, StorageError> {
        let mut stmt = self.browser_conn.prepare(
            "SELECT id, profile_id, url, title, visit_count FROM history
             WHERE profile_id = ?1 ORDER BY last_visited_at DESC, id DESC LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![profile_id, limit], |row| {
            Ok(HistoryRecord {
                id: row.get(0)?,
                profile_id: row.get(1)?,
                url: row.get(2)?,
                title: row.get(3)?,
                visit_count: row.get(4)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn save_session(
        &mut self,
        profile_id: &str,
        session_name: &str,
        tabs: &[SessionTabRecord],
    ) -> Result<i64, StorageError> {
        let tx = self.browser_conn.transaction()?;
        tx.execute(
            "UPDATE sessions SET is_active = 0 WHERE profile_id = ?1",
            params![profile_id],
        )?;
        tx.execute(
            "INSERT INTO sessions (profile_id, name, is_active, updated_at)
             VALUES (?1, ?2, 1, datetime('now'))",
            params![profile_id, session_name],
        )?;
        let session_id = tx.last_insert_rowid();
        for tab in tabs {
            tx.execute(
                "INSERT INTO session_tabs (session_id, url, title, position, is_pinned, is_suspended)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    session_id,
                    tab.url,
                    tab.title,
                    tab.position,
                    tab.is_pinned as i32,
                    tab.is_suspended as i32
                ],
            )?;
        }
        tx.commit()?;
        Ok(session_id)
    }

    pub fn load_active_session(&self, profile_id: &str) -> Result<Vec<SessionTabRecord>, StorageError> {
        let mut stmt = self.browser_conn.prepare(
            "SELECT st.url, st.title, st.position, st.is_pinned, st.is_suspended
             FROM session_tabs st
             JOIN sessions s ON s.id = st.session_id
             WHERE s.profile_id = ?1 AND s.is_active = 1
             ORDER BY st.position ASC",
        )?;
        let rows = stmt.query_map(params![profile_id], |row| {
            Ok(SessionTabRecord {
                url: row.get(0)?,
                title: row.get(1)?,
                position: row.get(2)?,
                is_pinned: row.get::<_, i32>(3)? != 0,
                is_suspended: row.get::<_, i32>(4)? != 0,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// Flushes WAL pages into the main database files so live backups are consistent.
    pub fn checkpoint_all(&self) -> Result<(), StorageError> {
        for conn in [
            &self.system_conn,
            &self.browser_conn,
            &self.security_conn,
            &self.workspace_conn,
            &self.intelligence_conn,
        ] {
            conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")?;
        }
        Ok(())
    }

    /// Performs a WAL checkpoint across all domain databases before creating a backup archive.
    pub fn create_backup(&self, paths: &AppPaths, output_file: &Path) -> Result<(), StorageError> {
        self.checkpoint_all()?;
        BackupManager::create_backup(paths, output_file)
    }
}

/// Enforces `data/cache/` disk quota (`RB-16-009`).
pub struct StorageQuotaManager;

impl StorageQuotaManager {
    pub fn enforce_cache_quota(cache_dir: &Path, max_bytes: u64) -> Result<u64, StorageError> {
        if !cache_dir.exists() {
            return Ok(0);
        }
        let mut files = Vec::new();
        let mut total_size: u64 = 0;

        for entry in std::fs::read_dir(cache_dir)? {
            let entry = entry?;
            let meta = entry.metadata()?;
            if meta.is_file() {
                let len = meta.len();
                let modified = meta.modified().ok();
                total_size += len;
                files.push((entry.path(), len, modified));
            }
        }

        if total_size <= max_bytes {
            return Ok(total_size);
        }

        files.sort_by_key(|f| f.2);
        for (path, len, _) in files {
            if total_size <= max_bytes {
                break;
            }
            if std::fs::remove_file(path).is_ok() {
                total_size = total_size.saturating_sub(len);
            }
        }
        Ok(total_size)
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BackupArchive {
    pub schema_version: u32,
    pub created_at: String,
    pub files: BTreeMap<String, Vec<u8>>,
    pub checksums: BTreeMap<String, String>,
}

/// Portable `.rpbbackup` creator, validator, and restorer (`RB-17`).
pub struct BackupManager;

impl BackupManager {
    pub fn create_backup(paths: &AppPaths, output_file: &Path) -> Result<(), StorageError> {
        let mut files = BTreeMap::new();
        let mut checksums = BTreeMap::new();

        for name in [
            "system.db",
            "browser.db",
            "security.db",
            "workspace.db",
            "intelligence.db",
        ] {
            let p = paths.database_dir.join(name);
            if p.exists() {
                let bytes = std::fs::read(&p)?;
                let hash = sha256_hex(&bytes);
                files.insert(format!("database/{name}"), bytes);
                checksums.insert(format!("database/{name}"), hash);
            }
        }

        let archive = BackupArchive {
            schema_version: 1,
            created_at: current_utc_iso8601(),
            files,
            checksums,
        };
        if let Some(parent) = output_file.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(output_file, serde_json::to_vec(&archive)?)?;
        Ok(())
    }

    pub fn verify_backup(backup_file: &Path) -> Result<BackupArchive, StorageError> {
        let raw = std::fs::read(backup_file)?;
        let archive: BackupArchive = serde_json::from_slice(&raw)?;
        for (rel, bytes) in &archive.files {
            let expected = archive
                .checksums
                .get(rel)
                .ok_or_else(|| StorageError::BackupInvalid(format!("Missing checksum for {rel}")))?;
            if &sha256_hex(bytes) != expected {
                return Err(StorageError::BackupInvalid(format!("Checksum mismatch for {rel}")));
            }
        }
        Ok(archive)
    }

    pub fn restore_backup(paths: &AppPaths, backup_file: &Path) -> Result<(), StorageError> {
        let archive = Self::verify_backup(backup_file)?;
        paths
            .ensure_dirs()
            .map_err(|e| StorageError::Integrity(e.to_string()))?;
        for (rel, bytes) in archive.files {
            let target = paths.data_dir.join(rel);
            if let Some(parent) = target.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::write(target, bytes)?;
        }
        Ok(())
    }
}

fn current_utc_iso8601() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let days = (secs / 86_400) as i64;
    let tod = secs % 86_400;
    let hour = tod / 3_600;
    let minute = (tod % 3_600) / 60;
    let second = tod % 60;

    // Howard Hinnant's civil-from-days algorithm (UTC, Gregorian calendar).
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    format!("{year:04}-{m:02}-{d:02}T{hour:02}:{minute:02}:{second:02}Z")
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    format!("{:x}", hasher.finalize())
}

fn open_sqlite(path: &Path) -> Result<Connection, StorageError> {
    let conn = Connection::open(path)?;
    conn.pragma_update(None, "journal_mode", "WAL")?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    let check: String = conn.query_row("PRAGMA quick_check", [], |row| row.get(0))?;
    if check != "ok" {
        return Err(StorageError::Integrity(check));
    }
    Ok(conn)
}

fn init_system_schema(conn: &Connection) -> Result<(), StorageError> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            db_name TEXT NOT NULL,
            version INTEGER NOT NULL,
            applied_at TEXT NOT NULL
        );",
    )?;
    Ok(())
}

fn init_browser_schema(conn: &Connection) -> Result<(), StorageError> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS profiles (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            is_default INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS bookmarks (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            profile_id TEXT NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
            title TEXT NOT NULL,
            url TEXT NOT NULL,
            created_at TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS history (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            profile_id TEXT NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
            url TEXT NOT NULL,
            title TEXT NOT NULL,
            visit_count INTEGER NOT NULL DEFAULT 1,
            last_visited_at TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS sessions (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            profile_id TEXT NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
            name TEXT NOT NULL,
            is_active INTEGER NOT NULL DEFAULT 1,
            updated_at TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS session_tabs (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            session_id INTEGER NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
            url TEXT NOT NULL,
            title TEXT NOT NULL,
            position INTEGER NOT NULL,
            is_pinned INTEGER NOT NULL DEFAULT 0,
            is_suspended INTEGER NOT NULL DEFAULT 0
        );",
    )?;
    Ok(())
}

fn init_security_schema(conn: &Connection) -> Result<(), StorageError> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS scan_history (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            target TEXT NOT NULL,
            mode TEXT NOT NULL,
            status TEXT NOT NULL,
            created_at TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS findings (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            scan_id INTEGER NOT NULL REFERENCES scan_history(id) ON DELETE CASCADE,
            module_id TEXT NOT NULL,
            title TEXT NOT NULL,
            severity TEXT NOT NULL,
            confidence TEXT NOT NULL,
            evidence TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS audit_logs (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            module_id TEXT NOT NULL,
            action TEXT NOT NULL,
            target TEXT NOT NULL,
            created_at TEXT NOT NULL
        );",
    )?;
    Ok(())
}

fn init_workspace_schema(conn: &Connection) -> Result<(), StorageError> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS notes (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            profile_id TEXT NOT NULL,
            title TEXT NOT NULL,
            body TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS tasks (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            profile_id TEXT NOT NULL,
            title TEXT NOT NULL,
            completed INTEGER NOT NULL DEFAULT 0,
            updated_at TEXT NOT NULL
        );",
    )?;
    Ok(())
}

fn init_intelligence_schema(conn: &Connection) -> Result<(), StorageError> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS knowledge_items (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            profile_id TEXT NOT NULL,
            title TEXT NOT NULL,
            content TEXT NOT NULL,
            created_at TEXT NOT NULL
        );",
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn storage_manager_history_sessions_and_backup_work() {
        let tmp = std::env::temp_dir().join("rpb_storage_test_02");
        let _ = std::fs::remove_dir_all(&tmp);
        let paths = AppPaths::resolve(&tmp, true);

        let mut mgr = StorageManager::open(&paths).unwrap();
        mgr.create_profile("default", "Default", true).unwrap();
        mgr.create_profile("work", "Work", false).unwrap();

        mgr.add_bookmark("default", "Example", "https://example.com").unwrap();
        assert_eq!(mgr.list_bookmarks("default").unwrap().len(), 1);
        assert_eq!(mgr.list_bookmarks("work").unwrap().len(), 0);

        mgr.record_history("default", "https://rust-lang.org", "Rust").unwrap();
        mgr.record_history("default", "https://rust-lang.org", "Rust Lang").unwrap();
        let hist = mgr.list_history("default", 10).unwrap();
        assert_eq!(hist.len(), 1);
        assert_eq!(hist[0].visit_count, 2);

        mgr.save_session(
            "default",
            "main",
            &[SessionTabRecord {
                url: "https://example.com".into(),
                title: "Example".into(),
                position: 0,
                is_pinned: true,
                is_suspended: false,
            }],
        )
        .unwrap();
        let restored_tabs = mgr.load_active_session("default").unwrap();
        assert_eq!(restored_tabs.len(), 1);
        assert!(restored_tabs[0].is_pinned);

        let note_id = mgr.add_note("default", "Architecture", "8-layer design").unwrap();
        assert!(note_id > 0);
        assert_eq!(mgr.list_notes("default").unwrap().len(), 1);
        mgr.delete_note("default", note_id).unwrap();
        assert!(mgr.list_notes("default").unwrap().is_empty());

        let task_id = mgr.add_task("default", "Verify PoC-07").unwrap();
        assert!(task_id > 0);
        mgr.toggle_task("default", task_id, true).unwrap();
        assert!(mgr.list_tasks("default").unwrap()[0].completed);
        mgr.delete_task("default", task_id).unwrap();
        assert!(mgr.list_tasks("default").unwrap().is_empty());

        assert!(mgr.log_security_audit("RB-08", "preflight", "lab.local").unwrap() > 0);
        assert!(mgr.add_knowledge_item("default", "Rust", "Memory safe systems language").unwrap() > 0);

        // Cache quota test
        std::fs::write(paths.cache_dir.join("a.bin"), vec![1u8; 512]).unwrap();
        std::fs::write(paths.cache_dir.join("b.bin"), vec![2u8; 512]).unwrap();
        let remaining = StorageQuotaManager::enforce_cache_quota(&paths.cache_dir, 600).unwrap();
        assert!(remaining <= 600);

        // Backup & verify test covers live WAL checkpoint and all 5 domain databases
        let backup_file = paths.backups_dir.join("test.rpbbackup");
        mgr.create_backup(&paths, &backup_file).unwrap();
        drop(mgr);
        let verified = BackupManager::verify_backup(&backup_file).unwrap();
        assert_eq!(verified.files.len(), 5);
        assert_ne!(verified.created_at, "2026-12-28T00:00:00Z");
        assert!(verified.created_at.ends_with('Z'));
        assert!(verified.files.contains_key("database/browser.db"));
        assert!(verified.files.contains_key("database/security.db"));
        assert!(verified.files.contains_key("database/workspace.db"));
        assert!(verified.files.contains_key("database/intelligence.db"));

        let _ = std::fs::remove_dir_all(&tmp);
    }
}

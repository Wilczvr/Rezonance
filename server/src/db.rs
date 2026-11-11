use std::path::Path;

use r2d2::{Pool, PooledConnection};
use r2d2_sqlite::SqliteConnectionManager;
use rusqlite::{params, OptionalExtension};

use crate::error::AppError;
use crate::models::{MediaItem, Profile, PublicUser, SessionRecord};

const SCHEMA_SQL: &str = include_str!("schema.sql");

#[derive(Clone)]
pub struct Database {
    pool: Pool<SqliteConnectionManager>,
}

pub struct StoredUser {
    pub id: String,
    pub email: String,
    pub password_hash: String,
    pub created_at: i64,
}

impl Database {
    pub fn open(path: &Path) -> Result<Self, AppError> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent).map_err(AppError::internal)?;
            }
        }
        {
            let init_conn = rusqlite::Connection::open(path).map_err(AppError::internal)?;
            init_conn.execute_batch(
                "PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON; PRAGMA busy_timeout=5000;",
            )?;
            init_conn.execute_batch(SCHEMA_SQL)?;
        }
        let manager = SqliteConnectionManager::file(path).with_init(|conn| {
            conn.execute_batch("PRAGMA foreign_keys=ON; PRAGMA busy_timeout=5000;")
        });
        let pool = Pool::builder()
            .max_size(8)
            .build(manager)
            .map_err(AppError::internal)?;
        Ok(Self { pool })
    }

    pub fn open_in_memory() -> Result<Self, AppError> {
        let manager = SqliteConnectionManager::memory().with_init(|conn| {
            conn.execute_batch("PRAGMA foreign_keys=ON; PRAGMA busy_timeout=5000;")
        });
        let pool = Pool::builder()
            .max_size(1)
            .build(manager)
            .map_err(AppError::internal)?;
        let db = Self { pool };
        db.init_schema()?;
        Ok(db)
    }

    fn conn(&self) -> Result<PooledConnection<SqliteConnectionManager>, AppError> {
        self.pool.get().map_err(AppError::internal)
    }

    fn init_schema(&self) -> Result<(), AppError> {
        let conn = self.conn()?;
        conn.execute_batch(SCHEMA_SQL)?;
        Ok(())
    }

    pub async fn run<F, T>(&self, f: F) -> Result<T, AppError>
    where
        F: FnOnce(&mut rusqlite::Connection) -> Result<T, AppError> + Send + 'static,
        T: Send + 'static,
    {
        let pool = self.pool.clone();
        tokio::task::spawn_blocking(move || {
            let mut conn = pool.get().map_err(AppError::internal)?;
            f(&mut conn)
        })
        .await
        .map_err(AppError::internal)?
    }

    pub fn create_user_with_profile_sync(
        conn: &mut rusqlite::Connection,
        id: &str,
        email: &str,
        password_hash: &str,
        profile: &Profile,
        now: i64,
    ) -> Result<PublicUser, AppError> {
        let profile_json = serde_json::to_string(profile).map_err(AppError::internal)?;
        let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;

        let insert_res = tx.execute(
            "INSERT INTO users(id, email, password_hash, created_at) VALUES(?1, ?2, ?3, ?4)",
            params![id, email, password_hash, now],
        );

        match insert_res {
            Ok(_) => {}
            Err(rusqlite::Error::SqliteFailure(err, _))
                if err.code == rusqlite::ErrorCode::ConstraintViolation =>
            {
                return Err(AppError::EmailAlreadyExists);
            }
            Err(err) => return Err(AppError::internal(err)),
        }

        tx.execute(
            "INSERT INTO profiles(user_id, data, updated_at) VALUES(?1, ?2, ?3)",
            params![id, profile_json, now],
        )?;
        tx.commit()?;

        Ok(PublicUser {
            id: id.to_string(),
            email: email.to_string(),
            created_at: Some(now),
        })
    }

    pub fn find_user_by_email_sync(
        conn: &rusqlite::Connection,
        email: &str,
    ) -> Result<Option<StoredUser>, AppError> {
        conn.query_row(
            "SELECT id, email, password_hash, created_at FROM users WHERE email = ?1",
            params![email],
            |row| {
                Ok(StoredUser {
                    id: row.get(0)?,
                    email: row.get(1)?,
                    password_hash: row.get(2)?,
                    created_at: row.get(3)?,
                })
            },
        )
        .optional()
        .map_err(AppError::from)
    }

    pub fn create_session_sync(
        conn: &mut rusqlite::Connection,
        user_id: &str,
        old_token_hash: Option<&str>,
        token_hash: &str,
        csrf_token: &str,
        now: i64,
        expires_at: i64,
    ) -> Result<(), AppError> {
        let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        if let Some(old_hash) = old_token_hash {
            tx.execute(
                "DELETE FROM sessions WHERE token_hash = ?1",
                params![old_hash],
            )?;
        }
        tx.execute("DELETE FROM sessions WHERE expires_at <= ?1", params![now])?;
        tx.execute(
            "INSERT INTO sessions(token_hash, user_id, csrf_token, created_at, expires_at) VALUES(?1, ?2, ?3, ?4, ?5)",
            params![token_hash, user_id, csrf_token, now, expires_at],
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn find_valid_session_sync(
        conn: &rusqlite::Connection,
        token_hash: &str,
        now: i64,
    ) -> Result<Option<SessionRecord>, AppError> {
        conn.query_row(
            "SELECT s.token_hash, s.user_id, u.email, s.csrf_token
             FROM sessions s
             JOIN users u ON u.id = s.user_id
             WHERE s.token_hash = ?1 AND s.expires_at > ?2",
            params![token_hash, now],
            |row| {
                Ok(SessionRecord {
                    token_hash: row.get(0)?,
                    user_id: row.get(1)?,
                    email: row.get(2)?,
                    csrf_token: row.get(3)?,
                })
            },
        )
        .optional()
        .map_err(AppError::from)
    }

    pub fn revoke_session_sync(
        conn: &rusqlite::Connection,
        token_hash: &str,
    ) -> Result<(), AppError> {
        conn.execute(
            "DELETE FROM sessions WHERE token_hash = ?1",
            params![token_hash],
        )?;
        Ok(())
    }

    pub fn check_and_increment_throttle_sync(
        conn: &mut rusqlite::Connection,
        key: &str,
        limit: i64,
        window_ms: i64,
        now: i64,
    ) -> Result<(), AppError> {
        let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        tx.execute("DELETE FROM auth_attempts WHERE reset_at <= ?1", params![now])?;
        let count: Option<i64> = tx
            .query_row(
                "SELECT count FROM auth_attempts WHERE key = ?1",
                params![key],
                |row| row.get(0),
            )
            .optional()?;
        if let Some(c) = count {
            if c >= limit {
                return Err(AppError::RateLimited);
            }
        }
        tx.execute(
            "INSERT INTO auth_attempts(key, count, reset_at) VALUES(?1, 1, ?2)
             ON CONFLICT(key) DO UPDATE SET count = count + 1",
            params![key, now + window_ms],
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn read_profile_sync(
        conn: &rusqlite::Connection,
        user_id: &str,
    ) -> Result<Profile, AppError> {
        let json_str: String = conn
            .query_row(
                "SELECT data FROM profiles WHERE user_id = ?1",
                params![user_id],
                |row| row.get(0),
            )
            .optional()?
            .ok_or(AppError::Unauthorized)?;
        serde_json::from_str(&json_str).map_err(AppError::internal)
    }

    pub fn save_profile_sync(
        conn: &rusqlite::Connection,
        user_id: &str,
        profile: &Profile,
        now: i64,
    ) -> Result<(), AppError> {
        let json_str = serde_json::to_string(profile).map_err(AppError::internal)?;
        conn.execute(
            "UPDATE profiles SET data = ?1, updated_at = ?2 WHERE user_id = ?3",
            params![json_str, now, user_id],
        )?;
        Ok(())
    }

    pub fn read_catalog_sync(conn: &rusqlite::Connection) -> Result<Vec<MediaItem>, AppError> {
        let mut stmt = conn.prepare("SELECT data FROM media ORDER BY id")?;
        let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;
        let mut items = Vec::new();
        for row in rows {
            let json_str = row?;
            let item: MediaItem = serde_json::from_str(&json_str).map_err(AppError::internal)?;
            items.push(item);
        }
        Ok(items)
    }

    pub fn upsert_media_sync(
        conn: &rusqlite::Connection,
        item: &MediaItem,
        now: i64,
    ) -> Result<(), AppError> {
        let json_str = serde_json::to_string(item).map_err(AppError::internal)?;
        conn.execute(
            "INSERT INTO media(id, type, data, updated_at) VALUES(?1, ?2, ?3, ?4)
             ON CONFLICT(id) DO UPDATE SET type = excluded.type, data = excluded.data, updated_at = excluded.updated_at",
            params![item.id, item.media_type.as_str(), json_str, now],
        )?;
        Ok(())
    }
}

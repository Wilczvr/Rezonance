use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use r2d2::{Pool, PooledConnection};
use r2d2_sqlite::SqliteConnectionManager;
use rusqlite::{params, OptionalExtension};

use crate::error::AppError;
use crate::models::{MediaItem, Profile};

const SCHEMA_SQL: &str = include_str!("schema.sql");

#[derive(Clone)]
pub struct Database {
    pool: Pool<SqliteConnectionManager>,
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
            Self::init_schema_on(&init_conn)?;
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
        Self::init_schema_on(&conn)
    }

    fn init_schema_on(conn: &rusqlite::Connection) -> Result<(), AppError> {
        conn.execute_batch(SCHEMA_SQL)?;

        let has_legacy_profiles: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'profiles')",
                [],
                |row| row.get(0),
            )?;

        if has_legacy_profiles {
            conn.execute(
                "INSERT OR IGNORE INTO local_profile(id, data, updated_at)
                 SELECT 1, data, updated_at FROM profiles ORDER BY updated_at DESC LIMIT 1",
                [],
            )?;
        }

        conn.execute_batch(
            "DROP TABLE IF EXISTS sessions;
             DROP TABLE IF EXISTS auth_attempts;
             DROP TABLE IF EXISTS profiles;
             DROP TABLE IF EXISTS users;",
        )?;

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

    pub fn read_profile_sync(conn: &rusqlite::Connection) -> Result<Profile, AppError> {
        let json_str: Option<String> = conn
            .query_row(
                "SELECT data FROM local_profile WHERE id = 1",
                [],
                |row| row.get(0),
            )
            .optional()?;
        match json_str {
            Some(s) => serde_json::from_str(&s).map_err(AppError::internal),
            None => Ok(Profile::empty("Mój profil")),
        }
    }

    pub fn save_profile_sync(
        conn: &rusqlite::Connection,
        profile: &Profile,
        now: i64,
    ) -> Result<(), AppError> {
        let json_str = serde_json::to_string(profile).map_err(AppError::internal)?;
        conn.execute(
            "INSERT INTO local_profile(id, data, updated_at) VALUES(1, ?1, ?2)
             ON CONFLICT(id) DO UPDATE SET data = excluded.data, updated_at = excluded.updated_at",
            params![json_str, now],
        )?;
        Ok(())
    }

    pub fn read_catalog_sync(conn: &rusqlite::Connection) -> Result<Vec<MediaItem>, AppError> {
        let mut feat_stmt = conn.prepare(
            "SELECT canonical_id, feature_type, feature_key, weight
             FROM item_features
             ORDER BY weight DESC, feature_key ASC",
        )?;
        let feat_rows = feat_stmt.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, f64>(3)?,
            ))
        })?;

        struct ItemFeatures {
            genres: Vec<String>,
            tags: Vec<String>,
            tag_weights: BTreeMap<String, f64>,
            genre_weights: BTreeMap<String, f64>,
            extra_creators: Vec<String>,
            relations: Vec<String>,
        }

        let mut features_by_id: HashMap<String, ItemFeatures> = HashMap::new();
        for row in feat_rows {
            let (cid, ftype, fkey, weight) = row?;
            let entry = features_by_id.entry(cid).or_insert_with(|| ItemFeatures {
                genres: Vec::new(),
                tags: Vec::new(),
                tag_weights: BTreeMap::new(),
                genre_weights: BTreeMap::new(),
                extra_creators: Vec::new(),
                relations: Vec::new(),
            });
            match ftype.as_str() {
                "genre" => {
                    entry.genres.push(fkey.clone());
                    entry.genre_weights.insert(fkey, weight);
                }
                "tag" => {
                    entry.tags.push(fkey.clone());
                    entry.tag_weights.insert(fkey, weight);
                }
                "studio" | "creator" => {
                    let clean_name = fkey
                        .split_once(':')
                        .map(|(_, name)| name.to_string())
                        .unwrap_or(fkey);
                    if !entry.extra_creators.contains(&clean_name) {
                        entry.extra_creators.push(clean_name);
                    }
                }
                "relation" => {
                    entry.relations.push(fkey);
                }
                _ => {}
            }
        }

        let mut stmt = conn.prepare(
            "SELECT canonical_id, media_type, title, original_title, year, duration, creator, description, image
             FROM items
             ORDER BY title COLLATE NOCASE ASC, canonical_id ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            let media_type_str: String = row.get(1)?;
            let media_type = match media_type_str.as_str() {
                "movies" => crate::models::MediaType::Movies,
                "series" => crate::models::MediaType::Series,
                "music" => crate::models::MediaType::Music,
                _ => crate::models::MediaType::Movies,
            };
            Ok((
                row.get::<_, String>(0)?,
                media_type,
                row.get::<_, String>(2)?,
                row.get::<_, Option<String>>(3)?,
                row.get::<_, i32>(4)?,
                row.get::<_, i32>(5)?,
                row.get::<_, String>(6)?,
                row.get::<_, String>(7)?,
                row.get::<_, String>(8)?,
            ))
        })?;

        let mut items = Vec::new();
        for row in rows {
            let (id, media_type, title, original, year, duration, creator, description, image) =
                row?;
            let feats = features_by_id.remove(&id);
            let (genres, tags, tag_weights, genre_weights, extra_creators, relations) = match feats {
                Some(f) => (
                    f.genres,
                    f.tags,
                    f.tag_weights,
                    f.genre_weights,
                    f.extra_creators,
                    f.relations,
                ),
                None => (
                    Vec::new(),
                    Vec::new(),
                    BTreeMap::new(),
                    BTreeMap::new(),
                    Vec::new(),
                    Vec::new(),
                ),
            };
            items.push(MediaItem {
                id,
                media_type,
                title,
                original,
                year,
                duration,
                creator,
                genres,
                tags,
                description,
                image,
                tag_weights,
                genre_weights,
                extra_creators,
                relations,
            });
        }
        Ok(items)
    }

    pub fn find_item_id_by_source_sync(
        conn: &rusqlite::Connection,
        source: &str,
        external_id: &str,
    ) -> Result<Option<String>, AppError> {
        conn.query_row(
            "SELECT canonical_id FROM items WHERE source = ?1 AND external_id = ?2 LIMIT 1",
            params![source, external_id],
            |row| row.get(0),
        )
        .optional()
        .map_err(AppError::from)
    }

    pub fn upsert_media_sync(
        conn: &mut rusqlite::Connection,
        item: &MediaItem,
        now: i64,
    ) -> Result<(), AppError> {
        Self::upsert_sourced_media_sync(conn, "manual", &item.id, item, &now.to_string())
    }

    pub fn upsert_sourced_media_sync(
        conn: &mut rusqlite::Connection,
        source: &str,
        external_id: &str,
        item: &MediaItem,
        fetched_at: &str,
    ) -> Result<(), AppError> {
        let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        tx.execute(
            "INSERT INTO items(canonical_id, media_type, source, external_id, title, original_title, year, duration, creator, description, image, schema_version, fetched_at)
             VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, '1.0.0', ?12)
             ON CONFLICT(canonical_id) DO UPDATE SET
               media_type = excluded.media_type,
               title = excluded.title,
               original_title = excluded.original_title,
               year = excluded.year,
               duration = excluded.duration,
               creator = excluded.creator,
               description = excluded.description,
               image = excluded.image,
               fetched_at = excluded.fetched_at",
            params![
                item.id,
                item.media_type.as_str(),
                source,
                external_id,
                item.title,
                item.original,
                item.year,
                item.duration,
                item.creator,
                item.description,
                item.image,
                fetched_at,
            ],
        )?;
        tx.execute(
            "DELETE FROM item_features WHERE canonical_id = ?1",
            params![item.id],
        )?;
        for g in &item.genres {
            let weight = item.genre_weights.get(g).copied().unwrap_or(1.0);
            tx.execute(
                "INSERT OR REPLACE INTO item_features(canonical_id, feature_type, feature_key, weight, meta)
                 VALUES(?1, 'genre', ?2, ?3, NULL)",
                params![item.id, g, weight],
            )?;
        }
        for t in &item.tags {
            let weight = item.tag_weights.get(t).copied().unwrap_or(1.0);
            tx.execute(
                "INSERT OR REPLACE INTO item_features(canonical_id, feature_type, feature_key, weight, meta)
                 VALUES(?1, 'tag', ?2, ?3, NULL)",
                params![item.id, t, weight],
            )?;
        }
        for c in &item.extra_creators {
            tx.execute(
                "INSERT OR REPLACE INTO item_features(canonical_id, feature_type, feature_key, weight, meta)
                 VALUES(?1, 'creator', ?2, 0.8, NULL)",
                params![item.id, c],
            )?;
        }
        for r in &item.relations {
            tx.execute(
                "INSERT OR REPLACE INTO item_features(canonical_id, feature_type, feature_key, weight, meta)
                 VALUES(?1, 'relation', ?2, 0.5, NULL)",
                params![item.id, r],
            )?;
        }
        tx.commit()?;
        Ok(())
    }
}

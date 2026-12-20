use std::collections::{BTreeMap, HashMap, HashSet};

use chrono::{SecondsFormat, Utc};
use serde::Deserialize;
use uuid::Uuid;

use crate::catalog::{recommend, search, validate_recommendation};
use crate::db::Database;
use crate::error::AppError;
use crate::models::{
    AniListImportResponse, BootstrapResponse, ExportResponse, HistoryEntry, MediaItem, MediaType,
    Profile, ProfilePatch, RawRecommendInput, RecommendMode, RecommendResponse,
    RecommendationFilters, RecommendationInput,
};

#[derive(Clone)]
pub struct AppService {
    db: Database,
}

impl AppService {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub fn db(&self) -> &Database {
        &self.db
    }

    pub async fn bootstrap(&self) -> Result<BootstrapResponse, AppError> {
        let (catalog, profile) = self
            .db
            .run(move |conn| {
                let catalog = Database::read_catalog_sync(conn)?;
                let profile = Database::read_profile_sync(conn)?;
                Ok((catalog, profile))
            })
            .await?;

        let genres = unique_genres(&catalog);
        let creators = unique_creators(&catalog);
        let recommendations = recommend(
            &catalog,
            &RecommendationInput {
                media_type: MediaType::Movies,
                mode: RecommendMode::Taste,
                query: String::new(),
                seed_id: None,
                moods: Vec::new(),
                filters: RecommendationFilters::default(),
            },
            &profile,
        );

        Ok(BootstrapResponse {
            catalog,
            profile,
            genres,
            creators,
            recommendations,
        })
    }

    pub async fn search_catalog(&self, query: &str) -> Result<Vec<MediaItem>, AppError> {
        let truncated: String = query.chars().take(200).collect();
        let catalog = self.db.run(|conn| Database::read_catalog_sync(conn)).await?;
        Ok(search(&catalog, &truncated))
    }

    pub async fn history(&self) -> Result<Vec<HistoryEntry>, AppError> {
        let profile = self.db.run(|conn| Database::read_profile_sync(conn)).await?;
        Ok(profile.history)
    }

    pub async fn export(&self) -> Result<ExportResponse, AppError> {
        let profile = self.db.run(|conn| Database::read_profile_sync(conn)).await?;
        Ok(ExportResponse {
            application: "Rezonance",
            version: 2,
            exported_at: Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true),
            profile,
        })
    }

    pub async fn patch_profile(&self, patch: ProfilePatch) -> Result<Profile, AppError> {
        let now = Utc::now().timestamp_millis();

        self.db
            .run(move |conn| {
                let catalog = Database::read_catalog_sync(conn)?;
                let known_genres = unique_genres(&catalog);
                let creators = unique_creators(&catalog);
                let mut profile = Database::read_profile_sync(conn)?;

                if let Some(name_val) = patch.name {
                    let s = name_val.as_str().ok_or(AppError::InvalidProfileName)?;
                    profile.name = validate_profile_name(Some(s))?;
                }

                if let Some(genres_val) = patch.genres {
                    let arr = genres_val.as_array().ok_or(AppError::UnknownGenre)?;
                    let mut next = Vec::with_capacity(arr.len());
                    let mut seen = HashSet::new();
                    for val in arr {
                        let g = val.as_str().ok_or(AppError::UnknownGenre)?;
                        if !known_genres.iter().any(|known| known == g) {
                            return Err(AppError::UnknownGenre);
                        }
                        if seen.insert(g.to_string()) {
                            next.push(g.to_string());
                        }
                    }
                    profile.genres = next;
                }

                if let Some(creators_val) = patch.creators {
                    let arr = creators_val.as_array().ok_or(AppError::UnknownCreator)?;
                    let mut next = Vec::with_capacity(arr.len());
                    let mut seen = HashSet::new();
                    for val in arr {
                        let c = val.as_str().ok_or(AppError::UnknownCreator)?;
                        if !creators.iter().any(|known| known == c) {
                            return Err(AppError::UnknownCreator);
                        }
                        if seen.insert(c.to_string()) {
                            next.push(c.to_string());
                        }
                    }
                    profile.creators = next;
                }

                if let Some(settings) = patch.settings {
                    if let Some(v) = settings.compact {
                        profile.settings.compact = v.as_bool().ok_or(AppError::InvalidSetting)?;
                    }
                    if let Some(v) = settings.animations {
                        profile.settings.animations =
                            v.as_bool().ok_or(AppError::InvalidSetting)?;
                    }
                    if let Some(v) = settings.hide_seen {
                        profile.settings.hide_seen = v.as_bool().ok_or(AppError::InvalidSetting)?;
                    }
                    if let Some(v) = settings.font_scale {
                        let n = v.as_f64().ok_or(AppError::InvalidFontScale)?;
                        if !n.is_finite() || !(1.0..=2.0).contains(&n) {
                            return Err(AppError::InvalidFontScale);
                        }
                        profile.settings.font_scale = (n * 20.0).round() / 20.0;
                    }
                    if let Some(v) = settings.language {
                        match v {
                            serde_json::Value::Null => profile.settings.language = None,
                            serde_json::Value::String(lang)
                                if lang == "pl" || lang == "en" =>
                            {
                                profile.settings.language = Some(lang);
                            }
                            _ => return Err(AppError::InvalidLanguage),
                        }
                    }
                }

                Database::save_profile_sync(conn, &profile, now)?;
                Ok(profile)
            })
            .await
    }

    pub async fn toggle_saved(&self, id: &str) -> Result<Profile, AppError> {
        self.toggle_collection_item(id, CollectionList::Saved).await
    }

    pub async fn toggle_seen(&self, id: &str) -> Result<Profile, AppError> {
        self.toggle_collection_item(id, CollectionList::Seen).await
    }

    async fn toggle_collection_item(
        &self,
        id: &str,
        list: CollectionList,
    ) -> Result<Profile, AppError> {
        let item_id = id.to_string();
        let now = Utc::now().timestamp_millis();

        self.db
            .run(move |conn| {
                let catalog = Database::read_catalog_sync(conn)?;
                if !catalog.iter().any(|x| x.id == item_id) {
                    return Err(AppError::ItemNotFound);
                }
                let mut profile = Database::read_profile_sync(conn)?;
                let target = match list {
                    CollectionList::Saved => &mut profile.saved,
                    CollectionList::Seen => &mut profile.seen,
                };
                if target.contains(&item_id) {
                    target.retain(|x| x != &item_id);
                } else {
                    target.insert(0, item_id);
                }
                Database::save_profile_sync(conn, &profile, now)?;
                Ok(profile)
            })
            .await
    }

    pub async fn rate_item(
        &self,
        id: &str,
        rating_val: serde_json::Value,
    ) -> Result<Profile, AppError> {
        let rating = rating_val
            .as_i64()
            .filter(|&n| (0..=5).contains(&n))
            .map(|n| n as u8)
            .ok_or(AppError::InvalidRating)?;

        let item_id = id.to_string();
        let now = Utc::now().timestamp_millis();

        self.db
            .run(move |conn| {
                let catalog = Database::read_catalog_sync(conn)?;
                if !catalog.iter().any(|x| x.id == item_id) {
                    return Err(AppError::ItemNotFound);
                }
                let mut profile = Database::read_profile_sync(conn)?;
                if rating > 0 {
                    profile.ratings.insert(item_id, rating);
                } else {
                    profile.ratings.remove(&item_id);
                }
                Database::save_profile_sync(conn, &profile, now)?;
                Ok(profile)
            })
            .await
    }

    pub async fn recommend(&self, raw: RawRecommendInput) -> Result<RecommendResponse, AppError> {
        let now = Utc::now().timestamp_millis();

        self.db
            .run(move |conn| {
                let catalog = Database::read_catalog_sync(conn)?;
                let input = validate_recommendation(raw, &catalog)?;
                let mut profile = Database::read_profile_sync(conn)?;
                let results = recommend(&catalog, &input, &profile);

                let entry = HistoryEntry {
                    id: Uuid::new_v4().to_string(),
                    at: Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true),
                    media_type: input.media_type,
                    mode: input.mode,
                    query: input.query,
                    seed_id: input.seed_id,
                    moods: input.moods,
                    filters: input.filters,
                    result_ids: results.iter().map(|r| r.item.id.clone()).collect(),
                };

                if !catalog.is_empty() {
                    profile.history.insert(0, entry.clone());
                    profile.history.truncate(100);
                }
                Database::save_profile_sync(conn, &profile, now)?;

                Ok(RecommendResponse {
                    results,
                    entry,
                    profile,
                })
            })
            .await
    }

    pub async fn import_anilist(&self, username: &str) -> Result<AniListImportResponse, AppError> {
        let clean_user = username.trim();
        let char_count = clean_user.chars().count();
        if char_count == 0 || char_count > 64 || clean_user.chars().any(char::is_whitespace) {
            return Err(AppError::InvalidImportInput);
        }

        let entries = fetch_anilist_user_list(clean_user).await?;
        let fetched_at = Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true);
        let now = Utc::now().timestamp_millis();

        self.db
            .run(move |conn| {
                let mut profile = Database::read_profile_sync(conn)?;
                let mut imported_count = 0usize;
                let mut added_items = 0usize;
                let mut rated_count = 0usize;
                let mut saved_count = 0usize;
                let mut seen_count = 0usize;
                let mut genre_counts: HashMap<String, usize> = HashMap::new();

                for entry in entries {
                    let Some(media) = entry.media else {
                        continue;
                    };
                    let ext_id = media.id.to_string();
                    let canonical_id = match Database::find_item_id_by_source_sync(
                        conn,
                        "anilist",
                        &ext_id,
                    )? {
                        Some(existing) => existing,
                        None => {
                            let new_id = format!("anilist-{ext_id}");
                            let item = anilist_media_to_item(&new_id, &media);
                            Database::upsert_sourced_media_sync(
                                conn,
                                "anilist",
                                &ext_id,
                                &item,
                                &fetched_at,
                            )?;
                            added_items += 1;
                            new_id
                        }
                    };

                    imported_count += 1;
                    let status = entry.status.as_deref().unwrap_or("");
                    match status {
                        "COMPLETED" | "CURRENT" | "REPEATING" => {
                            if !profile.seen.contains(&canonical_id) {
                                profile.seen.insert(0, canonical_id.clone());
                            }
                            seen_count += 1;
                        }
                        "PLANNING" | "PAUSED" => {
                            if !profile.saved.contains(&canonical_id) {
                                profile.saved.insert(0, canonical_id.clone());
                            }
                            saved_count += 1;
                        }
                        _ => {}
                    }

                    let score = entry.score.unwrap_or(0.0);
                    if score > 0.0 {
                        let stars = ((score / 20.0).ceil() as u8).clamp(1, 5);
                        profile.ratings.insert(canonical_id.clone(), stars);
                        rated_count += 1;
                    }

                    if matches!(status, "COMPLETED" | "CURRENT" | "REPEATING") || score >= 70.0 {
                        for g in &media.genres {
                            *genre_counts.entry(g.clone()).or_insert(0) += 1;
                        }
                    }
                }

                if !genre_counts.is_empty() {
                    let mut top_genres: Vec<(String, usize)> = genre_counts.into_iter().collect();
                    top_genres.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
                    for (g, _) in top_genres.into_iter().take(5) {
                        if !profile.genres.contains(&g) {
                            profile.genres.push(g);
                        }
                    }
                }

                Database::save_profile_sync(conn, &profile, now)?;
                Ok(AniListImportResponse {
                    profile,
                    imported_count,
                    added_items,
                    rated_count,
                    saved_count,
                    seen_count,
                })
            })
            .await
    }
}

const ANILIST_LIST_QUERY: &str = r#"
query ($userName: String) {
  MediaListCollection(userName: $userName, type: ANIME) {
    lists {
      entries {
        status
        score(format: POINT_100)
        media {
          id
          format
          seasonYear
          startDate { year }
          duration
          title { romaji english native }
          coverImage { large extraLarge }
          description(asHtml: false)
          genres
          tags { name rank isMediaSpoiler }
          studios(isMain: true) { nodes { name } }
        }
      }
    }
  }
}
"#;

#[derive(Deserialize)]
struct AniListGqlResponse {
    data: Option<AniListGqlData>,
    errors: Option<Vec<AniListGqlError>>,
}

#[derive(Deserialize)]
struct AniListGqlError {
    message: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct AniListGqlData {
    media_list_collection: Option<AniListCollection>,
}

#[derive(Deserialize)]
struct AniListCollection {
    lists: Vec<AniListList>,
}

#[derive(Deserialize)]
struct AniListList {
    entries: Vec<AniListEntry>,
}

#[derive(Deserialize)]
struct AniListEntry {
    status: Option<String>,
    score: Option<f64>,
    media: Option<AniListMedia>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AniListMedia {
    id: i64,
    format: Option<String>,
    season_year: Option<i32>,
    start_date: Option<AniListDate>,
    duration: Option<i32>,
    title: Option<AniListTitle>,
    cover_image: Option<AniListCover>,
    description: Option<String>,
    #[serde(default)]
    genres: Vec<String>,
    #[serde(default)]
    tags: Vec<AniListTag>,
    studios: Option<AniListStudios>,
}

#[derive(Deserialize)]
struct AniListDate {
    year: Option<i32>,
}

#[derive(Deserialize)]
struct AniListTitle {
    romaji: Option<String>,
    english: Option<String>,
    native: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AniListCover {
    large: Option<String>,
    extra_large: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AniListTag {
    name: String,
    rank: Option<i32>,
    is_media_spoiler: Option<bool>,
}

#[derive(Deserialize)]
struct AniListStudios {
    nodes: Vec<AniListStudio>,
}

#[derive(Deserialize)]
struct AniListStudio {
    name: String,
}

async fn fetch_anilist_user_list(username: &str) -> Result<Vec<AniListEntry>, AppError> {
    let client = reqwest::Client::builder()
        .user_agent("Rezonance/1.0")
        .timeout(std::time::Duration::from_secs(20))
        .build()
        .map_err(AppError::internal)?;

    let res = client
        .post("https://graphql.anilist.co")
        .json(&serde_json::json!({
            "query": ANILIST_LIST_QUERY,
            "variables": { "userName": username }
        }))
        .send()
        .await
        .map_err(|e| AppError::ImportFailed(e.to_string()))?;

    if !res.status().is_success() {
        return Err(AppError::ImportFailed(format!("HTTP {}", res.status())));
    }

    let body: AniListGqlResponse = res
        .json()
        .await
        .map_err(|e| AppError::ImportFailed(e.to_string()))?;

    if let Some(errs) = body.errors {
        if let Some(first) = errs.into_iter().next() {
            return Err(AppError::ImportFailed(first.message));
        }
    }

    let collection = body
        .data
        .and_then(|d| d.media_list_collection)
        .ok_or_else(|| AppError::ImportFailed("Nie znaleziono publicznej listy użytkownika.".into()))?;

    let entries = collection
        .lists
        .into_iter()
        .flat_map(|l| l.entries.into_iter())
        .collect();
    Ok(entries)
}

fn anilist_media_to_item(canonical_id: &str, m: &AniListMedia) -> MediaItem {
    let media_type = match m.format.as_deref() {
        Some("MOVIE") => MediaType::Movies,
        Some("MUSIC") => MediaType::Music,
        _ => MediaType::Series,
    };
    let titles = m.title.as_ref();
    let english = titles.and_then(|t| t.english.as_deref());
    let romaji = titles.and_then(|t| t.romaji.as_deref());
    let native = titles.and_then(|t| t.native.as_deref());
    let title = english
        .or(romaji)
        .or(native)
        .unwrap_or("Unknown")
        .to_string();
    let original = if english.is_some() && romaji != english {
        romaji.map(ToString::to_string)
    } else {
        native.map(ToString::to_string)
    };
    let year = m
        .season_year
        .or_else(|| m.start_date.as_ref().and_then(|d| d.year))
        .unwrap_or(0);
    let mut duration = m.duration.unwrap_or(0);
    if media_type == MediaType::Music && duration > 0 && duration < 30 {
        duration *= 60;
    }
    let image = m
        .cover_image
        .as_ref()
        .and_then(|c| c.large.clone().or_else(|| c.extra_large.clone()))
        .unwrap_or_else(|| "logo.png".to_string());
    let creator = m
        .studios
        .as_ref()
        .and_then(|s| s.nodes.first())
        .map(|s| s.name.clone())
        .unwrap_or_default();
    let description = m
        .description
        .as_deref()
        .unwrap_or("")
        .replace("<br>", " ")
        .replace("<br/>", " ")
        .replace('\n', " ")
        .trim()
        .to_string();

    let mut tags = Vec::new();
    let mut tag_weights = BTreeMap::new();
    for t in &m.tags {
        if t.is_media_spoiler.unwrap_or(false) {
            continue;
        }
        let key = t.name.to_lowercase();
        let weight = (t.rank.unwrap_or(0) as f64 / 100.0).max(0.05);
        tags.push(key.clone());
        tag_weights.insert(key, weight);
    }

    MediaItem {
        id: canonical_id.to_string(),
        media_type,
        title,
        original,
        year,
        duration,
        creator,
        genres: m.genres.clone(),
        tags,
        description,
        image,
        tag_weights,
        genre_weights: BTreeMap::new(),
        extra_creators: Vec::new(),
        relations: Vec::new(),
    }
}

fn validate_profile_name(name: Option<&str>) -> Result<String, AppError> {
    let trimmed = name.map(str::trim).unwrap_or("");
    let len = trimmed.chars().count();
    if !(1..=40).contains(&len) {
        return Err(AppError::InvalidProfileName);
    }
    Ok(trimmed.to_string())
}

#[derive(Clone, Copy)]
enum CollectionList {
    Saved,
    Seen,
}

fn unique_genres(catalog: &[MediaItem]) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut genres = Vec::new();
    for item in catalog {
        for g in &item.genres {
            if seen.insert(g.clone()) {
                genres.push(g.clone());
            }
        }
    }
    genres.sort();
    genres
}

fn unique_creators(catalog: &[MediaItem]) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut creators = Vec::new();
    for item in catalog {
        if seen.insert(item.creator.clone()) {
            creators.push(item.creator.clone());
        }
    }
    creators
}

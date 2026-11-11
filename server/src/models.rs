use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const GENRES: &[&str] = &[
    "Sci-fi",
    "Thriller",
    "Dramat",
    "Komedia",
    "Horror",
    "Akcja",
    "Przygodowy",
    "Kryminał",
    "Sportowy",
    "Muzyczny",
    "Elektronika",
    "Rock",
    "Pop",
    "Indie",
    "Ambient",
    "Soundtrack",
    "Synthpop",
    "Trip-hop",
    "Hip-hop",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MediaType {
    Movies,
    Series,
    Music,
}

impl MediaType {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Movies => "movies",
            Self::Series => "series",
            Self::Music => "music",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RecommendMode {
    Mood,
    Title,
    Taste,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaItem {
    pub id: String,
    #[serde(rename = "type")]
    pub media_type: MediaType,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub original: Option<String>,
    pub year: i32,
    pub duration: i32,
    pub creator: String,
    #[serde(default)]
    pub genres: Vec<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    pub description: String,
    pub image: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicUser {
    pub id: String,
    pub email: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<i64>,
}

#[derive(Debug, Clone)]
pub struct SessionRecord {
    pub token_hash: String,
    pub user_id: String,
    pub email: String,
    pub csrf_token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileSettings {
    #[serde(default)]
    pub compact: bool,
    #[serde(default = "default_true")]
    pub animations: bool,
    #[serde(default)]
    pub hide_seen: bool,
    #[serde(default = "default_font_scale")]
    pub font_scale: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}

const fn default_true() -> bool {
    true
}

const fn default_font_scale() -> f64 {
    1.5
}

impl Default for ProfileSettings {
    fn default() -> Self {
        Self {
            compact: false,
            animations: true,
            hide_seen: false,
            font_scale: default_font_scale(),
            language: None,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecommendationFilters {
    #[serde(default)]
    pub genre: String,
    #[serde(default)]
    pub year: String,
    #[serde(default)]
    pub max_duration: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    pub id: String,
    pub at: String,
    #[serde(rename = "type")]
    pub media_type: MediaType,
    pub mode: RecommendMode,
    #[serde(default)]
    pub query: String,
    #[serde(default)]
    pub seed_id: Option<String>,
    #[serde(default)]
    pub moods: Vec<String>,
    #[serde(default)]
    pub filters: RecommendationFilters,
    #[serde(default)]
    pub result_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub name: String,
    #[serde(default)]
    pub genres: Vec<String>,
    #[serde(default)]
    pub creators: Vec<String>,
    #[serde(default)]
    pub saved: Vec<String>,
    #[serde(default)]
    pub ratings: BTreeMap<String, u8>,
    #[serde(default)]
    pub seen: Vec<String>,
    #[serde(default)]
    pub history: Vec<HistoryEntry>,
    #[serde(default)]
    pub settings: ProfileSettings,
}

impl Profile {
    pub fn empty(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            genres: Vec::new(),
            creators: Vec::new(),
            saved: Vec::new(),
            ratings: BTreeMap::new(),
            seen: Vec::new(),
            history: Vec::new(),
            settings: ProfileSettings::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ReasonDetail {
    SharedVibe {
        #[serde(rename = "seedTitle")]
        seed_title: String,
        tags: Vec<String>,
    },
    SameCreator {
        creator: String,
    },
    MatchesSelection {
        tags: Vec<String>,
    },
    InYourTaste {
        genres: Vec<String>,
    },
    LikedCreator {
        creator: String,
    },
    DiscoveryFallback,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecommendedItem {
    #[serde(flatten)]
    pub item: MediaItem,
    #[serde(rename = "match")]
    pub match_score: u32,
    pub reasons: Vec<String>,
    pub reason_details: Vec<ReasonDetail>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecommendationInput {
    #[serde(rename = "type")]
    pub media_type: MediaType,
    pub mode: RecommendMode,
    #[serde(default)]
    pub query: String,
    #[serde(default)]
    pub seed_id: Option<String>,
    #[serde(default)]
    pub moods: Vec<String>,
    #[serde(default)]
    pub filters: RecommendationFilters,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawRecommendInput {
    #[serde(rename = "type")]
    pub media_type: Option<String>,
    pub mode: Option<String>,
    pub query: Option<serde_json::Value>,
    pub seed_id: Option<serde_json::Value>,
    pub moods: Option<serde_json::Value>,
    pub filters: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegisterInput {
    pub email: Option<String>,
    pub password: Option<String>,
    pub name: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginInput {
    pub email: Option<String>,
    pub password: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsPatch {
    pub compact: Option<serde_json::Value>,
    pub animations: Option<serde_json::Value>,
    pub hide_seen: Option<serde_json::Value>,
    pub font_scale: Option<serde_json::Value>,
    pub language: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfilePatch {
    pub name: Option<serde_json::Value>,
    pub genres: Option<serde_json::Value>,
    pub creators: Option<serde_json::Value>,
    pub settings: Option<SettingsPatch>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ItemIdInput {
    pub id: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RateInput {
    pub id: String,
    pub rating: serde_json::Value,
}

#[derive(Debug, Clone, Serialize)]
pub struct AuthResponse {
    pub user: PublicUser,
    pub csrf: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct SessionResponse {
    pub user: Option<PublicUser>,
    pub csrf: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BootstrapResponse {
    pub catalog: Vec<MediaItem>,
    pub profile: Profile,
    pub user: PublicUser,
    pub genres: Vec<&'static str>,
    pub creators: Vec<String>,
    pub recommendations: Vec<RecommendedItem>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RecommendResponse {
    pub results: Vec<RecommendedItem>,
    pub entry: HistoryEntry,
    pub profile: Profile,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportResponse {
    pub application: &'static str,
    pub version: u32,
    pub exported_at: String,
    pub account: PublicUser,
    pub profile: Profile,
}

#[derive(Debug, Clone, Serialize)]
pub struct HealthResponse {
    pub status: &'static str,
    pub version: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct OkResponse {
    pub ok: bool,
}

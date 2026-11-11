use std::collections::HashSet;

use unicode_normalization::UnicodeNormalization;

use crate::error::AppError;
use crate::models::{
    MediaItem, MediaType, Profile, RawRecommendInput, ReasonDetail, RecommendMode,
    RecommendationFilters, RecommendationInput, RecommendedItem, GENRES,
};

const ALIASES: &[(&str, &[&str])] = &[
    ("mrocz", &["mroczny"]),
    ("thrill", &["Thriller"]),
    ("horror", &["Horror", "straszny"]),
    ("komedi", &["Komedia", "humorystyczny", "lekki"]),
    ("humor", &["Komedia", "humorystyczny"]),
    ("chumor", &["Komedia", "humorystyczny"]),
    ("akcj", &["Akcja", "akcja"]),
    ("kosmo", &["kosmos", "Sci-fi"]),
    ("rocky", &["sport", "boks", "ambicja", "motywacyjny"]),
    ("spokoj", &["spokojny", "refleksyjny"]),
    ("relaks", &["spokojny", "lekki"]),
    ("sci-fi", &["Sci-fi"]),
    ("scifi", &["Sci-fi"]),
    ("energ", &["energetyczny"]),
    ("boks", &["boks", "sport"]),
    ("motywa", &["motywacyjny", "ambicja"]),
    ("zagad", &["zagadkowy"]),
    ("wzrusz", &["emocjonalny"]),
    ("wesol", &["humorystyczny", "lekki"]),
];

const ALLOWED_YEARS: &[&str] = &["2000", "2010", "2020"];
const ALLOWED_DURATIONS: &[&str] = &["50", "120", "150", "240", "300"];

pub fn normalize_text(input: &str) -> String {
    input
        .to_lowercase()
        .replace('ł', "l")
        .nfd()
        .filter(|&c| !('\u{0300}'..='\u{036f}').contains(&c))
        .collect()
}

pub fn search(catalog: &[MediaItem], query: &str) -> Vec<MediaItem> {
    let term = normalize_text(query.trim());
    if term.is_empty() {
        return Vec::new();
    }
    catalog
        .iter()
        .filter(|item| {
            let haystack = normalize_text(&format!(
                "{} {} {}",
                item.title,
                item.original.as_deref().unwrap_or(""),
                item.creator
            ));
            haystack.contains(&term)
        })
        .take(8)
        .cloned()
        .collect()
}

pub fn validate_recommendation(
    raw: RawRecommendInput,
    catalog: &[MediaItem],
) -> Result<RecommendationInput, AppError> {
    let media_type = match raw.media_type.as_deref() {
        Some("movies") => MediaType::Movies,
        Some("series") => MediaType::Series,
        Some("music") => MediaType::Music,
        _ => return Err(AppError::InvalidRecommendTarget),
    };

    let mode = match raw.mode.as_deref() {
        Some("mood") => RecommendMode::Mood,
        Some("title") => RecommendMode::Title,
        Some("taste") => RecommendMode::Taste,
        _ => return Err(AppError::InvalidRecommendTarget),
    };

    let query = match raw.query {
        None => String::new(),
        Some(serde_json::Value::String(s)) if s.chars().count() <= 500 => s,
        _ => return Err(AppError::QueryTooLong),
    };

    let moods = match raw.moods {
        None => Vec::new(),
        Some(serde_json::Value::Array(arr)) if arr.len() <= 10 => arr
            .into_iter()
            .map(|v| match v {
                serde_json::Value::String(s) if s.chars().count() <= 40 => Ok(s),
                _ => Err(AppError::InvalidMoods),
            })
            .collect::<Result<Vec<_>, _>>()?,
        _ => return Err(AppError::InvalidMoods),
    };

    let filters = match raw.filters {
        None | Some(serde_json::Value::Null) => RecommendationFilters::default(),
        Some(serde_json::Value::Object(map)) => {
            let genre = match map.get("genre") {
                None | Some(serde_json::Value::Null) => String::new(),
                Some(serde_json::Value::String(s)) => {
                    if !s.is_empty() && !GENRES.contains(&s.as_str()) {
                        return Err(AppError::UnknownGenre);
                    }
                    s.clone()
                }
                _ => return Err(AppError::InvalidFilters),
            };
            let year = parse_filter_choice(map.get("year"), ALLOWED_YEARS)?;
            let max_duration =
                parse_filter_choice(map.get("maxDuration"), ALLOWED_DURATIONS)?;
            RecommendationFilters {
                genre,
                year,
                max_duration,
            }
        }
        _ => return Err(AppError::InvalidFilters),
    };

    let seed_id = match raw.seed_id {
        Some(serde_json::Value::String(s)) if !s.is_empty() => Some(s),
        _ => None,
    };

    if mode == RecommendMode::Title && !catalog.is_empty() {
        let seed_exists = seed_id
            .as_deref()
            .is_some_and(|id| catalog.iter().any(|item| item.id == id));
        if !seed_exists && search(catalog, &query).is_empty() {
            return Err(AppError::SeedRequired);
        }
    }

    Ok(RecommendationInput {
        media_type,
        mode,
        query,
        seed_id,
        moods,
        filters,
    })
}

fn parse_filter_choice(
    value: Option<&serde_json::Value>,
    allowed: &[&str],
) -> Result<String, AppError> {
    let raw = match value {
        None | Some(serde_json::Value::Null) => String::new(),
        Some(serde_json::Value::String(s)) => s.clone(),
        Some(serde_json::Value::Number(n)) => n.to_string(),
        _ => return Err(AppError::InvalidFilters),
    };
    if !raw.is_empty() && !allowed.contains(&raw.as_str()) {
        return Err(AppError::InvalidFilters);
    }
    Ok(raw)
}

pub fn recommend(
    catalog: &[MediaItem],
    input: &RecommendationInput,
    profile: &Profile,
) -> Vec<RecommendedItem> {
    let found_from_query = if input.mode == RecommendMode::Title {
        search(catalog, &input.query).into_iter().next()
    } else {
        None
    };

    let seed = input
        .seed_id
        .as_deref()
        .and_then(|id| catalog.iter().find(|item| item.id == id))
        .or(found_from_query.as_ref());

    let words = normalize_text(&input.query);
    let mut wanted: HashSet<String> = input.moods.iter().cloned().collect();

    for &(key, tags) in ALIASES {
        if words.contains(key) {
            for &tag in tags {
                wanted.insert(tag.to_string());
            }
        }
    }
    for &genre in GENRES {
        if words.contains(&normalize_text(genre)) {
            wanted.insert(genre.to_string());
        }
    }

    let wanted_normalized: Vec<String> = wanted.iter().map(|w| normalize_text(w)).collect();
    let seed_tags: Vec<&str> = seed
        .map(|s| {
            s.genres
                .iter()
                .chain(s.tags.iter())
                .map(String::as_str)
                .collect()
        })
        .unwrap_or_default();

    let liked: Vec<&MediaItem> = profile
        .ratings
        .iter()
        .filter(|(_, &rating)| rating >= 4)
        .filter_map(|(id, _)| catalog.iter().find(|item| &item.id == id))
        .collect();

    let min_year = input.filters.year.parse::<i32>().ok();
    let max_duration = input.filters.max_duration.parse::<i32>().ok();

    let mut results: Vec<RecommendedItem> = catalog
        .iter()
        .filter(|item| {
            item.media_type == input.media_type
                && seed.is_none_or(|s| s.id != item.id)
                && (input.filters.genre.is_empty()
                    || item.genres.contains(&input.filters.genre))
                && min_year.is_none_or(|y| item.year >= y)
                && max_duration.is_none_or(|d| item.duration <= d)
                && (!profile.settings.hide_seen || !profile.seen.contains(&item.id))
        })
        .map(|item| {
            let labels: Vec<&str> = item
                .genres
                .iter()
                .chain(item.tags.iter())
                .map(String::as_str)
                .collect();

            let mut points: u32 = 0;
            let mut reasons = Vec::new();
            let mut reason_details = Vec::new();

            if let Some(seed_item) = seed {
                let common: Vec<String> = labels
                    .iter()
                    .filter(|label| seed_tags.contains(label))
                    .map(|s| (*s).to_string())
                    .collect();
                points += (common.len() as u32) * 6;
                if !common.is_empty() {
                    let preview: Vec<String> = common.iter().take(2).cloned().collect();
                    reasons.push(format!(
                        "Wspólny klimat z „{}”: {}.",
                        seed_item.title,
                        preview
                            .iter()
                            .map(|s| s.to_lowercase())
                            .collect::<Vec<_>>()
                            .join(", ")
                    ));
                    reason_details.push(ReasonDetail::SharedVibe {
                        seed_title: seed_item.title.clone(),
                        tags: preview,
                    });
                }
                if item.creator == seed_item.creator {
                    points += 10;
                    reasons.push(format!("Ten sam twórca: {}.", item.creator));
                    reason_details.push(ReasonDetail::SameCreator {
                        creator: item.creator.clone(),
                    });
                }
            }

            let mood_matches: Vec<String> = labels
                .iter()
                .filter(|label| {
                    let norm = normalize_text(label);
                    wanted_normalized.iter().any(|w| w == &norm)
                })
                .map(|s| (*s).to_string())
                .collect();
            points += (mood_matches.len() as u32) * 9;
            if !mood_matches.is_empty() {
                let preview: Vec<String> = mood_matches.iter().take(2).cloned().collect();
                reasons.push(format!(
                    "Pasuje do Twojego wyboru: {}.",
                    preview
                        .iter()
                        .map(|s| s.to_lowercase())
                        .collect::<Vec<_>>()
                        .join(", ")
                ));
                reason_details.push(ReasonDetail::MatchesSelection { tags: preview });
            }

            if input.mode == RecommendMode::Taste || (seed.is_none() && wanted.is_empty()) {
                let common_genres: Vec<String> = item
                    .genres
                    .iter()
                    .filter(|g| profile.genres.contains(g))
                    .cloned()
                    .collect();
                points += (common_genres.len() as u32) * 7;
                if !common_genres.is_empty() {
                    reasons.push(format!("W Twoim guście: {}.", common_genres.join(", ")));
                    reason_details.push(ReasonDetail::InYourTaste {
                        genres: common_genres,
                    });
                }
                if profile.creators.contains(&item.creator) {
                    points += 9;
                    reasons.push(format!("Lubisz twórcę: {}.", item.creator));
                    reason_details.push(ReasonDetail::LikedCreator {
                        creator: item.creator.clone(),
                    });
                }
                let liked_bonus: usize = liked
                    .iter()
                    .map(|l| item.tags.iter().filter(|t| l.tags.contains(t)).count())
                    .sum();
                points += liked_bonus as u32;
            }

            if reasons.is_empty() {
                reasons.push(
                    "Propozycja do odkrycia poza Twoimi najczęstszymi wyborami.".to_string(),
                );
                reason_details.push(ReasonDetail::DiscoveryFallback);
            }

            RecommendedItem {
                item: item.clone(),
                match_score: points,
                reasons,
                reason_details,
            }
        })
        .collect();

    results.sort_by(|a, b| {
        b.match_score
            .cmp(&a.match_score)
            .then_with(|| normalize_text(&a.item.title).cmp(&normalize_text(&b.item.title)))
            .then_with(|| a.item.title.cmp(&b.item.title))
    });

    results
}

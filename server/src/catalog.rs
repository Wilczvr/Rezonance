use std::collections::{HashMap, HashSet};

use unicode_normalization::UnicodeNormalization;

use crate::error::AppError;
use crate::models::{
    MediaItem, MediaType, Profile, RawRecommendInput, ReasonDetail, RecommendMode,
    RecommendationFilters, RecommendationInput, RecommendedItem,
};

const ALIASES: &[(&str, &[&str])] = &[
    ("mrocz", &["mroczny", "dark", "noir", "psychological", "gore", "tragedy"]),
    ("thrill", &["Thriller", "thriller", "suspense"]),
    ("horror", &["Horror", "horror", "straszny", "gore"]),
    ("komedi", &["Komedia", "Comedy", "comedy", "humorystyczny", "lekki", "parody"]),
    ("humor", &["Komedia", "Comedy", "humorystyczny"]),
    ("chumor", &["Komedia", "Comedy", "humorystyczny"]),
    ("akcj", &["Akcja", "Action", "akcja", "action"]),
    ("kosmo", &["kosmos", "Sci-fi", "Sci-Fi", "Science Fiction", "space"]),
    ("rocky", &["sport", "Sports", "boks", "ambicja", "motywacyjny"]),
    ("spokoj", &["spokojny", "refleksyjny", "iyashikei", "slice of life"]),
    ("relaks", &["spokojny", "lekki", "iyashikei", "slice of life"]),
    ("lekki", &["lekki", "Comedy", "slice of life", "iyashikei", "relaxing"]),
    ("sci-fi", &["Sci-fi", "Sci-Fi", "Science Fiction"]),
    ("scifi", &["Sci-fi", "Sci-Fi", "Science Fiction"]),
    ("energ", &["energetyczny", "Action", "Sports", "fast-paced"]),
    ("boks", &["boks", "sport", "Sports"]),
    ("motywa", &["motywacyjny", "ambicja"]),
    ("zagad", &["zagadkowy", "Mystery", "mystery", "Thriller", "psychological", "detective"]),
    ("wzrusz", &["emocjonalny", "Drama", "Romance", "tragedy"]),
    ("emocjonal", &["emocjonalny", "Drama", "Romance", "tragedy"]),
    ("wesol", &["humorystyczny", "lekki", "Comedy"]),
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
                    if !s.is_empty()
                        && !catalog.iter().any(|item| item.genres.iter().any(|g| g == s))
                    {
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
    let mood_haystack = format!(
        "{} {}",
        words,
        input
            .moods
            .iter()
            .map(|m| normalize_text(m))
            .collect::<Vec<_>>()
            .join(" ")
    );

    for &(key, tags) in ALIASES {
        if mood_haystack.contains(key) {
            for &tag in tags {
                wanted.insert(tag.to_string());
            }
        }
    }
    for token in words
        .split(|c: char| !c.is_alphanumeric() && c != '-')
        .filter(|w| w.chars().count() >= 3)
    {
        wanted.insert(token.to_string());
    }
    for item in catalog {
        for genre in &item.genres {
            if words.contains(&normalize_text(genre)) {
                wanted.insert(genre.clone());
            }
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

    let item_vecs: HashMap<&str, HashMap<String, f64>> = {
        let idf = build_idf(catalog);
        catalog
            .iter()
            .map(|item| (item.id.as_str(), build_item_vec(item, &idf)))
            .collect()
    };
    let idf = build_idf(catalog);
    let user_vec = build_user_profile_vec(catalog, &item_vecs, profile, &idf);
    let seed_vec = seed.and_then(|s| item_vecs.get(s.id.as_str()));

    let mut query_vec: HashMap<String, f64> = HashMap::new();
    for w in &wanted_normalized {
        let gk = format!("g:{w}");
        if let Some(&w_idf) = idf.get(&gk) {
            *query_vec.entry(gk).or_insert(0.0) += 1.4 * w_idf;
        }
        let tk = format!("t:{w}");
        if let Some(&w_idf) = idf.get(&tk) {
            *query_vec.entry(tk).or_insert(0.0) += 1.0 * w_idf;
        }
    }
    l2_normalize(&mut query_vec);

    let min_year = input.filters.year.parse::<i32>().ok();
    let max_duration = input.filters.max_duration.parse::<i32>().ok();

    let mut scored: Vec<(f64, usize, RecommendedItem)> = catalog
        .iter()
        .filter(|item| {
            let exclude_known = if input.mode == RecommendMode::Taste {
                profile.seen.contains(&item.id)
                    || profile.saved.contains(&item.id)
                    || profile.ratings.contains_key(&item.id)
            } else {
                profile.settings.hide_seen && profile.seen.contains(&item.id)
            };

            item.media_type == input.media_type
                && seed.is_none_or(|s| s.id != item.id)
                && (input.filters.genre.is_empty()
                    || item.genres.contains(&input.filters.genre))
                && min_year.is_none_or(|y| item.year >= y)
                && max_duration.is_none_or(|d| item.duration <= d)
                && !exclude_known
        })
        .map(|item| {
            let labels: Vec<&str> = item
                .genres
                .iter()
                .chain(item.tags.iter())
                .map(String::as_str)
                .collect();

            let cand_vec = &item_vecs[item.id.as_str()];
            let mut reasons = Vec::new();
            let mut reason_details = Vec::new();

            let raw_sim = if let (RecommendMode::Title, Some(seed_item), Some(s_vec)) =
                (input.mode, seed, seed_vec)
            {
                let common: Vec<String> = labels
                    .iter()
                    .filter(|label| seed_tags.contains(label))
                    .map(|s| (*s).to_string())
                    .collect();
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

                let shares_creator = (!item.creator.is_empty() && item.creator == seed_item.creator)
                    || (!item.extra_creators.is_empty()
                        && item
                            .extra_creators
                            .iter()
                            .any(|c| seed_item.extra_creators.contains(c) || c == &seed_item.creator));
                if shares_creator {
                    reasons.push(format!("Ten sam twórca: {}.", item.creator));
                    reason_details.push(ReasonDetail::SameCreator {
                        creator: item.creator.clone(),
                    });
                }

                let mut sim = cosine_dot(cand_vec, s_vec);
                if !seed_item.relations.is_empty()
                    && item.relations.iter().any(|r| seed_item.relations.contains(r))
                {
                    sim += 0.08;
                }
                sim
            } else if input.mode == RecommendMode::Mood || !wanted_normalized.is_empty() {
                let mood_matches: Vec<String> = labels
                    .iter()
                    .filter(|label| {
                        let norm = normalize_text(label);
                        wanted_normalized.iter().any(|w| w == &norm)
                    })
                    .map(|s| (*s).to_string())
                    .collect();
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
                cosine_dot(cand_vec, &query_vec)
            } else {
                let common_genres: Vec<String> = item
                    .genres
                    .iter()
                    .filter(|g| profile.genres.contains(g))
                    .cloned()
                    .collect();
                if !common_genres.is_empty() {
                    reasons.push(format!("W Twoim guście: {}.", common_genres.join(", ")));
                    reason_details.push(ReasonDetail::InYourTaste {
                        genres: common_genres,
                    });
                }
                if profile.creators.contains(&item.creator)
                    || item
                        .extra_creators
                        .iter()
                        .any(|c| profile.creators.contains(c))
                {
                    reasons.push(format!("Lubisz twórcę: {}.", item.creator));
                    reason_details.push(ReasonDetail::LikedCreator {
                        creator: item.creator.clone(),
                    });
                }

                let sim = cosine_dot(cand_vec, &user_vec);
                if reasons.is_empty() && sim > 0.02 {
                    let mut top_tags: Vec<(&str, f64)> = item
                        .tags
                        .iter()
                        .filter_map(|t| {
                            let key = format!("t:{}", normalize_text(t));
                            let contrib = cand_vec.get(&key)? * user_vec.get(&key)?;
                            (contrib > 0.0).then_some((t.as_str(), contrib))
                        })
                        .collect();
                    top_tags.sort_by(|a, b| b.1.total_cmp(&a.1));
                    let preview: Vec<String> =
                        top_tags.into_iter().take(2).map(|(t, _)| t.to_string()).collect();
                    if !preview.is_empty() {
                        reasons.push(format!(
                            "Pasuje do Twojego wyboru: {}.",
                            preview.join(", ")
                        ));
                        reason_details.push(ReasonDetail::MatchesSelection { tags: preview });
                    }
                }
                sim
            };

            let match_score = if raw_sim > 0.0 {
                (raw_sim.clamp(0.0, 1.0) * 100.0).round().max(1.0) as u32
            } else {
                0
            };

            if reasons.is_empty() {
                reasons.push(
                    "Propozycja do odkrycia poza Twoimi najczęstszymi wyborami.".to_string(),
                );
                reason_details.push(ReasonDetail::DiscoveryFallback);
            }

            let richness = usize::from(item.image != "logo.png") * 4
                + item.tags.len().min(10)
                + usize::from(item.year >= 2000);

            (
                raw_sim,
                richness,
                RecommendedItem {
                    item: item.clone(),
                    match_score,
                    reasons,
                    reason_details,
                },
            )
        })
        .collect();

    scored.sort_by(|a, b| {
        b.2.match_score
            .cmp(&a.2.match_score)
            .then_with(|| b.0.total_cmp(&a.0))
            .then_with(|| b.1.cmp(&a.1))
            .then_with(|| normalize_text(&a.2.item.title).cmp(&normalize_text(&b.2.item.title)))
            .then_with(|| a.2.item.title.cmp(&b.2.item.title))
    });

    scored.into_iter().map(|(_, _, item)| item).collect()
}

fn build_idf(catalog: &[MediaItem]) -> HashMap<String, f64> {
    let mut df: HashMap<String, usize> = HashMap::new();
    let n = catalog.len().max(1) as f64;
    for item in catalog {
        let mut seen = HashSet::new();
        for g in &item.genres {
            let key = format!("g:{}", normalize_text(g));
            if seen.insert(key.clone()) {
                *df.entry(key).or_insert(0) += 1;
            }
        }
        for t in &item.tags {
            let key = format!("t:{}", normalize_text(t));
            if seen.insert(key.clone()) {
                *df.entry(key).or_insert(0) += 1;
            }
        }
        for c in std::iter::once(&item.creator).chain(item.extra_creators.iter()) {
            if c.is_empty() {
                continue;
            }
            let key = format!("c:{}", normalize_text(c));
            if seen.insert(key.clone()) {
                *df.entry(key).or_insert(0) += 1;
            }
        }
    }
    df.into_iter()
        .map(|(k, count)| (k, (1.0 + n / (1.0 + count as f64)).ln()))
        .collect()
}

fn build_item_vec(item: &MediaItem, idf: &HashMap<String, f64>) -> HashMap<String, f64> {
    let mut vec = HashMap::new();
    for g in &item.genres {
        let key = format!("g:{}", normalize_text(g));
        let w = item.genre_weights.get(g).copied().unwrap_or(1.0);
        let factor = idf.get(&key).copied().unwrap_or(1.0);
        *vec.entry(key).or_insert(0.0) += 1.4 * w * factor;
    }
    for t in &item.tags {
        let key = format!("t:{}", normalize_text(t));
        let w = item.tag_weights.get(t).copied().unwrap_or(0.9);
        let factor = idf.get(&key).copied().unwrap_or(1.0);
        *vec.entry(key).or_insert(0.0) += w * factor;
    }
    let mut seen_creators = HashSet::new();
    for c in std::iter::once(&item.creator).chain(item.extra_creators.iter()) {
        if c.is_empty() {
            continue;
        }
        let key = format!("c:{}", normalize_text(c));
        if seen_creators.insert(key.clone()) {
            let factor = idf.get(&key).copied().unwrap_or(1.0);
            *vec.entry(key).or_insert(0.0) += 1.5 * factor;
        }
    }
    l2_normalize(&mut vec);
    vec
}

fn build_user_profile_vec(
    catalog: &[MediaItem],
    item_vecs: &HashMap<&str, HashMap<String, f64>>,
    profile: &Profile,
    idf: &HashMap<String, f64>,
) -> HashMap<String, f64> {
    let mut vec: HashMap<String, f64> = HashMap::new();

    for g in &profile.genres {
        let key = format!("g:{}", normalize_text(g));
        let factor = idf.get(&key).copied().unwrap_or(1.0);
        *vec.entry(key).or_insert(0.0) += 1.8 * factor;
    }
    for c in &profile.creators {
        let key = format!("c:{}", normalize_text(c));
        let factor = idf.get(&key).copied().unwrap_or(1.0);
        *vec.entry(key).or_insert(0.0) += 2.2 * factor;
    }

    for (id, &rating) in &profile.ratings {
        let weight = match rating {
            5 => 1.5,
            4 => 0.8,
            2 => -0.7,
            1 => -1.4,
            _ => 0.0,
        };
        if weight == 0.0 {
            continue;
        }
        if let Some(ivec) = item_vecs.get(id.as_str()) {
            for (k, &v) in ivec {
                *vec.entry(k.clone()).or_insert(0.0) += weight * v;
            }
        }
    }

    for id in &profile.saved {
        if profile.ratings.contains_key(id) {
            continue;
        }
        if let Some(ivec) = item_vecs.get(id.as_str()) {
            for (k, &v) in ivec {
                *vec.entry(k.clone()).or_insert(0.0) += 0.4 * v;
            }
        }
    }

    let _ = catalog;
    l2_normalize(&mut vec);
    vec
}

fn l2_normalize(vec: &mut HashMap<String, f64>) {
    let norm: f64 = vec.values().map(|v| v * v).sum::<f64>().sqrt();
    if norm > 0.0 {
        for v in vec.values_mut() {
            *v /= norm;
        }
    }
}

fn cosine_dot(a: &HashMap<String, f64>, b: &HashMap<String, f64>) -> f64 {
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    let (small, large) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    small
        .iter()
        .filter_map(|(k, &v)| large.get(k).map(|&other| v * other))
        .sum()
}

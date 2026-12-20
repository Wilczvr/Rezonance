use std::collections::BTreeMap;

use axum::{
    body::Body,
    http::{header, Request, StatusCode},
};
use chrono::Utc;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;

use rezonance_server::{
    build_router,
    catalog::{normalize_text, recommend, search},
    models::{
        MediaItem, MediaType, Profile, RecommendMode, RecommendationFilters, RecommendationInput,
    },
    AppService, Database, HttpConfig,
};

fn make_item(
    id: &str,
    media_type: MediaType,
    title: &str,
    original: Option<&str>,
    year: i32,
    duration: i32,
    creator: &str,
    genres: &[&str],
    tags: &[&str],
    description: &str,
) -> MediaItem {
    MediaItem {
        id: id.into(),
        media_type,
        title: title.into(),
        original: original.map(Into::into),
        year,
        duration,
        creator: creator.into(),
        genres: genres.iter().map(|s| (*s).into()).collect(),
        tags: tags.iter().map(|s| (*s).into()).collect(),
        description: description.into(),
        image: "logo.png".into(),
        tag_weights: BTreeMap::new(),
        genre_weights: BTreeMap::new(),
        extra_creators: Vec::new(),
        relations: Vec::new(),
    }
}

fn sample_catalog() -> Vec<MediaItem> {
    vec![
        make_item(
            "mov-dune",
            MediaType::Movies,
            "Diuna",
            Some("Dune"),
            2021,
            155,
            "Denis Villeneuve",
            &["Sci-fi", "Przygodowy"],
            &["kosmos", "mroczny", "epicki"],
            "Kosmiczna podróż na pustynną planetę Arrakis.",
        ),
        make_item(
            "mov-arrival",
            MediaType::Movies,
            "Nowy początek",
            Some("Arrival"),
            2016,
            116,
            "Denis Villeneuve",
            &["Sci-fi", "Dramat"],
            &["kosmos", "refleksyjny", "emocjonalny"],
            "Językoznawczyni próbuje zrozumieć obcych.",
        ),
        make_item(
            "mov-nice-guys",
            MediaType::Movies,
            "Nice Guys. Równi goście",
            Some("The Nice Guys"),
            2016,
            116,
            "Shane Black",
            &["Komedia", "Kryminał"],
            &["lekki", "humorystyczny"],
            "Para detektywów w latach 70.",
        ),
        make_item(
            "mus-time",
            MediaType::Music,
            "Time",
            None,
            2010,
            275,
            "Hans Zimmer",
            &["Soundtrack", "Ambient"],
            &["refleksyjny", "emocjonalny"],
            "Motyw przewodni z Incepcji.",
        ),
    ]
}
async fn seed_catalog(db: &Database) {
    let now = Utc::now().timestamp_millis();
    db.run(move |conn| {
        for item in sample_catalog() {
            Database::upsert_media_sync(conn, &item, now)?;
        }
        Ok(())
    })
    .await
    .unwrap();
}

async fn read_json(res: axum::response::Response) -> (StatusCode, Value) {
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let json: Value = serde_json::from_slice(&bytes).unwrap();
    (status, json)
}

#[test]
fn polish_normalization_and_search_work() {
    assert_eq!(normalize_text("Łódź Żółć ŚĆŹ"), "lodz zolc scz");
    let catalog = sample_catalog();
    let hits = search(&catalog, "nowy poczatek");
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].id, "mov-arrival");
}

#[test]
fn recommendation_scores_seed_creator_and_aliases() {
    let catalog = sample_catalog();
    let mut profile = Profile::empty("Tester");
    profile.genres.push("Sci-fi".into());
    profile.ratings.insert("mov-arrival".into(), 5);

    let res = recommend(
        &catalog,
        &RecommendationInput {
            media_type: MediaType::Movies,
            mode: RecommendMode::Title,
            query: String::new(),
            seed_id: Some("mov-dune".into()),
            moods: vec![],
            filters: RecommendationFilters::default(),
        },
        &profile,
    );
    assert_eq!(res.len(), 2);
    assert_eq!(res[0].item.id, "mov-arrival");
    assert!(res[0].match_score > res[1].match_score);

    let mood_res = recommend(
        &catalog,
        &RecommendationInput {
            media_type: MediaType::Movies,
            mode: RecommendMode::Mood,
            query: "coś w kosmos".into(),
            seed_id: None,
            moods: vec![],
            filters: RecommendationFilters::default(),
        },
        &profile,
    );
    let top_two: Vec<&str> = mood_res.iter().take(2).map(|r| r.item.id.as_str()).collect();
    assert!(top_two.contains(&"mov-dune"));
    assert!(top_two.contains(&"mov-arrival"));
    assert!(mood_res[0].match_score > 0 && mood_res[1].match_score > 0);
    assert_eq!(mood_res[2].item.id, "mov-nice-guys");
    assert_eq!(mood_res[2].match_score, 0);

    let taste_res = recommend(
        &catalog,
        &RecommendationInput {
            media_type: MediaType::Movies,
            mode: RecommendMode::Taste,
            query: String::new(),
            seed_id: None,
            moods: vec![],
            filters: RecommendationFilters::default(),
        },
        &profile,
    );
    // mov-arrival is already rated, so Taste recommends mov-dune (same director & Sci-fi) instead of echoing mov-arrival
    assert_eq!(taste_res[0].item.id, "mov-dune");
}

#[test]
fn recommendation_penalizes_disliked_items_and_uses_saved_signal() {
    let mut catalog = sample_catalog();
    catalog.push(make_item(
        "mov-slapstick",
        MediaType::Movies,
        "Głupi film",
        None,
        2019,
        95,
        "Slapstick Director",
        &["Komedia"],
        &["humorystyczny", "lekki"],
        "Komedia slapstickowa.",
    ));
    catalog.push(make_item(
        "mov-space-epic",
        MediaType::Movies,
        "Gwiezdna Odyseja",
        None,
        2022,
        140,
        "Other Director",
        &["Sci-fi"],
        &["kosmos", "epicki"],
        "Podróż kosmiczna.",
    ));

    let mut profile = Profile::empty("Tester");
    // Dislike mov-nice-guys (Komedia, humorystyczny, lekki) -> mov-slapstick should sink below neutral
    profile.ratings.insert("mov-nice-guys".into(), 1);
    // Saved mov-dune (Sci-fi, kosmos, epicki) -> mov-space-epic should rise to top
    profile.saved.push("mov-dune".into());

    let taste_res = recommend(
        &catalog,
        &RecommendationInput {
            media_type: MediaType::Movies,
            mode: RecommendMode::Taste,
            query: String::new(),
            seed_id: None,
            moods: vec![],
            filters: RecommendationFilters::default(),
        },
        &profile,
    );

    let space_pos = taste_res
        .iter()
        .position(|r| r.item.id == "mov-space-epic")
        .unwrap();
    let slapstick_pos = taste_res
        .iter()
        .position(|r| r.item.id == "mov-slapstick")
        .unwrap();
    assert!(space_pos < slapstick_pos);
    assert!(taste_res[space_pos].match_score > 0);
    assert_eq!(taste_res[slapstick_pos].match_score, 0);
}

#[tokio::test]
async fn local_profile_and_api_flow_over_http() {
    let db = Database::open_in_memory().unwrap();
    seed_catalog(&db).await;
    let service = AppService::new(db);
    let config = HttpConfig::for_local_port(4175, None, None).unwrap();
    let app = build_router(service, config);

    // Health
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/health")
                .header(header::HOST, "127.0.0.1:4175")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let (status, body) = read_json(res).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "ok");

    // Mutating request without Origin/X-Rezonance-Client is rejected with 403
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PATCH")
                .uri("/api/profile")
                .header(header::HOST, "127.0.0.1:4175")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json!({ "name": "Ala" }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::FORBIDDEN);

    // Bootstrap works immediately without login/session
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/bootstrap")
                .header(header::HOST, "127.0.0.1:4175")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let (status, boot_body) = read_json(res).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(boot_body["profile"]["name"], "Mój profil");
    assert_eq!(boot_body["catalog"].as_array().unwrap().len(), 4);

    // Profile patch with valid Origin + X-Rezonance-Client succeeds
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PATCH")
                .uri("/api/profile")
                .header(header::HOST, "127.0.0.1:4175")
                .header(header::ORIGIN, "http://127.0.0.1:4175")
                .header("x-rezonance-client", "web")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "name": "Ala",
                        "genres": ["Sci-fi"],
                        "settings": { "fontScale": 1.63, "compact": true }
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let (status, patch_body) = read_json(res).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(patch_body["name"], "Ala");
    assert_eq!(patch_body["genres"][0], "Sci-fi");
    assert_eq!(patch_body["settings"]["compact"], true);
    assert!((patch_body["settings"]["fontScale"].as_f64().unwrap() - 1.65).abs() < 1e-6);

    // Toggle saved, seen, and rating
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/saved")
                .header(header::HOST, "127.0.0.1:4175")
                .header(header::ORIGIN, "http://127.0.0.1:4175")
                .header("x-rezonance-client", "web")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json!({ "id": "mov-dune" }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    let (status, saved_body) = read_json(res).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(saved_body["saved"][0], "mov-dune");

    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/ratings")
                .header(header::HOST, "127.0.0.1:4175")
                .header(header::ORIGIN, "http://127.0.0.1:4175")
                .header("x-rezonance-client", "web")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json!({ "id": "mov-dune", "rating": 5 }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    let (status, rated_body) = read_json(res).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(rated_body["ratings"]["mov-dune"], 5);

    // Recommend updates history
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/recommend")
                .header(header::HOST, "127.0.0.1:4175")
                .header(header::ORIGIN, "http://127.0.0.1:4175")
                .header("x-rezonance-client", "web")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "type": "movies",
                        "mode": "mood",
                        "query": "mroczny kosmos",
                        "moods": ["mroczny"],
                        "filters": {}
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let (status, rec_body) = read_json(res).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(rec_body["profile"]["history"].as_array().unwrap().len(), 1);
    assert_eq!(rec_body["results"][0]["id"], "mov-dune");

    // Export returns local profile without account metadata
    let res = app
        .oneshot(
            Request::builder()
                .uri("/api/export")
                .header(header::HOST, "127.0.0.1:4175")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let (status, export_body) = read_json(res).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(export_body["profile"]["name"], "Ala");
    assert!(export_body.get("account").is_none());
}

#[tokio::test]
async fn weighted_item_features_and_dynamic_genres_work() {
    let db = Database::open_in_memory().unwrap();
    let now = Utc::now().timestamp_millis();

    let mut heavy = make_item(
        "ani-steins",
        MediaType::Series,
        "Steins;Gate",
        None,
        2011,
        24,
        "White Fox",
        &["Sci-Fi", "Psychological"],
        &["time travel", "thriller"],
        "Time travel thriller.",
    );
    heavy.tag_weights.insert("time travel".into(), 0.95);
    heavy.tag_weights.insert("thriller".into(), 0.85);
    heavy.image = "https://s4.anilist.co/file/anilistcdn/media/anime/cover/large/steins.jpg".into();

    let mut light = make_item(
        "ani-other",
        MediaType::Series,
        "Other Show",
        None,
        2020,
        24,
        "Studio B",
        &["Comedy"],
        &["time travel"],
        "Light comedy with minor time travel.",
    );
    light.tag_weights.insert("time travel".into(), 0.2);

    db.run(move |conn| {
        Database::upsert_media_sync(conn, &heavy, now)?;
        Database::upsert_media_sync(conn, &light, now)?;
        Ok(())
    })
    .await
    .unwrap();

    let service = AppService::new(db);
    let boot = service.bootstrap().await.unwrap();
    assert_eq!(boot.genres, vec!["Comedy", "Psychological", "Sci-Fi"]);
    assert_eq!(boot.catalog.len(), 2);

    let rec = service
        .recommend(rezonance_server::models::RawRecommendInput {
            media_type: Some("series".into()),
            mode: Some("mood".into()),
            query: Some(serde_json::json!("thriller")),
            seed_id: None,
            moods: None,
            filters: None,
        })
        .await
        .unwrap();
    assert_eq!(rec.results[0].item.id, "ani-steins");
    assert!(rec.results[0].match_score > rec.results[1].match_score);
}

#[tokio::test]
async fn migrates_legacy_account_database_to_local_profile() {
    let mut db_path = std::env::temp_dir();
    db_path.push(format!("rezonance-migration-test-{}.sqlite", std::process::id()));
    let _ = std::fs::remove_file(&db_path);

    {
        let conn = rusqlite::Connection::open(&db_path).unwrap();
        conn.execute_batch(
            "CREATE TABLE users (id TEXT PRIMARY KEY, email TEXT NOT NULL, password_hash TEXT NOT NULL, created_at INTEGER NOT NULL);
             CREATE TABLE profiles (user_id TEXT PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE, data TEXT NOT NULL, updated_at INTEGER NOT NULL);
             CREATE TABLE sessions (token_hash TEXT PRIMARY KEY, user_id TEXT NOT NULL, csrf_token TEXT NOT NULL, created_at INTEGER NOT NULL, expires_at INTEGER NOT NULL);
             CREATE TABLE auth_attempts (key TEXT PRIMARY KEY, count INTEGER NOT NULL, reset_at INTEGER NOT NULL);
             INSERT INTO users(id, email, password_hash, created_at) VALUES('u1', 'old@example.com', 'hash', 100);
             INSERT INTO profiles(user_id, data, updated_at) VALUES('u1', '{\"name\":\"LegacyUser\",\"genres\":[\"Sci-fi\"],\"creators\":[],\"saved\":[\"mov-dune\"],\"ratings\":{},\"seen\":[],\"history\":[],\"settings\":{\"compact\":true,\"animations\":true,\"hideSeen\":false,\"fontScale\":1.5}}', 200);",
        )
        .unwrap();
    }

    let db = Database::open(&db_path).unwrap();
    let (profile, legacy_tables_count): (Profile, i64) = db
        .run(|conn| {
            let profile = Database::read_profile_sync(conn)?;
            let legacy_count: i64 = conn.query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name IN ('users', 'profiles', 'sessions', 'auth_attempts')",
                [],
                |row| row.get(0),
            )?;
            Ok((profile, legacy_count))
        })
        .await
        .unwrap();

    assert_eq!(profile.name, "LegacyUser");
    assert_eq!(profile.genres, vec!["Sci-fi"]);
    assert_eq!(profile.saved, vec!["mov-dune"]);
    assert!(profile.settings.compact);
    assert_eq!(legacy_tables_count, 0);

    let _ = std::fs::remove_file(&db_path);
}

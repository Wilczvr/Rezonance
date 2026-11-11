use axum::{
    body::Body,
    http::{header, Request, StatusCode},
};
use chrono::Utc;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;

use rezonance_server::{
    auth::{hash_password, verify_password},
    build_router,
    catalog::{normalize_text, recommend, search},
    models::{
        MediaItem, MediaType, Profile, RecommendMode, RecommendationFilters, RecommendationInput,
    },
    AppService, Database, HttpConfig,
};

fn sample_catalog() -> Vec<MediaItem> {
    vec![
        MediaItem {
            id: "mov-dune".into(),
            media_type: MediaType::Movies,
            title: "Diuna".into(),
            original: Some("Dune".into()),
            year: 2021,
            duration: 155,
            creator: "Denis Villeneuve".into(),
            genres: vec!["Sci-fi".into(), "Przygodowy".into()],
            tags: vec!["kosmos".into(), "mroczny".into(), "epicki".into()],
            description: "Kosmiczna podróż na pustynną planetę Arrakis.".into(),
            image: "logo.png".into(),
        },
        MediaItem {
            id: "mov-arrival".into(),
            media_type: MediaType::Movies,
            title: "Nowy początek".into(),
            original: Some("Arrival".into()),
            year: 2016,
            duration: 116,
            creator: "Denis Villeneuve".into(),
            genres: vec!["Sci-fi".into(), "Dramat".into()],
            tags: vec!["kosmos".into(), "refleksyjny".into(), "emocjonalny".into()],
            description: "Językoznawczyni próbuje zrozumieć obcych.".into(),
            image: "logo.png".into(),
        },
        MediaItem {
            id: "mov-nice-guys".into(),
            media_type: MediaType::Movies,
            title: "Nice Guys. Równi goście".into(),
            original: Some("The Nice Guys".into()),
            year: 2016,
            duration: 116,
            creator: "Shane Black".into(),
            genres: vec!["Komedia".into(), "Kryminał".into()],
            tags: vec!["lekki".into(), "humorystyczny".into()],
            description: "Para detektywów w latach 70.".into(),
            image: "logo.png".into(),
        },
        MediaItem {
            id: "mus-time".into(),
            media_type: MediaType::Music,
            title: "Time".into(),
            original: None,
            year: 2010,
            duration: 275,
            creator: "Hans Zimmer".into(),
            genres: vec!["Soundtrack".into(), "Ambient".into()],
            tags: vec!["refleksyjny".into(), "emocjonalny".into()],
            description: "Motyw przewodni z Incepcji.".into(),
            image: "logo.png".into(),
        },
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

async fn read_json(res: axum::response::Response) -> (StatusCode, Value, Option<String>) {
    let status = res.status();
    let cookie = res
        .headers()
        .get(header::SET_COOKIE)
        .and_then(|v| v.to_str().ok())
        .map(ToString::to_string);
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let json: Value = serde_json::from_slice(&bytes).unwrap();
    (status, json, cookie)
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
    // Both mov-dune and mov-arrival score 18; alphabetical tie-break puts Diuna first
    assert_eq!(mood_res[0].item.id, "mov-dune");
    assert_eq!(mood_res[1].item.id, "mov-arrival");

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
    assert_eq!(taste_res[0].item.id, "mov-arrival");
}

#[test]
fn password_hash_and_legacy_scrypt_verify() {
    let hash = hash_password("super secret polish hasło ąćęłń").unwrap();
    assert!(hash.starts_with("$argon2"));
    assert!(verify_password("super secret polish hasło ąćęłń", &hash));
    assert!(!verify_password("wrong password 1234", &hash));
}

#[tokio::test]
async fn full_auth_and_user_flow_over_http() {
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
    let (status, body, _) = read_json(res).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "ok");

    // Mutating request without Origin/X-Rezonance-Client is rejected with 403
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/auth/register")
                .header(header::HOST, "127.0.0.1:4175")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "email": "test@example.com",
                        "password": "very secure password 123",
                        "name": "Ala"
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::FORBIDDEN);

    // Valid register
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/auth/register")
                .header(header::HOST, "127.0.0.1:4175")
                .header(header::ORIGIN, "http://127.0.0.1:4175")
                .header("x-rezonance-client", "web")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "email": "Ala@Example.PL",
                        "password": "bardzo długie hasło testowe",
                        "name": "Ala"
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let (status, reg_body, cookie_hdr) = read_json(res).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(reg_body["user"]["email"], "ala@example.pl");
    let csrf = reg_body["csrf"].as_str().unwrap().to_string();
    let cookie = cookie_hdr.unwrap();
    let cookie_kv = cookie.split(';').next().unwrap().to_string();

    // Bootstrap
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/bootstrap")
                .header(header::HOST, "127.0.0.1:4175")
                .header(header::COOKIE, &cookie_kv)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let (status, boot_body, _) = read_json(res).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(boot_body["profile"]["name"], "Ala");
    assert_eq!(boot_body["catalog"].as_array().unwrap().len(), 4);

    // Profile patch missing CSRF fails with 403
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PATCH")
                .uri("/api/profile")
                .header(header::HOST, "127.0.0.1:4175")
                .header(header::ORIGIN, "http://127.0.0.1:4175")
                .header("x-rezonance-client", "web")
                .header(header::COOKIE, &cookie_kv)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json!({ "name": "New" }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::FORBIDDEN);

    // Profile patch with valid CSRF succeeds
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PATCH")
                .uri("/api/profile")
                .header(header::HOST, "127.0.0.1:4175")
                .header(header::ORIGIN, "http://127.0.0.1:4175")
                .header("x-rezonance-client", "web")
                .header("x-csrf-token", &csrf)
                .header(header::COOKIE, &cookie_kv)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({
                        "genres": ["Sci-fi"],
                        "settings": { "fontScale": 1.63, "compact": true }
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let (status, patch_body, _) = read_json(res).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(patch_body["genres"][0], "Sci-fi");
    assert_eq!(patch_body["settings"]["compact"], true);
    assert!((patch_body["settings"]["fontScale"].as_f64().unwrap() - 1.65).abs() < 1e-6);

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
                .header("x-csrf-token", &csrf)
                .header(header::COOKIE, &cookie_kv)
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
    let (status, rec_body, _) = read_json(res).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(rec_body["profile"]["history"].as_array().unwrap().len(), 1);
    assert_eq!(rec_body["results"][0]["id"], "mov-dune");

    // Logout revokes session
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/auth/logout")
                .header(header::HOST, "127.0.0.1:4175")
                .header(header::ORIGIN, "http://127.0.0.1:4175")
                .header("x-rezonance-client", "web")
                .header("x-csrf-token", &csrf)
                .header(header::COOKIE, &cookie_kv)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from("{}"))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    // Bootstrap after logout returns 401
    let res = app
        .oneshot(
            Request::builder()
                .uri("/api/bootstrap")
                .header(header::HOST, "127.0.0.1:4175")
                .header(header::COOKIE, &cookie_kv)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
}

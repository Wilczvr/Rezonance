import argparse
import hashlib
import json
import os
import re
import sqlite3
import time
import urllib.error
import urllib.parse
import urllib.request
from datetime import datetime, timezone
from pathlib import Path

DEFAULT_DB_PATH = os.environ.get("REZONANCE_DATABASE", ".data/rezonance.sqlite")
RAW_LOG = "raw_snapshots.jsonl"
SCHEMA_VERSION = "1.0.0"

ANILIST_QUERY = """
query ($page: Int, $perPage: Int, $sort: [MediaSort]) {
  Page(page: $page, perPage: $perPage) {
    media(type: ANIME, sort: $sort) {
      id
      idMal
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
      staff(perPage: 10, sort: RELEVANCE) {
        edges { role node { name { full } } }
      }
      relations {
        edges {
          relationType
          node { id type title { romaji } }
        }
      }
    }
  }
}
"""

MUSICBRAINZ_GENRE_QUERIES: list[tuple[str, str]] = [
    ("Rock", "tag:rock"),
    ("Electronic", "tag:electronic"),
    ("Pop", "tag:pop"),
    ("Indie", "tag:indie"),
    ("Ambient", "tag:ambient"),
    ("Hip-Hop", "tag:hip-hop"),
    ("Soundtrack", "tag:soundtrack"),
    ("Synthpop", "tag:synthpop"),
    ("Trip-Hop", "tag:trip-hop"),
    ("Jazz", "tag:jazz"),
    ("Metal", "tag:metal"),
    ("Classical", "tag:classical"),
]


def now_iso() -> str:
    return datetime.now(timezone.utc).isoformat()


def clean_text(raw: str | None) -> str:
    if not raw:
        return ""
    text = re.sub(r"<br\s*/?>", " ", raw, flags=re.IGNORECASE)
    text = re.sub(r"<[^>]+>", "", text)
    return re.sub(r"\s+", " ", text).strip()


def http_json(
    url: str,
    payload: dict | None = None,
    headers: dict | None = None,
    retries: int = 4,
    base_backoff: float = 3.0,
) -> dict:
    hdrs = {
        "User-Agent": "RezonanceIngest/1.0 (https://github.com/local/rezonance)",
        "Accept": "application/json",
    }
    if payload is not None:
        hdrs["Content-Type"] = "application/json"
    if headers:
        hdrs.update(headers)
    data = json.dumps(payload).encode("utf-8") if payload is not None else None

    for attempt in range(retries + 1):
        req = urllib.request.Request(
            url, data=data, headers=hdrs, method="POST" if data else "GET"
        )
        try:
            with urllib.request.urlopen(req, timeout=30) as resp:
                return json.loads(resp.read().decode("utf-8"))
        except urllib.error.HTTPError as exc:
            if exc.code in {429, 500, 502, 503, 504} and attempt < retries:
                retry_after = exc.headers.get("Retry-After") if exc.headers else None
                wait_s = float(retry_after) if retry_after and retry_after.isdigit() else base_backoff * (2**attempt)
                print(f"  [HTTP {exc.code}] czekam {wait_s:.1f}s przed ponowieniem ({url[:70]}...)")
                time.sleep(wait_s)
                continue
            raise
        except urllib.error.URLError:
            if attempt < retries:
                wait_s = base_backoff * (2**attempt)
                print(f"  [URLError] czekam {wait_s:.1f}s przed ponowieniem...")
                time.sleep(wait_s)
                continue
            raise
    raise RuntimeError(f"Nie udało się pobrać {url}")


def init_db(conn: sqlite3.Connection) -> None:
    conn.execute("PRAGMA foreign_keys = ON;")
    conn.executescript(
        """
        CREATE TABLE IF NOT EXISTS items (
            canonical_id TEXT PRIMARY KEY,
            media_type TEXT NOT NULL CHECK(media_type IN ('movies', 'series', 'music')),
            source TEXT NOT NULL,
            external_id TEXT NOT NULL,
            title TEXT NOT NULL,
            original_title TEXT,
            year INTEGER NOT NULL DEFAULT 0,
            duration INTEGER NOT NULL DEFAULT 0,
            creator TEXT NOT NULL DEFAULT '',
            description TEXT NOT NULL DEFAULT '',
            image TEXT NOT NULL DEFAULT 'logo.png',
            schema_version TEXT NOT NULL DEFAULT '1.0.0',
            fetched_at TEXT NOT NULL DEFAULT ''
        );

        CREATE TABLE IF NOT EXISTS item_features (
            canonical_id TEXT NOT NULL REFERENCES items(canonical_id) ON DELETE CASCADE,
            feature_type TEXT NOT NULL,   -- genre | tag | studio | creator | relation
            feature_key TEXT NOT NULL,
            weight REAL NOT NULL DEFAULT 1.0,
            meta TEXT,
            PRIMARY KEY (canonical_id, feature_type, feature_key)
        );

        CREATE INDEX IF NOT EXISTS item_features_type_key_idx ON item_features(feature_type, feature_key);
        """
    )
    conn.commit()


def item_exists(conn: sqlite3.Connection, cid: str) -> bool:
    row = conn.execute("SELECT 1 FROM items WHERE canonical_id = ?", (cid,)).fetchone()
    return row is not None


def append_raw_snapshot(source: str, external_id: str, payload: dict) -> None:
    record = {
        "fetched_at": now_iso(),
        "schema_version": SCHEMA_VERSION,
        "source": source,
        "external_id": str(external_id),
        "payload": payload,
    }
    with open(RAW_LOG, "a", encoding="utf-8") as f:
        f.write(json.dumps(record, ensure_ascii=False) + "\n")


def canonical_id(media_type: str, source: str, external_id: str) -> str:
    raw = f"{media_type}:{source}:{external_id}".encode("utf-8")
    return hashlib.sha1(raw).hexdigest()[:16]


def map_anilist_format(fmt: str | None) -> str:
    if fmt == "MOVIE":
        return "movies"
    if fmt == "MUSIC":
        return "music"
    return "series"


def parse_year(date_str: str | None) -> int:
    if not date_str or len(date_str) < 4:
        return 0
    try:
        return int(date_str[:4])
    except ValueError:
        return 0


def upsert_item(
    conn: sqlite3.Connection,
    *,
    cid: str,
    media_type: str,
    source: str,
    external_id: str,
    title: str,
    original_title: str | None,
    year: int,
    duration: int,
    creator: str,
    description: str,
    image: str,
    fetched_at: str,
    features: list[tuple[str, str, str, float, str | None]],
) -> None:
    conn.execute(
        """
        INSERT INTO items
        (canonical_id, media_type, source, external_id, title, original_title, year, duration, creator, description, image, schema_version, fetched_at)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        ON CONFLICT(canonical_id) DO UPDATE SET
            media_type = excluded.media_type,
            title = excluded.title,
            original_title = excluded.original_title,
            year = excluded.year,
            duration = excluded.duration,
            creator = excluded.creator,
            description = excluded.description,
            image = excluded.image,
            schema_version = excluded.schema_version,
            fetched_at = excluded.fetched_at
        """,
        (
            cid,
            media_type,
            source,
            external_id,
            title,
            original_title,
            year,
            duration,
            creator,
            description,
            image,
            SCHEMA_VERSION,
            fetched_at,
        ),
    )
    conn.execute("DELETE FROM item_features WHERE canonical_id = ?", (cid,))
    conn.executemany(
        """
        INSERT OR REPLACE INTO item_features
        (canonical_id, feature_type, feature_key, weight, meta)
        VALUES (?, ?, ?, ?, ?)
        """,
        features,
    )


def ingest_anilist(
    conn: sqlite3.Connection,
    pages_per_sort: int = 10,
    per_page: int = 50,
    delay: float = 2.5,
    refresh: bool = False,
) -> None:
    if pages_per_sort <= 0:
        return
    sorts = ["POPULARITY_DESC", "SCORE_DESC"]
    for sort_mode in sorts:
        for page in range(1, pages_per_sort + 1):
            print(f"[AniList] {sort_mode} strona {page}/{pages_per_sort}...")
            res = http_json(
                "https://graphql.anilist.co",
                {
                    "query": ANILIST_QUERY,
                    "variables": {"page": page, "perPage": per_page, "sort": [sort_mode]},
                },
            )
            media_list = res["data"]["Page"]["media"]
            if not media_list:
                break
            fetched_at = now_iso()

            for m in media_list:
                ext_id = str(m["id"])
                media_type = map_anilist_format(m.get("format"))
                cid = canonical_id(media_type, "anilist", ext_id)
                if not refresh and item_exists(conn, cid):
                    continue

                append_raw_snapshot("anilist", ext_id, m)

                titles = m.get("title") or {}
                title = (
                    titles.get("english")
                    or titles.get("romaji")
                    or titles.get("native")
                    or "Unknown"
                )
                original_title = (
                    titles.get("romaji")
                    if titles.get("english") and titles.get("romaji") != titles.get("english")
                    else titles.get("native")
                )

                year = int(m.get("seasonYear") or (m.get("startDate") or {}).get("year") or 0)
                duration = int(m.get("duration") or 0)
                if media_type == "music" and 0 < duration < 30:
                    duration *= 60

                cover = m.get("coverImage") or {}
                image = cover.get("large") or cover.get("extraLarge") or "logo.png"
                desc = clean_text(m.get("description"))

                studios = [
                    s["name"]
                    for s in (m.get("studios") or {}).get("nodes") or []
                    if s.get("name")
                ]
                staff_edges = (m.get("staff") or {}).get("edges") or []
                primary_creator = studios[0] if studios else ""
                if not primary_creator:
                    for edge in staff_edges:
                        name = ((edge.get("node") or {}).get("name") or {}).get("full")
                        if name:
                            primary_creator = name
                            break

                features: list[tuple[str, str, str, float, str | None]] = []
                for g in m.get("genres") or []:
                    features.append((cid, "genre", g, 1.0, None))

                for t in m.get("tags") or []:
                    if t.get("isMediaSpoiler"):
                        continue
                    rank = float(t.get("rank") or 0) / 100.0
                    features.append((cid, "tag", t["name"].lower(), max(rank, 0.05), None))

                for studio_name in studios:
                    features.append((cid, "studio", studio_name, 1.0, None))

                for edge in staff_edges:
                    role = (edge.get("role") or "staff").lower()
                    name = ((edge.get("node") or {}).get("name") or {}).get("full")
                    if name:
                        features.append((cid, "creator", f"{role}:{name}", 0.8, role))

                for edge in (m.get("relations") or {}).get("edges") or []:
                    rel = edge.get("relationType")
                    node = edge.get("node") or {}
                    if rel and node.get("id"):
                        features.append(
                            (cid, "relation", f"{node.get('type')}:{node['id']}", 0.5, rel)
                        )

                upsert_item(
                    conn,
                    cid=cid,
                    media_type=media_type,
                    source="anilist",
                    external_id=ext_id,
                    title=title,
                    original_title=original_title,
                    year=year,
                    duration=duration,
                    creator=primary_creator,
                    description=desc,
                    image=image,
                    fetched_at=fetched_at,
                    features=features,
                )

            conn.commit()
            time.sleep(delay)


def ingest_tmdb_movies(
    conn: sqlite3.Connection,
    api_key: str,
    pages_per_list: int = 10,
    delay: float = 0.25,
    refresh: bool = False,
) -> None:
    if pages_per_list <= 0:
        return
    tmdb_headers = {"Authorization": f"Bearer {api_key}"}
    for list_name in ("popular", "top_rated"):
        for page in range(1, pages_per_list + 1):
            print(f"[TMDB Movies] {list_name} strona {page}/{pages_per_list}...")
            popular = http_json(
                f"https://api.themoviedb.org/3/movie/{list_name}?page={page}",
                headers=tmdb_headers,
            )
            time.sleep(delay)
            fetched_at = now_iso()

            for movie in popular.get("results", []):
                mid = str(movie["id"])
                cid = canonical_id("movies", "tmdb", mid)
                if not refresh and item_exists(conn, cid):
                    continue

                details = http_json(
                    f"https://api.themoviedb.org/3/movie/{mid}?append_to_response=keywords,credits",
                    headers=tmdb_headers,
                )
                time.sleep(delay)
                append_raw_snapshot("tmdb_movie", mid, details)

                title = details.get("title") or "Unknown"
                orig = details.get("original_title")
                original_title = orig if orig and orig != title else None
                year = parse_year(details.get("release_date"))
                duration = int(details.get("runtime") or 0)
                poster = details.get("poster_path")
                image = f"https://image.tmdb.org/t/p/w500{poster}" if poster else "logo.png"

                crew = (details.get("credits") or {}).get("crew") or []
                directors = [
                    p["name"]
                    for p in crew
                    if (p.get("job") or "").lower() == "director" and p.get("name")
                ]
                primary_creator = directors[0] if directors else ""

                features: list[tuple[str, str, str, float, str | None]] = []
                for g in details.get("genres") or []:
                    if g.get("name"):
                        features.append((cid, "genre", g["name"], 1.0, None))

                kw_list = (details.get("keywords") or {}).get("keywords") or []
                for kw in kw_list:
                    if kw.get("name"):
                        features.append((cid, "tag", kw["name"].lower(), 0.7, None))

                for person in crew:
                    job = (person.get("job") or "").lower()
                    if (
                        job in {"director", "original music composer", "writer", "screenplay"}
                        and person.get("name")
                    ):
                        features.append((cid, "creator", f"{job}:{person['name']}", 0.9, job))

                upsert_item(
                    conn,
                    cid=cid,
                    media_type="movies",
                    source="tmdb",
                    external_id=mid,
                    title=title,
                    original_title=original_title,
                    year=year,
                    duration=duration,
                    creator=primary_creator,
                    description=clean_text(details.get("overview")),
                    image=image,
                    fetched_at=fetched_at,
                    features=features,
                )
            conn.commit()


def ingest_tmdb_series(
    conn: sqlite3.Connection,
    api_key: str,
    pages_per_list: int = 10,
    delay: float = 0.25,
    refresh: bool = False,
) -> None:
    if pages_per_list <= 0:
        return
    tmdb_headers = {"Authorization": f"Bearer {api_key}"}
    for list_name in ("popular", "top_rated"):
        for page in range(1, pages_per_list + 1):
            print(f"[TMDB TV] {list_name} strona {page}/{pages_per_list}...")
            popular = http_json(
                f"https://api.themoviedb.org/3/tv/{list_name}?page={page}",
                headers=tmdb_headers,
            )
            time.sleep(delay)
            fetched_at = now_iso()

            for show in popular.get("results", []):
                tid = str(show["id"])
                cid = canonical_id("series", "tmdb", tid)
                if not refresh and item_exists(conn, cid):
                    continue

                details = http_json(
                    f"https://api.themoviedb.org/3/tv/{tid}?append_to_response=keywords,credits",
                    headers=tmdb_headers,
                )
                time.sleep(delay)
                append_raw_snapshot("tmdb_tv", tid, details)

                title = details.get("name") or "Unknown"
                orig = details.get("original_name")
                original_title = orig if orig and orig != title else None
                year = parse_year(details.get("first_air_date"))
                run_times = details.get("episode_run_time") or []
                duration = int(run_times[0]) if run_times else 0
                poster = details.get("poster_path")
                image = f"https://image.tmdb.org/t/p/w500{poster}" if poster else "logo.png"

                created_by = [p["name"] for p in details.get("created_by") or [] if p.get("name")]
                crew = (details.get("credits") or {}).get("crew") or []
                primary_creator = (
                    created_by[0]
                    if created_by
                    else (crew[0]["name"] if crew and crew[0].get("name") else "")
                )

                features: list[tuple[str, str, str, float, str | None]] = []
                for g in details.get("genres") or []:
                    if g.get("name"):
                        features.append((cid, "genre", g["name"], 1.0, None))

                kw_list = (details.get("keywords") or {}).get("results") or []
                for kw in kw_list:
                    if kw.get("name"):
                        features.append((cid, "tag", kw["name"].lower(), 0.7, None))

                for creator_name in created_by:
                    features.append((cid, "creator", f"creator:{creator_name}", 1.0, "creator"))

                for person in crew:
                    job = (person.get("job") or "").lower()
                    if (
                        job in {"director", "original music composer", "writer", "executive producer"}
                        and person.get("name")
                    ):
                        features.append((cid, "creator", f"{job}:{person['name']}", 0.8, job))

                upsert_item(
                    conn,
                    cid=cid,
                    media_type="series",
                    source="tmdb",
                    external_id=tid,
                    title=title,
                    original_title=original_title,
                    year=year,
                    duration=duration,
                    creator=primary_creator,
                    description=clean_text(details.get("overview")),
                    image=image,
                    fetched_at=fetched_at,
                    features=features,
                )
            conn.commit()


def ingest_musicbrainz(
    conn: sqlite3.Connection,
    pages_per_genre: int = 1,
    per_page: int = 100,
    delay: float = 2.5,
    refresh: bool = False,
) -> None:
    if pages_per_genre <= 0:
        return
    for genre_label, query in MUSICBRAINZ_GENRE_QUERIES:
        for page in range(pages_per_genre):
            offset = page * per_page
            print(f"[MusicBrainz] {genre_label} (offset={offset})...")
            encoded_q = urllib.parse.quote(query)
            url = (
                f"https://musicbrainz.org/ws/2/recording"
                f"?query={encoded_q}&fmt=json&limit={per_page}&offset={offset}"
            )
            res = http_json(url, base_backoff=5.0)
            recordings = res.get("recordings") or []
            if not recordings:
                break
            fetched_at = now_iso()

            for rec in recordings:
                mbid = str(rec["id"])
                cid = canonical_id("music", "musicbrainz", mbid)
                if not refresh and item_exists(conn, cid):
                    continue

                append_raw_snapshot("musicbrainz", mbid, rec)

                title = rec.get("title") or "Unknown"
                length_ms = rec.get("length") or 0
                duration = int(round(length_ms / 1000.0)) if length_ms else 0
                year = parse_year(rec.get("first-release-date"))

                artists = [
                    ac.get("name") or (ac.get("artist") or {}).get("name")
                    for ac in rec.get("artist-credit") or []
                    if isinstance(ac, dict)
                ]
                artists = [a for a in artists if a]
                primary_creator = artists[0] if artists else ""

                releases = rec.get("releases") or []
                release_title = releases[0].get("title") if releases else None
                rg_id = ((releases[0].get("release-group") or {}).get("id")) if releases else None
                image = (
                    f"https://coverartarchive.org/release-group/{rg_id}/front-250"
                    if rg_id
                    else "logo.png"
                )
                desc = f"Album: {release_title}" if release_title else ""

                features: list[tuple[str, str, str, float, str | None]] = [
                    (cid, "genre", genre_label, 1.0, None)
                ]
                for tag in rec.get("tags") or []:
                    name = (tag.get("name") or "").strip().lower()
                    if not name:
                        continue
                    count = float(tag.get("count") or 1)
                    weight = min(1.0, max(0.1, count / 10.0))
                    features.append((cid, "tag", name, weight, None))

                for artist in artists:
                    features.append((cid, "creator", f"artist:{artist}", 1.0, "artist"))

                upsert_item(
                    conn,
                    cid=cid,
                    media_type="music",
                    source="musicbrainz",
                    external_id=mbid,
                    title=title,
                    original_title=None,
                    year=year,
                    duration=duration,
                    creator=primary_creator,
                    description=desc,
                    image=image,
                    fetched_at=fetched_at,
                    features=features,
                )

            conn.commit()
            time.sleep(delay)


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description="Pobiera katalog filmów, seriali, anime i muzyki do bazy Rezonance."
    )
    parser.add_argument("--db", default=DEFAULT_DB_PATH, help="Ścieżka do pliku SQLite.")
    parser.add_argument("--anilist-pages", type=int, default=10, help="Liczba stron (po 50) na każdy sort AniList.")
    parser.add_argument("--tmdb-movie-pages", type=int, default=10, help="Liczba stron (po 20) na listę filmów TMDB.")
    parser.add_argument("--tmdb-tv-pages", type=int, default=10, help="Liczba stron (po 20) na listę seriali TMDB.")
    parser.add_argument("--mb-pages", type=int, default=1, help="Liczba stron (po 100) na gatunek w MusicBrainz.")
    parser.add_argument("--anilist-delay", type=float, default=2.5, help="Opóźnienie (s) między zapytaniami AniList.")
    parser.add_argument("--tmdb-delay", type=float, default=0.25, help="Opóźnienie (s) między zapytaniami TMDB.")
    parser.add_argument("--mb-delay", type=float, default=2.5, help="Opóźnienie (s) między zapytaniami MusicBrainz.")
    parser.add_argument("--refresh", action="store_true", help="Nadpisuj też istniejące pozycje w bazie.")
    parser.add_argument(
        "--only",
        choices=("all", "anilist", "tmdb", "musicbrainz"),
        default="all",
        help="Ogranicz pobieranie do wybranego źródła.",
    )
    return parser.parse_args()


def main() -> None:
    args = parse_args()
    db_file = Path(args.db)
    if db_file.parent and str(db_file.parent) != ".":
        db_file.parent.mkdir(parents=True, exist_ok=True)

    conn = sqlite3.connect(db_file)
    init_db(conn)

    if args.only in ("all", "anilist"):
        ingest_anilist(
            conn,
            pages_per_sort=args.anilist_pages,
            per_page=50,
            delay=args.anilist_delay,
            refresh=args.refresh,
        )

    if args.only in ("all", "tmdb"):
        tmdb_key = os.environ.get("TMDB_API_KEY")
        if tmdb_key:
            ingest_tmdb_movies(
                conn,
                tmdb_key,
                pages_per_list=args.tmdb_movie_pages,
                delay=args.tmdb_delay,
                refresh=args.refresh,
            )
            ingest_tmdb_series(
                conn,
                tmdb_key,
                pages_per_list=args.tmdb_tv_pages,
                delay=args.tmdb_delay,
                refresh=args.refresh,
            )
        else:
            print("Pominięto TMDB (brak TMDB_API_KEY w env).")

    if args.only in ("all", "musicbrainz"):
        ingest_musicbrainz(
            conn,
            pages_per_genre=args.mb_pages,
            per_page=100,
            delay=args.mb_delay,
            refresh=args.refresh,
        )

    cur = conn.cursor()
    items_cnt = cur.execute("SELECT COUNT(*) FROM items").fetchone()[0]
    feat_cnt = cur.execute("SELECT COUNT(*) FROM item_features").fetchone()[0]
    print(f"Gotowe: {items_cnt} pozycji, {feat_cnt} cech w {args.db} (raw: {RAW_LOG})")


if __name__ == "__main__":
    main()

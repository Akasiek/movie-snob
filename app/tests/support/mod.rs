// Each test binary compiles this module and uses only some of the fixtures.
#![allow(dead_code)]

use serde_json::json;

pub fn search_response() -> serde_json::Value {
    json!({
        "page": 1,
        "total_pages": 1,
        "total_results": 1,
        "results": [{
            "id": 603,
            "title": "The Matrix",
            "original_title": "The Matrix",
            "release_date": "1999-03-31",
            "poster_path": "/matrix.jpg",
            "overview": "A hacker learns the truth.",
        }],
    })
}

pub fn details_response() -> serde_json::Value {
    json!({
        "id": 603,
        "title": "The Matrix",
        "original_title": "The Matrix",
        "release_date": "1999-03-31",
        "poster_path": "/matrix.jpg",
        "backdrop_path": null,
        "overview": "A hacker learns the truth.",
        "tagline": "Welcome to the Real World.",
        "runtime": 136,
        "genres": [{ "id": 878, "name": "Science Fiction" }],
        "credits": {
            "cast": [{ "id": 6384, "name": "Keanu Reeves", "character": "Neo", "profile_path": null }],
            "crew": [{ "id": 9339, "name": "Lana Wachowski", "job": "Director" }],
        },
    })
}

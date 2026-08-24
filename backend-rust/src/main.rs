use actix_cors::Cors;
use actix_web::{web, App, HttpResponse, HttpServer, Responder};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;

#[derive(Debug, Serialize, Deserialize)]
struct Pokemon {
    id: i64,
    name: String,
    #[serde(rename = "type")]
    p_type: String,
    species: String,
    description: String,
}

#[derive(Debug, Deserialize)]
struct PokemonInput {
    name: String,
    #[serde(rename = "type")]
    p_type: String,
    species: String,
    description: String,
}

struct AppState {
    db: Mutex<Connection>,
}

const SEED: &[(&str, &str, &str, &str)] = &[
    ("Bulbasaur", "Grass", "Seed", "A strange seed was planted on its back at birth."),
    ("Ivysaur", "Grass", "Seed", "When the bulb on its back grows large, it appears to lose the ability to stand on its hind legs."),
    ("Venusaur", "Grass", "Seed", "The plant blooms when it is absorbing solar energy. It stays on the move to seek sunlight."),
    ("Charmander", "Fire", "Lizard", "Obviously prefers hot places. When it rains, steam is said to spout from the tip of its tail."),
    ("Charmeleon", "Fire", "Flame", "When it swings its burning tail, it elevates the temperature to unbearable levels."),
    ("Charizard", "Fire", "Flame", "Spits fire that is hot enough to melt boulders. Known to cause forest fires unintentionally."),
    ("Squirtle", "Water", "Tiny Turtle", "After birth, its back swells and hardens into a shell. Powerfully sprays foam from its mouth."),
    ("Wartortle", "Water", "Tiny Turtle", "Often hides in water to stalk unwary prey. For swimming fast, it moves its ears to maintain balance."),
    ("Blastoise", "Water", "Shellfish", "A brutal Pokémon with pressurized water jets on its shell. They are used for high-speed tackles."),
    ("Pikachu", "Electric", "Mouse", "When several of these Pokémon gather, their electricity could build and cause lightning storms."),
];

fn init_db(conn: &Connection) {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS pokemon (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            type TEXT NOT NULL,
            species TEXT NOT NULL,
            description TEXT NOT NULL
        )",
        [],
    )
    .expect("create table failed");

    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM pokemon", [], |row| row.get(0))
        .expect("count failed");

    if count == 0 {
        for (name, p_type, species, description) in SEED {
            conn.execute(
                "INSERT INTO pokemon (name, type, species, description) VALUES (?1, ?2, ?3, ?4)",
                params![name, p_type, species, description],
            )
            .expect("seed insert failed");
        }
    }
}

fn map_row(row: &rusqlite::Row) -> rusqlite::Result<Pokemon> {
    Ok(Pokemon {
        id: row.get(0)?,
        name: row.get(1)?,
        p_type: row.get(2)?,
        species: row.get(3)?,
        description: row.get(4)?,
    })
}

fn not_found() -> HttpResponse {
    HttpResponse::NotFound().json(serde_json::json!({"error": "Not Found"}))
}

#[actix_web::get("/api/pokemon")]
async fn list_pokemon(
    data: web::Data<AppState>,
    query: web::Query< std::collections::HashMap<String, String>>,
) -> impl Responder {
    let q = query.get("q").cloned().unwrap_or_default();
    let limit: Option<i64> = query.get("limit").and_then(|v| v.parse().ok());
    let offset: i64 = query
        .get("offset")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);

    let conn = data.db.lock().unwrap();
    let mut sql = String::from(
        "SELECT id, name, type, species, description FROM pokemon",
    );
    let mut conditions = Vec::new();
    let mut params_vec: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();

    if !q.is_empty() {
        conditions.push("(name LIKE ?1 OR type LIKE ?1)");
        params_vec.push(Box::new(format!("%{}%", q)));
    }

    if !conditions.is_empty() {
        sql.push_str(" WHERE ");
        sql.push_str(&conditions.join(" AND "));
    }
    sql.push_str(" ORDER BY id ASC");

    if let Some(limit) = limit {
        sql.push_str(&format!(" LIMIT {}", limit));
    }
    if offset > 0 {
        sql.push_str(&format!(" OFFSET {}", offset));
    }

    let mut stmt = match conn.prepare(&sql) {
        Ok(s) => s,
        Err(e) => return HttpResponse::InternalServerError().body(e.to_string()),
    };

    let param_refs: Vec<&dyn rusqlite::ToSql> = params_vec.iter().map(|b| b.as_ref()).collect();
    let rows = stmt
        .query_map(param_refs.as_slice(), map_row)
        .and_then(|m| m.collect::<rusqlite::Result<Vec<Pokemon>>>());

    match rows {
        Ok(pokemon) => HttpResponse::Ok().json(pokemon),
        Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
    }
}

#[actix_web::get("/api/pokemon/{id}")]
async fn get_pokemon(data: web::Data<AppState>, path: web::Path<i64>) -> impl Responder {
    let id = path.into_inner();
    let conn = data.db.lock().unwrap();
    let res = conn
        .query_row(
            "SELECT id, name, type, species, description FROM pokemon WHERE id = ?1",
            params![id],
            map_row,
        )
        .ok();

    match res {
        Some(p) => HttpResponse::Ok().json(p),
        None => not_found(),
    }
}

#[actix_web::post("/api/pokemon")]
async fn create_pokemon(data: web::Data<AppState>, body: web::Json<PokemonInput>) -> impl Responder {
    let conn = data.db.lock().unwrap();
    let info = conn.execute(
        "INSERT INTO pokemon (name, type, species, description) VALUES (?1, ?2, ?3, ?4)",
        params![body.name, body.p_type, body.species, body.description],
    );
    if let Err(e) = info {
        return HttpResponse::InternalServerError().body(e.to_string());
    }
    let id = conn.last_insert_rowid();
    let pokemon = conn
        .query_row(
            "SELECT id, name, type, species, description FROM pokemon WHERE id = ?1",
            params![id],
            map_row,
        )
        .ok();

    match pokemon {
        Some(p) => HttpResponse::Created().json(p),
        None => HttpResponse::InternalServerError().finish(),
    }
}

#[actix_web::put("/api/pokemon/{id}")]
async fn update_pokemon(
    data: web::Data<AppState>,
    path: web::Path<i64>,
    body: web::Json<PokemonInput>,
) -> impl Responder {
    let id = path.into_inner();
    let conn = data.db.lock().unwrap();
    let info = conn.execute(
        "UPDATE pokemon SET name = ?1, type = ?2, species = ?3, description = ?4 WHERE id = ?5",
        params![body.name, body.p_type, body.species, body.description, id],
    );
    match info {
        Ok(n) if n > 0 => {
            let pokemon = conn
                .query_row(
                    "SELECT id, name, type, species, description FROM pokemon WHERE id = ?1",
                    params![id],
                    map_row,
                )
                .ok();
            match pokemon {
                Some(p) => HttpResponse::Ok().json(p),
                None => not_found(),
            }
        }
        Ok(_) => not_found(),
        Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
    }
}

#[actix_web::delete("/api/pokemon/{id}")]
async fn delete_pokemon(data: web::Data<AppState>, path: web::Path<i64>) -> impl Responder {
    let id = path.into_inner();
    let conn = data.db.lock().unwrap();
    let info = conn.execute("DELETE FROM pokemon WHERE id = ?1", params![id]);
    match info {
        Ok(n) if n > 0 => HttpResponse::NoContent().finish(),
        Ok(_) => not_found(),
        Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
    }
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let conn = Connection::open("pokedex.db").expect("open db failed");
    init_db(&conn);

    let state = web::Data::new(AppState {
        db: Mutex::new(conn),
    });

    println!("Rust backend listening on 0.0.0.0:8081");

    HttpServer::new(move || {
        let cors = Cors::default()
            .allow_any_origin()
            .allow_any_method()
            .allow_any_header();

        App::new()
            .app_data(state.clone())
            .wrap(cors)
            .service(list_pokemon)
            .service(get_pokemon)
            .service(create_pokemon)
            .service(update_pokemon)
            .service(delete_pokemon)
    })
    .bind(("0.0.0.0", 8081))?
    .run()
    .await
}

# PokeDex

A PokeDex application split into a frontend SPA and two interchangeable backends that expose the **same API and behavior**.

## Architecture

- **Frontend**: A Single Page Application (SPA) that can switch at runtime between the two backends (dropdown in the UI). Calls the selected backend's REST API. CORS is enabled on both backends so the SPA (served from its own origin) can talk to either backend.
- **Backend A (Rust)**: [Actix-web](https://actix.rs/) + SQLite (via `sqlx` or `rusqlite`). Database file: `backend-rust/pokedex.db`.
- **Backend B (Java)**: [Spring Boot](https://spring.io/projects/spring-boot) (Web + Data JPA) + SQLite (via `sqlite-jdbc`). Database file: `backend-java/pokedex.db`.

Both backends must implement the identical REST contract described below. The frontend must not be able to tell them apart.

## Tooling

- Use [mise](https://mise.jdx.dev/) to manage all tool versions (rust, java, node) and to provide `mise run` tasks for setup and launching each component.
- One SQLite database per backend (separate files), each seeded with the same initial dataset.

## Shared REST API (OpenAPI-style)

Base path: `/api`

- `GET  /api/pokemon` — list all pokemon. Query params: `?q=<search>` for search (matches name or type, case-insensitive, partial), `?limit=&offset=` optional pagination.
- `GET  /api/pokemon/{id}` — get one pokemon by id. 404 if missing.
- `POST /api/pokemon` — create a pokemon. Body: `{ "name": string, "type": string, "species": string, "description": string }`. Returns 201 with created entity (with generated `id`).
- `PUT  /api/pokemon/{id}` — update a pokemon. Returns updated entity.
- `DELETE /api/pokemon/{id}` — delete a pokemon. Returns 204.

### Pokemon entity
```json
{
  "id": 1,
  "name": "Bulbasaur",
  "type": "Grass",
  "species": "Seed",
  "description": "A strange seed was planted on its back at birth."
}
```

Both backends must return identical JSON shapes and HTTP status codes for the same inputs.

## Setup & run (via mise)

- `mise run setup` — install toolchains, build backends, create & seed both SQLite databases.
- `mise run frontend` — serve the SPA (default http://localhost:5173).
- `mise run rust` — run the Rust backend (default http://localhost:8081).
- `mise run java` — run the Spring Boot backend (default http://localhost:8082).

The SPA has a backend switcher (Rust :8081 / Java :8082). Search is available in the UI and maps to `GET /api/pokemon?q=`.

## Project layout
```
pokedex/
  AGENTS.md
  mise.toml
  frontend/        # SPA (html/css/js)
  backend-rust/    # Actix + SQLite
  backend-java/    # Spring Boot + SQLite
```

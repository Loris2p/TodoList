# TodoList

Microservice REST de gestion de tâches écrit en Rust (**Axum**, **MongoDB**, **OpenAPI / Swagger UI**).

## Architecture

```text
src/
├── main.rs      # Point d'entrée, configuration et serveur HTTP
├── lib.rs       # Export des modules
├── api.rs       # Routes REST, handlers Axum et documentation OpenAPI
├── dtos.rs      # Contrats d'entrée/sortie (DTOs) et conversions
├── task.rs      # Modèle métier (Task, TaskStatus) et règles de validation
├── db.rs        # Connexion MongoDB et repository CRUD
└── errors.rs    # Gestion centralisée des erreurs et mapping HTTP
tests/           # Tests unitaires métier et DTOs
```

## Configuration

Copier `.env.example` en `.env` et renseigner les variables :

```bash
cp .env.example .env
```

| Variable | Description | Défaut |
| --- | --- | --- |
| `MONGODB_URI` | URI de connexion MongoDB | *(requis)* |
| `MONGODB_DB_NAME` | Nom de la base MongoDB | *(requis)* |
| `PORT` | Port d'écoute HTTP | `3000` |

## Lancement

### En local

```bash
cargo run
```

### Avec Docker

```bash
docker build -t todolist .
docker run --rm --env-file .env -p 3000:3000 todolist
```

## Endpoints

- `GET /health` — Vérification de disponibilité (*liveness*)
- `GET /health/ready` — Vérification de la connexion MongoDB (*readiness*)
- `POST /tasks` — Créer une tâche (nom non vide, date non antérieure à maintenant)
- `GET /tasks` — Lister les tâches (filtres combinables `?name=...` et `?status=...`)
- `GET /tasks/{id}` — Récupérer une tâche par identifiant
- `PATCH /tasks/{id}` — Modifier partiellement une tâche
- `DELETE /tasks/{id}` — Supprimer une tâche

Documentation interactive disponible une fois le serveur lancé :
- Swagger UI : `http://localhost:3000/swagger-ui`
- Spécification OpenAPI : `http://localhost:3000/api-docs/openapi.json`

## Tests

```bash
cargo test
```

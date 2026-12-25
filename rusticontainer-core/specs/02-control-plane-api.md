# 02 — Control Plane, Entidades SeaORM y API REST (`OpenAPI 3.1`)

## 1. Entidades SeaORM (`src/entities/models.fr`)

### `Container` (`@table("containers")`)
| Campo | Tipo `.fr` | Notas |
| :--- | :--- | :--- |
| `id` | `long` | `@primary_key` |
| `name` | `string` | `@unique` (nombre único del contenedor) |
| `image` | `string` | Referencia o tag de imagen (ej. `alpine:latest`) |
| `status` | `string` | `"created"` \| `"running"` \| `"stopped"` \| `"error"` |
| `command` | `string` | Comando principal a ejecutar |
| `cpu_limit` | `double` | Cuota de CPU en vCPUs (ej. `0.5`, `1.0`) |
| `memory_limit_mb` | `long` | Límite de RAM en MiB (mínimo `16`) |
| `ports_json` | `string` | Mapeo JSON de puertos (ej. `"{}"` o `"[]"`) |
| `env_json` | `string` | Variables de entorno en JSON (ej. `"{}"`) |
| `created_at` | `string` | Timestamp ISO-8601 UTC |
| `started_at` | `Option[string]` | Timestamp ISO-8601 UTC del último arranque |

### `ImageLayer` (`@table("image_layers")`)
- `id` (`@primary_key`), `tag` (`string`), `digest` (`@unique`, `string`), `size_bytes` (`long`), `local_path` (`string`), `created_at` (`string`).

### `ContainerLog` (`@table("container_logs")`)
- `id` (`@primary_key`), `container_id` (`long`), `stream` (`string`: `"stdout"` \| `"stderr"`), `message` (`string`), `created_at` (`string`).

### `ContainerEvent` (`@table("container_events")`)
- `id` (`@primary_key`), `container_id` (`long`), `action` (`string`: `"created"`, `"started"`, `"stopped"`, `"restarted"`, `"deleted"`), `detail` (`string`), `created_at` (`string`).

### `ContainerSnapshot` (`@table("container_snapshots")`)
- `id` (`@primary_key`), `container_id` (`long`), `label` (`string`), `config_json` (`string`), `created_at` (`string`).

---

## 2. Validadores (`FluentValidation`)
- `CreateContainerValidator for CreateContainerDto`:
  - `name`: no vacío, longitud `2..64`, solo caracteres `[a-zA-Z0-9_-]`.
  - `image`: no vacío, longitud `2..180`.
  - `cpu_limit`: `> 0.0` y `<= 128.0`.
  - `memory_limit_mb`: `>= 16` y `<= 1048576`.
- `UpdateContainerValidator for UpdateContainerDto`:
  - `cpu_limit`: `> 0.0` y `<= 128.0`.
  - `memory_limit_mb`: `>= 16` y `<= 1048576`.

---

## 3. Endpoints HTTP (`/api/v1/*`)

| Método | Ruta | Descripción |
| :--- | :--- | :--- |
| `GET` | `/api/v1/containers` | Lista paginada (`PageQuery`) con filtro opcional `status` |
| `POST` | `/api/v1/containers` | Crea un contenedor (`201 Created`) y registra `ContainerEvent` |
| `GET` | `/api/v1/containers/{id}` | Obtiene detalle de un contenedor |
| `PATCH` | `/api/v1/containers/{id}` | Actualiza límites/comando de un contenedor |
| `POST` | `/api/v1/containers/{id}/start` | Cambia estado a `"running"`, actualiza `started_at` y audita |
| `POST` | `/api/v1/containers/{id}/stop` | Cambia estado a `"stopped"` y audita |
| `POST` | `/api/v1/containers/{id}/restart` | Reinicia estado a `"running"`, actualiza `started_at` y audita |
| `DELETE` | `/api/v1/containers/{id}` | Elimina el contenedor y devuelve `204 No Content` |
| `GET` | `/api/v1/containers/{id}/logs` | Historial de logs recientes |
| `GET` | `/api/v1/containers/{id}/logs/stream` | Streaming en vivo vía **SSE** (`SseChannel`) |
| `GET` | `/api/v1/system/stats` | Métricas de CPU, RAM, disco y conteo de contenedores |
| `GET` | `/health/live` | Liveness probe (integrado en FlowRust) |
| `GET` | `/health/ready` | Readiness probe con `db.ping()` (integrado en FlowRust) |
| `GET` | `/docs` | Documentación interactiva **Scalar UI** (`OpenAPI 3.1`) |

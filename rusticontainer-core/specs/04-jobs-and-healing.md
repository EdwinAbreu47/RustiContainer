# 04 — Jobs en Segundo Plano, Snapshots y Auto-healing

## 1. Tareas `@cron` y `DatabaseJobStore`
Con `jobs_backend = "database"` en `flowrust.toml`, FlowRust habilita `DatabaseJobStore` (`_flowrust_jobs`) en `AppState` y ejecuta tareas periódicas al arranque:

1. **`healthcheck_and_heal` (`@cron("*/1 * * * *")`):**
   - Consulta todos los contenedores en estado `"running"`.
   - Verifica su estado real en el driver (`driver_status(name)`).
   - Si el proceso no está vivo (`not rt.running`), reinicia automáticamente mediante `driver_start(...)`, actualiza `started_at` y registra un `ContainerEvent` (`"auto-healed"`) y un `ContainerLog`.

2. **`cleanup_old_logs` (`@cron("0 * * * *")`):**
   - Mantiene acotado el historial en `container_logs` eliminando registros antiguos cuando se supera el umbral de retención por ejecución.

---

## 2. Snapshots y Rollback (`/api/v1/containers/{id}/*`)
- **`GET /api/v1/containers/{id}/snapshots`:** Lista los snapshots ordenados del más reciente al más antiguo.
- **`POST /api/v1/containers/{id}/snapshot`:** Serializa la configuración actual (`image`, `command`, `cpu_limit`, `memory_limit_mb`, `ports_json`, `env_json`) en `ContainerSnapshot.config_json` y registra el evento `"snapshot"`.
- **`POST /api/v1/containers/{id}/rollback`:** Restaura la configuración desde `snapshot_id` (o el último snapshot si se omite). Si el contenedor estaba `"running"`, detiene e inicia el proceso con la configuración restaurada y registra `"rollback"`.

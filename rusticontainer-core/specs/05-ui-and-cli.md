# 05 — Interfaz Gráfica Opcional (`/ui` y Desktop Tauri) y CLI

## 1. Principio de Desacoplamiento
- El núcleo `rusticontainer-core` compila y corre en **modo Headless** (`ENABLE_UI=false`) sin cargar assets en memoria ni depender de Tauri o Node.js.
- Tanto la **UI Web Embebida** (`/ui`, activada con `ENABLE_UI=true` o `--ui`) como la **Desktop App** (`desktop/`, Tauri v2) comparten exactamente el mismo frontend (`ui-web/`) y consumen la API REST (`/api/v1/*`).

---

## 2. Vistas del Frontend Compartido (`ui-web/`)
1. **Overview:** CPU, RAM, disco, contenedores activos/detenidos, modo del driver (`linux-native` vs `process-sandbox`) y botón de *Auto-Heal*.
2. **Contenedores:** Tabla con acciones (`Start`, `Stop`, `Restart`, `Delete`), modal de creación (`CreateContainerDto`) y lectura de estado runtime (`/runtime`).
3. **Logs en vivo:** Consola monoespaciada conectada a `/api/v1/containers/{id}/logs/live` con actualización automática.
4. **Imágenes y Snapshots:** Listado de capas OCI (`/api/v1/images`), importación de `.tar`/`.tar.gz` (`/api/v1/images/import`) y gestión de snapshots/rollback por contenedor.
5. **Ajustes:** Selector de instancia API (local o servidor remoto), estado de `/health/live` y enlace a `/docs` (Scalar UI).

---

## 3. Desktop App (`desktop/`, Tauri v2)
- Incluye *system tray* con menú rápido (`Mostrar`, `Iniciar Daemon`, `Detener Daemon`, `Salir`).
- Expone comandos Tauri (`start_local_daemon`, `stop_local_daemon`, `daemon_status`) para gestionar el proceso `rusticontainer-core` localmente sin bloquear la conexión a instancias remotas.

---

## 4. CLI Rápido (`rusticontainer-cli/`)
| Comando | Descripción |
| :--- | :--- |
| `up [--ui \| --no-ui] [--addr]` | Inicia el daemon en modo Headless (`ENABLE_UI=false`) o Web (`ENABLE_UI=true`) |
| `ps [--status]` | Lista contenedores y su estado |
| `logs <id> [--live]` | Muestra historial o logs en vivo desde el driver |
| `stop <id>` | Detiene un contenedor |
| `rm <id>` | Elimina un contenedor |
| `stats` | Muestra uso global de CPU, RAM, disco y contenedores |
| `snapshot <id> [--label]` | Guarda un snapshot de configuración |
| `rollback <id> [--snapshot-id]` | Restaura un snapshot previo |

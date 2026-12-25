# 09 — Volúmenes Persistentes, Dockerfile Builder, Exec, Compose y UI Completa

## 1. Volúmenes Persistentes (`Volume` + `/api/v1/volumes`)
- Almacena directorios persistentes en `$RUSTICONTAINER_DATA_DIR/volumes/<name>/`.
- Los contenedores pueden declarar `volumes_json` (`["data:/app/data"]`), montándose con `MS_BIND` en Linux o enlace/directorio en Sandbox.

## 2. Constructor de Imágenes (`Dockerfile` Builder + `POST /api/v1/images/build`)
- Parsea instrucciones `FROM`, `RUN`, `COPY`, `ENV`, `WORKDIR`, `EXPOSE`, `CMD`, `ENTRYPOINT`.
- Ejecuta pasos `RUN`, empaqueta la capa resultante como `.tar` deduplicado por SHA-256 y guarda `ImageConfig`.

## 3. Terminal / Exec Interactivo (`POST /api/v1/containers/{id}/exec`)
- Ejecuta comandos dentro del contenedor (`nsenter` en Linux o contexto sandbox/WSL2) devolviendo `{ exit_code, stdout, stderr }`.

## 4. Compose / Stacks (`compose.yaml` + `/api/v1/stacks/*`)
- Parsea `services:` (`image`, `command`, `ports`, `environment`, `volumes`, `cpu_limit`, `memory_limit_mb`), crea e inicia los contenedores del stack y permite detener/eliminar el stack completo.

## 5. UI Completa (`ui-web/`)
- Logo hexagonal oficial en el Topbar.
- Selector de tema Claro / Oscuro (`[data-theme="light"]`).
- Selección múltiple con checkboxes y acciones en lote (`Start`, `Stop`, `Delete`).
- Vistas dedicadas: `Containers`, `Images`, `Builds`, `Volumes`, `Snapshots`, `Stacks`, `Networks & Proxy`, `Logs & Terminal`, `Settings`.

# 03 — Motor de Aislamiento (`ContainerDriver`) e Importador OCI

## 1. Arquitectura del Driver (`rusticontainer-driver`)
El motor de bajo nivel expone un contrato unificado `trait ContainerDriver` con dos implementaciones:

1. **`LinuxNativeDriver` (`#[cfg(target_os = "linux")]`)**
   - **Namespaces:** Aislamiento de procesos, red, montajes, hostname e IPC (`CLONE_NEWPID | CLONE_NEWNET | CLONE_NEWNS | CLONE_NEWUTS | CLONE_NEWIPC`) mediante `nix::sched`.
   - **Cgroups v2:** Creación de grupo `/sys/fs/cgroup/rusticontainer/<name>/` con límites `cpu.max` (derivado de `cpu_limit * 100_000` sobre `100_000`) y `memory.max` (`memory_limit_mb * 1024 * 1024`).
   - **Filesystem:** Aislamiento de rootfs mediante `chroot` / `pivot_root` cuando existe capa OCI extraída.

2. **`ProcessSandboxDriver` (fallback Windows/macOS y desarrollo sin root)**
   - **Ejecución supervisada:** Lanza el comando del contenedor en un directorio sandbox aislado (`$RUSTICONTAINER_DATA_DIR/sandboxes/<name>/`) con variables de entorno inyectadas desde `env_json`.
   - **Logs:** Captura `stdout` y `stderr` en `$RUSTICONTAINER_DATA_DIR/sandboxes/<name>/output.log`.
   - **Métricas:** Consulta CPU (%) y memoria residente (MiB) por PID mediante `sysinfo`.

---

## 2. Importador de Imágenes OCI (`.tar` / `.tar.gz`)
- **Hash SHA-256:** Calcula el digest hexadecimal completo del archivo `.tar` o `.tar.gz` antes de extraer.
- **Deduplicación:** Si ya existe `$RUSTICONTAINER_DATA_DIR/layers/<digest>/`, reutiliza la capa sin re-extraer.
- **Seguridad:** Valida cada entrada del archivo tar rechazando componentes `..` (*path traversal* / *zip-slip*).

---

## 3. Endpoints Nuevos y Actualizados
- `POST /api/v1/containers/{id}/start`: invoca `driver_start` y actualiza `status = "running"`.
- `POST /api/v1/containers/{id}/stop`: invoca `driver_stop` y actualiza `status = "stopped"`.
- `POST /api/v1/containers/{id}/restart`: detiene e inicia el proceso real del contenedor.
- `GET /api/v1/containers/{id}/runtime`: devuelve PID, estado real del proceso y métricas en vivo.
- `GET /api/v1/images`: lista las capas cacheadas en `image_layers`.
- `POST /api/v1/images/import`: importa un `.tar`/`.tar.gz` local, deduplica por `digest` SHA-256 y registra en `image_layers`.
- `DELETE /api/v1/images/{id}`: elimina el registro de capa.

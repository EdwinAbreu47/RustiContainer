# RustiContainer — Checklist Maestro de Implementación

## Fase 0 — Especificación, Estructura y Configuración
- [x] Revisar documentación oficial de FlowRust (`v0.1.13`, `llms.txt`, `llms-full.txt`)
- [x] Definir árbol de archivos del monorepo (`rusticontainer-core/`, `rusticontainer-driver/`, `ui-web/`, `desktop/`)
- [x] Crear `.env.example` con `SERVER_ADDR`, `ENABLE_UI`, `RUSTICONTAINER_DATA_DIR`, `DATABASE_URL`, `JWT_SECRET`, `RATE_LIMIT_MAX`
- [x] Crear `rusticontainer-core/flowrust.toml` con `[project]` y `[dependencies]`
- [x] Documentar arquitectura en `rusticontainer-core/specs/01-architecture.md`

## Fase 1 — Control Plane, Entidades y API REST (`OpenAPI 3.1`)
- [x] Especificar API y entidades en `specs/02-control-plane-api.md`
- [x] Crear entidades SeaORM (`Container`, `ImageLayer`, `ContainerLog`, `ContainerEvent`, `ContainerSnapshot`)
- [x] Implementar validadores `FluentValidation` (`validator ... for ...`)
- [x] Implementar endpoints `/api/v1/containers/*`, `/api/v1/system/stats`, logs, `/health/*` y `/docs`
- [x] Validar con `flowrust check`, `flowrust test` y `flowrust build`

## Fase 2 — Motor de Aislamiento e Importador de Imágenes OCI
- [x] Especificar driver e importador OCI en `specs/03-isolation-and-oci.md`
- [x] Crear crate `rusticontainer-driver` con `trait ContainerDriver`
- [x] Implementar `LinuxNativeDriver` (`cfg(unix)` con `nix`, namespaces y `cgroups v2`)
- [x] Implementar `ProcessSandboxDriver` (fallback multiplataforma + captura `stdout`/`stderr`)
- [x] Implementar importador `.tar`/`.gz` OCI con deduplicación SHA-256
- [x] Validar con `cargo test` y `flowrust check` / `test` / `build`

## Fase 3 — Jobs en Segundo Plano, Snapshots y Auto-healing
- [x] Especificar jobs y snapshots en `specs/04-jobs-and-healing.md`
- [x] Configurar `@cron` para healthchecks periódicos y auto-reinicio (`DatabaseJobStore`)
- [x] Implementar recolección ligera de métricas y limpieza de capas/logs huérfanos
- [x] Implementar `GET /api/v1/containers/:id/snapshots`, `POST /snapshot` y `POST /rollback`

## Fase 4 — Interfaz Gráfica Opcional (Web Embebida `/ui` + Desktop Tauri)
- [x] Construir frontend ligero compartido en `ui-web/` (Overview, Contenedores, Logs en vivo, Imágenes/Snapshots, Ajustes)
- [x] Servir `/ui` en `rusticontainer-core` condicionado a `ENABLE_UI=true`
- [x] Crear cliente opcional `desktop/` en Tauri con *system tray* y selector de instancias

## Fase 5 — CLI, Empaquetado y Pruebas
- [x] Implementar comandos CLI (`up`, `ps`, `logs`, `stop`, `rm`, `stats`, `snapshot`, `rollback`, `--ui`/`--no-ui`)
- [x] Escribir pruebas `test "..." { ... }` en FlowRust y tests en `rusticontainer-driver` / `rusticontainer-cli`
- [x] Verificar suite completa con `flowrust check`, `flowrust test`, `flowrust build` y `cargo test`

## Fase 6 — OverlayFS y Red Virtual
- [x] Especificar OverlayFS y Red Virtual en `specs/06-overlayfs-and-networking.md`
- [x] Implementar `overlay.rs` (`mount_overlay` / `umount_overlay` Copy-on-Write en Linux + layout multiplataforma)
- [x] Implementar `network.rs` (IPAM `10.47.0.0/16`, `rcbr0` bridge + `veth` + `NAT` en Linux y servidor DNS UDP interno)
- [x] Integrar `driver_start_with_layers` y `GET /api/v1/network/hosts` en `rusticontainer-core`

## Fase 7 — Netlink Directo, OCI Pull Remoto, Seccomp BPF y Reverse Proxy
- [x] Especificar mejoras en `specs/07-netlink-oci-seccomp-proxy.md`
- [x] Implementar `netlink.rs` (`AF_NETLINK` `RTM_NEWLINK`/`RTM_NEWADDR`/`RTM_DELLINK` + `/proc/sys/net/ipv4/ip_forward`)
- [x] Implementar `registry.rs` (OCI Registry v2 pull paralelo con Bearer auth y deduplicación SHA-256)
- [x] Implementar `seccomp.rs` (filtro BPF nativo en `LinuxNativeDriver::start`)
- [x] Implementar Reverse Proxy (`ProxyRoute`, `/api/v1/proxy/routes` y `/proxy/{name}/*`)

## Fase 8 — Compatibilidad OCI Completa, WSL2/Lima y Perfiles Seccomp
- [x] Especificar en `specs/08-oci-config-wsl2-seccomp.md`
- [x] Soportar symlinks seguros, hardlinks y whiteouts `.wh.*` en `oci_importer.rs`
- [x] Extraer `ENTRYPOINT`/`CMD`/`ENV`/`WorkingDir`/`ExposedPorts` (`ImageConfig`) y heredarlos al crear contenedores
- [x] Implementar `vm_driver.rs` (`Wsl2Driver` en Windows y `LimaDriver` en macOS)
- [x] Implementar perfiles `seccomp` configurables (`"default"` | `"relaxed"`) por contenedor

## Fase 9 — Volúmenes, Dockerfile Builder, Exec, Compose y UI Completa
- [x] Restaurar logo hexagonal oficial en `ui-web/logo.png` y `desktop/icons/icon.png`
- [x] Implementar `volumes.rs` y `/api/v1/volumes` (CRUD + montaje bind)
- [x] Implementar `builder.rs` y `POST /api/v1/images/build` (Dockerfile)
- [x] Implementar `exec.rs` y `POST /api/v1/containers/{id}/exec`
- [x] Implementar `compose.rs` y `/api/v1/stacks/*` (`compose.yaml`)
- [x] Añadir vistas `Builds`, `Volumes`, `Stacks`, `Logs & Exec`, acciones en lote y tema Claro/Oscuro en `ui-web/`

## Fase 10 — Logos Transparentes, Hub Search, RustiScout y Compose-to-K8s
- [x] Convertir `logo-dark.png` y `logo-light.png` a PNG RGBA con transparencia alfa real
- [x] Implementar `scout.rs` (`GET /api/v1/images/{id}/scout`) para SBOM y auditoría de capas
- [x] Implementar `search_docker_hub_repos` (`GET /api/v1/images/search`) y buscador en UI
- [x] Implementar `compose_to_k8s_yaml` (`GET /api/v1/stacks/{id}/k8s`) y botón **Export K8s** en UI

## Fase 11 — Agent Sandboxes, MicroVM, Signed Components y Runtime Policy
- [x] Especificar en `specs/10-agent-sandboxes-microvm-signing.md`
- [x] Implementar `microvm_driver.rs` (Firecracker + detección `/dev/kvm`)
- [x] Implementar `signing.rs` (Ed25519 sign/verify + `ImageSignature`)
- [x] Implementar `policy.rs` (`RuntimePolicy` egress allowlist + `pids.max` + `read_only_rootfs`)
- [x] Implementar `/api/v1/sandboxes/*` y vista **Agent Sandboxes** en `ui-web/`

## Fase 12 — Modo Terminal Interactivo (`rusticontainer tui`)
- [x] Implementar `tui.rs` con `ratatui` + `crossterm` (Containers, Images, Volumes, Networks, Live Logs y modal Create Container)
- [x] Añadir subcomando `tui` y pruebas unitarias en `rusticontainer-cli`

## Fase 13 — Distribución Multiplataforma y Releases
- [x] Crear pipeline de GitHub Actions `.github/workflows/release.yml` (Linux `x86_64`/`aarch64`, Windows `x86_64`, macOS `aarch64`/`x86_64` + Tauri Desktop + `SHA256SUMS.txt`)
- [x] Crear unidad `systemd` en `deploy/rusticontainer.service`
- [x] Crear instaladores 1-línea `install.sh` (Linux/macOS) e `install.ps1` (Windows)
- [x] Documentar instalación global y publicación de releases en `README.md`

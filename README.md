# RustiContainer

Runtime y orquestador de contenedores ultra-ligero desarrollado en **FlowRust (`v0.1.13`)** + **Rust nativo**.

## Arquitectura del Monorepo
- `rusticontainer-core/`: Control Plane en FlowRust (`.fr`) con SeaORM, FluentValidation, OpenAPI 3.1 (`/docs`), `@cron` auto-healing, snapshots y `/ui` condicional.
- `rusticontainer-driver/`: Motor de bajo nivel en Rust (`LinuxNativeDriver` con namespaces/`cgroups v2` en Linux, `ProcessSandboxDriver` multiplataforma e importador OCI `.tar`/`.tar.gz` con deduplicación SHA-256).
- `ui-web/`: Dashboard web ligero compartido (HTML/CSS/JS puro, sin Node.js en producción).
- `desktop/`: App de escritorio opcional en **Tauri v2** con *system tray* y selector de instancias.
- `rusticontainer-cli/`: CLI rápido (`up`, `ps`, `logs`, `stop`, `rm`, `stats`, `snapshot`, `rollback`, `--ui`/`--no-ui`).

## Modos de Ejecución
1. **Headless (por defecto, mínimo consumo de RAM):**
   ```powershell
   copy .env.example .env
   cargo run --manifest-path rusticontainer-cli\Cargo.toml -- up --no-ui
   ```
2. **Dashboard Web Embebido (`/ui`):**
   ```powershell
   cargo run --manifest-path rusticontainer-cli\Cargo.toml -- up --ui
   # Abrir http://127.0.0.1:4700/ui (o http://127.0.0.1:4700/docs para Scalar OpenAPI)
   ```
3. **App de Escritorio Opcional (Tauri):**
   ```powershell
   cargo run --manifest-path desktop\Cargo.toml
   ```
4. **Modo Terminal Interactivo (TUI para Linux / PowerShell):**
   ```powershell
   cargo run --manifest-path rusticontainer-cli\Cargo.toml -- tui
   ```

## Instalación Global (Linux, macOS y Windows)

### Linux / macOS (1 línea)
```sh
curl -fsSL https://raw.githubusercontent.com/edwinabreu47/RustiContainer/main/install.sh | sh
```
Para instalar y habilitar el servicio `systemd` en servidores Linux headless:
```sh
curl -fsSL https://raw.githubusercontent.com/edwinabreu47/RustiContainer/main/install.sh | sh -s -- --with-systemd
```

### Windows (PowerShell 1 línea)
```powershell
irm https://raw.githubusercontent.com/edwinabreu47/RustiContainer/main/install.ps1 | iex
```

### Releases y Servicio `systemd`
- Pipeline multiplataforma automático en `.github/workflows/release.yml` (Linux `x86_64`/`aarch64`, Windows `x86_64`, macOS `aarch64`/`x86_64` + paquetes Desktop Tauri).
- Unidad `systemd` para servidores en `deploy/rusticontainer.service`.
- Para publicar un nuevo release:
  ```sh
  git tag v0.1.0 && git push --tags
  ```

## Pruebas y Verificación
```powershell
cargo test --manifest-path rusticontainer-driver\Cargo.toml
cargo test --manifest-path rusticontainer-cli\Cargo.toml
flowrust check rusticontainer-core\src\main.fr
flowrust test rusticontainer-core\src\main.fr
flowrust build rusticontainer-core\src\main.fr
cargo check --manifest-path desktop\Cargo.toml
```

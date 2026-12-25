# 01 — Arquitectura de RustiContainer

## 1. Visión General
**RustiContainer** es un runtime y orquestador de contenedores ultra-ligero escrito en **FlowRust (`v0.1.13`)**, diseñado para minimizar el consumo de memoria y acelerar el arranque frente a daemons tradicionales, manteniendo un aislamiento seguro y una arquitectura estrictamente desacoplada.

```mermaid
flowchart LR
    CLI["CLI (Fase 5)"] -->|REST + SSE| API
    WEB["Web Embebida /ui (ENABLE_UI=true)"] -->|REST + SSE| API
    TAURI["Desktop App (desktop/ Tauri)"] -->|REST + SSE| API

    subgraph Core["rusticontainer-core (FlowRust .fr)"]
        API["API REST + OpenAPI 3.1 (/api/v1/*, /docs, /health/*)"]
        MED["Mediator + FluentValidation"]
        ORM["SeaORM (SQLite / Postgres)"]
        JOBS["DatabaseJobStore + @cron (Auto-healing & Métricas)"]
        SSE["RealtimeHub / SseChannel"]
        API --> MED
        MED --> ORM
        MED --> SSE
        JOBS --> ORM
    end

    subgraph Driver["rusticontainer-driver (Rust nativo)"]
        TRAIT["trait ContainerDriver"]
        LINUX["LinuxNativeDriver (namespaces, cgroups v2, chroot/pivot_root)"]
        SANDBOX["ProcessSandboxDriver (Windows/macOS fallback)"]
        OCI["OCI Layer Importer (.tar/.gz + SHA-256)"]
        TRAIT --> LINUX
        TRAIT --> SANDBOX
    end

    MED --> TRAIT
    MED --> OCI
    JOBS --> TRAIT
```

---

## 2. Separación de Responsabilidades

### 2.1 Control Plane (`rusticontainer-core/`, 100% FlowRust `.fr`)
- **Responsabilidad:** Orquestación, estado persistente, validación de entradas, API REST (`OpenAPI 3.1` + Scalar `/docs`), streaming de logs (`SseChannel` / `RealtimeHub`), jobs en segundo plano (`DatabaseJobStore` + `@cron`) y healthchecks (`/health/live`, `/health/ready`).
- **Regla clave:** No contiene lógica de syscalls ni dependencias de UI/Tauri para compilar o ejecutarse.

### 2.2 Runtime Driver (`rusticontainer-driver/`, Rust nativo vía `[dependencies]`)
- **Responsabilidad:** Interacción de bajo nivel con el sistema operativo y gestión de artefactos OCI, expuesta a FlowRust mediante `use rusticontainer_driver.{...}`:
  - **Linux Native Driver (`cfg(unix)`):** Aislamiento con namespaces (`pid`, `net`, `mnt`, `uts`, `ipc`), límites de CPU/RAM con `cgroups v2`, y rootfs con `chroot`/`pivot_root` usando `nix`.
  - **Process Sandbox Driver (fallback Windows/macOS):** Ejecución supervisada de procesos aislados, captura de `stdout`/`stderr` y lectura de métricas con `sysinfo` para desarrollo local multiplataforma.
  - **Importador OCI:** Descompresión `.tar`/`.gz` (`tar`, `flate2`) y deduplicación por hash SHA-256 (`sha2`).

### 2.3 UI Web Opcional (`ui-web/`, servida en `/ui`)
- **Responsabilidad:** Dashboard ligero (HTML/CSS/JS sin Node.js en producción) embebido en el binario de `rusticontainer-core`.
- **Activación:** Desactivado por defecto (`ENABLE_UI=false`, modo **Headless**). Solo se habilita con `ENABLE_UI=true` o flag `--ui`.

### 2.4 App de Escritorio Opcional (`desktop/`, Rust + Tauri)
- **Responsabilidad:** Cliente nativo de escritorio opcional con *system tray*, control de ciclo de vida del daemon local y cambio rápido entre instancias (local o remota).
- **Desacoplamiento:** Consume exactamente la misma API REST + SSE que la UI Web y el CLI.

---

## 3. Modos de Ejecución

| Modo | Activación | Consumo / Dependencias | Uso Principal |
| :--- | :--- | :--- | :--- |
| **Headless (por defecto)** | `ENABLE_UI=false` | Mínimo RAM; sin assets web ni GUI | Servidores, CI, producción |
| **Web Embebido** | `ENABLE_UI=true` o `--ui` | Sirve `ui-web/` desde `/ui` en el mismo binario | Administración local/remota sin Node.js |
| **Desktop App** | Binario `desktop/` (Tauri) | Cliente nativo conectado a `SERVER_ADDR` | Experiencia de escritorio estilo Docker Desktop |

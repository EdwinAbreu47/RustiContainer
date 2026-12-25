# 08 — Compatibilidad OCI Completa, Driver WSL2/Lima y Perfiles Seccomp

## 1. Configuración OCI (`ImageConfig`)
Al descargar una imagen vía `POST /api/v1/images/pull`, `registry.rs` descarga también el blob `manifest.config.digest` (`application/vnd.oci.image.config.v1+json`) y extrae:
- `Entrypoint` + `Cmd` → `default_command`
- `Env` (`["KEY=VAL", ...]`) → `default_env_json` (`{"KEY":"VAL"}`)
- `WorkingDir` → `working_dir`
- `ExposedPorts` → `exposed_ports_json`

Al crear un contenedor (`POST /api/v1/containers`) sin `command` o `env_json`, el Control Plane hereda automáticamente los valores de `ImageConfig` si la imagen existe en caché.

---

## 2. Symlinks y Whiteouts OCI (`oci_importer.rs`)
- **Symlinks seguros:** valida que `link_name` no sea absoluto ni escape de `dest_dir` mediante `..`. En Unix crea el symlink nativo (`std::os::unix::fs::symlink`); en Windows intenta symlink y si no hay privilegio de desarrollador crea un descriptor de referencia sin abortar la importación.
- **Whiteouts OCI (`.wh.<nombre>` y `.wh..wh..opq`):** registra y aplica la semántica de borrado entre capas de forma segura.

---

## 3. Driver WSL2 (Windows) y Lima (macOS) (`vm_driver.rs`)
- `RUSTICONTAINER_DRIVER=wsl2` en Windows activa `Wsl2Driver`, traduciendo rutas (`E:\...` → `/mnt/e/...`) y ejecutando comandos Linux reales dentro de `wsl.exe`.
- `RUSTICONTAINER_DRIVER=lima` en macOS activa `LimaDriver` sobre `limactl shell`.

---

## 4. Perfiles `seccomp` Configurables (`security_profile`)
- `"default"` (por defecto): bloquea `reboot`, `kexec_load`, `swapon`, `swapoff`, `init_module`, `finit_module`, `delete_module`, `ptrace`, `acct`, `settimeofday`, `bpf`.
- `"relaxed"`: permite `ptrace` y `bpf` para workloads de observabilidad/debugging manteniendo bloqueadas las syscalls destructivas del kernel.

# 06 — OverlayFS (`overlay2`) y Red Virtual (`bridge` + `veth` + `NAT` + DNS Interno)

## 1. OverlayFS (`overlay2` Copy-on-Write)
Cuando un contenedor tiene capas OCI cacheadas en `image_layers` (`ImageLayer.local_path`):
- **Estructura por contenedor (`$RUSTICONTAINER_DATA_DIR/sandboxes/<name>/`):**
  - `upper/`: capa de escritura efímera por contenedor.
  - `work/`: directorio de trabajo requerido por el kernel `overlayfs`.
  - `merged/`: punto de montaje unificado (`lowerdir` + `upperdir`).
- **Linux (`#[cfg(target_os = "linux")]`):** monta con `nix::mount::mount(..., "overlay", "lowerdir=<l1>:<l2>,upperdir=<upper>,workdir=<work>")` en milisegundos y desmonta con `umount2(..., MNT_DETACH)` al detener.

---

## 2. Red Virtual y DNS Interno
- **Subred:** `10.47.0.0/16` (gateway `10.47.0.1` en bridge `rcbr0`).
- **IPAM:** asigna direcciones secuenciales (`10.47.0.2`, `10.47.0.3`, ...) por contenedor y registra `<name>.rusticontainer.local`.
- **Linux NetNS + `veth` + `NAT`:** crea el par `veth-<id>-h` / `veth-<id>-c`, conecta el extremo host al bridge `rcbr0`, mueve el extremo contenedor al `netns` del PID y habilita `MASQUERADE` + `ip_forward=1`.
- **DNS UDP embebido:** servidor DNS ligero RFC 1035 que resuelve registros `A` para `<name>.rusticontainer.local` y `<name>`.
- **Endpoint Control Plane:** `GET /api/v1/network/hosts` expone los registros activos.

# 07 — Netlink Directo, OCI Registry Pull Paralelo, Seccomp BPF y Reverse Proxy

## 1. Netlink Directo (`rusticontainer-driver/src/netlink.rs`, Linux)
Reemplaza las llamadas CLI a `ip` y `sysctl` por syscalls directas sobre sockets `AF_NETLINK` (`NETLINK_ROUTE`):
- `RTM_NEWLINK`: creación del bridge `rcbr0`, activación de interfaz (`IFF_UP`), y eliminación (`RTM_DELLINK`) de `veth`.
- `RTM_NEWADDR`: asignación directa de direcciones IPv4 (`10.47.x.y/16`) sin `fork+exec`.
- `ip_forward`: escritura directa en `/proc/sys/net/ipv4/ip_forward`.

---

## 2. OCI Registry v2 Pull Paralelo (`rusticontainer-driver/src/registry.rs`)
- **Normalización de referencias:** `alpine:latest` → `registry-1.docker.io/library/alpine:latest`, `ghcr.io/org/app:v1` → `ghcr.io/org/app:v1`.
- **Autenticación Bearer:** si `/v2/<repo>/manifests/<tag>` responde `401 Unauthorized` con `WWW-Authenticate: Bearer realm="...",service="...",scope="..."`, solicita automáticamente el token y reintenta.
- **Descarga paralela:** usa `std::thread::scope` para descargar en paralelo todos los blobs de capas (`application/vnd.oci.image.layer.v1.tar+gzip` / `docker.image.rootfs.diff.tar.gzip`), verificando SHA-256 y deduplicando en `layers/<sha256>/`.
- **Endpoint:** `POST /api/v1/images/pull` (`{ "reference": "alpine:latest" }`).

---

## 3. Hardening `seccomp` BPF (`rusticontainer-driver/src/seccomp.rs`, Linux)
- Aplica `prctl(PR_SET_NO_NEW_PRIVS, 1)` y `prctl(PR_SET_SECCOMP, SECCOMP_MODE_FILTER, &prog)` dentro de `pre_exec` en `LinuxNativeDriver::start`.
- Bloquea con `EPERM` syscalls de alto riesgo (`kexec_load`, `reboot`, `swapon`, `swapoff`, `init_module`, `finit_module`, `delete_module`, `ptrace`, `acct`, `settimeofday`, `bpf`) en `x86_64` y `aarch64`.

---

## 4. Reverse Proxy Integrado (`ProxyRoute` + `/api/v1/proxy/*` + `/proxy/*`)
- **Entidad `ProxyRoute`:** `id`, `name` (`@unique`), `path_prefix`, `container_id`, `target_port`, `enabled`, `created_at`.
- **Gestión:** `GET /api/v1/proxy/routes`, `POST /api/v1/proxy/routes`, `DELETE /api/v1/proxy/routes/{id}`.
- **Enrutamiento en vivo:** `GET /proxy/{name}`, `GET /proxy/{name}/{*rest}`, `POST /proxy/{name}/{*rest}` reenvían la petición HTTP hacia la IP del contenedor (`10.47.x.y:target_port` o `127.0.0.1:target_port` en Sandbox).

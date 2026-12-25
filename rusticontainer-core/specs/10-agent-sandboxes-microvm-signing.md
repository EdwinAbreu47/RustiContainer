# 10 — Agent Sandboxes, MicroVM Isolation, Signed Components y Runtime Policy

## 1. MicroVM Isolation (`microvm_driver.rs`)
- `MicroVmDriver` implementa `ContainerDriver` usando **Firecracker** + `/dev/kvm` en Linux.
- Genera la configuración de máquina (`vcpu_count`, `mem_size_mib`, `boot-source`, `rootfs` drive, interfaz `tap`) y reporta disponibilidad real de KVM vía `GET /api/v1/sandboxes/capabilities`.

## 2. Signed Components (`signing.rs` + `ImageSignature`)
- Usa **Ed25519** (`ed25519-dalek`) para firmar digests `sha256:...` de capas OCI (`POST /api/v1/images/{id}/sign`) y verificar criptográficamente su autenticidad (`POST /api/v1/images/{id}/verify`).

## 3. Runtime Policy & Agent Sandboxes (`policy.rs` + `/api/v1/sandboxes/*`)
- `RuntimePolicy`: `allowed_egress_domains`, `read_only_rootfs`, `max_pids`, `allow_exec`.
- `AgentSandbox`: vincula un agente (`claude-code`, `codex`, `copilot`, `custom`) a un contenedor aislado y su `RuntimePolicy`.

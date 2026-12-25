#!/usr/bin/env sh
set -eu

REPO="${RUSTICONTAINER_REPO:-edwinabreu47/RustiContainer}"
INSTALL_DIR="${RUSTICONTAINER_INSTALL_DIR:-/usr/local/bin}"
VERSION="${VERSION:-latest}"
WITH_SYSTEMD=0

for arg in "$@"; do
  case "$arg" in
    --with-systemd) WITH_SYSTEMD=1 ;;
    --version=*) VERSION="${arg#*=}" ;;
    --dir=*) INSTALL_DIR="${arg#*=}" ;;
  esac
done

OS="$(uname -s)"
ARCH="$(uname -m)"

case "$OS" in
  Linux) OS_TAG="linux" ;;
  Darwin) OS_TAG="macos" ;;
  *)
    echo "Error: Sistema operativo no soportado: $OS" >&2
    exit 1
    ;;
esac

case "$ARCH" in
  x86_64|amd64) ARCH_TAG="x86_64" ;;
  aarch64|arm64) ARCH_TAG="aarch64" ;;
  *)
    echo "Error: Arquitectura no soportada: $ARCH" >&2
    exit 1
    ;;
esac

ARCHIVE="rusticontainer-${OS_TAG}-${ARCH_TAG}.tar.gz"

if [ "$VERSION" = "latest" ]; then
  BASE_URL="https://github.com/${REPO}/releases/latest/download"
else
  BASE_URL="https://github.com/${REPO}/releases/download/${VERSION}"
fi

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

echo "Descargando ${ARCHIVE} desde ${BASE_URL}..."
curl -fsSL "${BASE_URL}/${ARCHIVE}" -o "${TMP_DIR}/${ARCHIVE}"

if curl -fsSL "${BASE_URL}/SHA256SUMS.txt" -o "${TMP_DIR}/SHA256SUMS.txt" 2>/dev/null; then
  EXPECTED_HASH="$(grep " ${ARCHIVE}\$" "${TMP_DIR}/SHA256SUMS.txt" | awk '{print $1}' || true)"
  if [ -n "$EXPECTED_HASH" ]; then
    if command -v sha256sum >/dev/null 2>&1; then
      ACTUAL_HASH="$(sha256sum "${TMP_DIR}/${ARCHIVE}" | awk '{print $1}')"
    elif command -v shasum >/dev/null 2>&1; then
      ACTUAL_HASH="$(shasum -a 256 "${TMP_DIR}/${ARCHIVE}" | awk '{print $1}')"
    else
      ACTUAL_HASH="$EXPECTED_HASH"
    fi
    if [ "$ACTUAL_HASH" != "$EXPECTED_HASH" ]; then
      echo "Error: Verificación SHA-256 fallida para ${ARCHIVE}" >&2
      exit 1
    fi
    echo "Checksum SHA-256 verificado."
  fi
fi

tar -xzf "${TMP_DIR}/${ARCHIVE}" -C "${TMP_DIR}"

SUDO=""
if [ ! -w "$INSTALL_DIR" ]; then
  if command -v sudo >/dev/null 2>&1; then
    SUDO="sudo"
  else
    echo "Error: Sin permisos de escritura en ${INSTALL_DIR} y sudo no está disponible." >&2
    exit 1
  fi
fi

$SUDO mkdir -p "$INSTALL_DIR"
$SUDO install -m 0755 "${TMP_DIR}/rusticontainerd" "${INSTALL_DIR}/rusticontainerd"
$SUDO install -m 0755 "${TMP_DIR}/rusticontainer" "${INSTALL_DIR}/rusticontainer"

if [ "$WITH_SYSTEMD" -eq 1 ] && [ "$OS_TAG" = "linux" ] && command -v systemctl >/dev/null 2>&1; then
  echo "Instalando servicio systemd rusticontainer.service..."
  $SUDO mkdir -p /etc/rusticontainer /var/lib/rusticontainer
  if [ ! -f /etc/rusticontainer/env ]; then
    printf "SERVER_ADDR=127.0.0.1:4700\nENABLE_UI=false\nRUSTICONTAINER_DATA_DIR=/var/lib/rusticontainer\n" | $SUDO tee /etc/rusticontainer/env >/dev/null
  fi
  $SUDO install -m 0644 "${TMP_DIR}/rusticontainer.service" /etc/systemd/system/rusticontainer.service
  $SUDO systemctl daemon-reload
  $SUDO systemctl enable --now rusticontainer.service
  echo "Servicio systemd habilitado e iniciado."
fi

echo ""
echo "RustiContainer instalado en ${INSTALL_DIR}:"
echo "  - Daemon: ${INSTALL_DIR}/rusticontainerd"
echo "  - CLI/TUI: ${INSTALL_DIR}/rusticontainer"
echo ""
echo "Comandos rápidos:"
echo "  rusticontainerd              # Iniciar daemon headless"
echo "  ENABLE_UI=true rusticontainerd  # Iniciar con Dashboard Web /ui"
echo "  rusticontainer tui           # Abrir consola interactiva TUI"
echo "  rusticontainer ps            # Listar contenedores"

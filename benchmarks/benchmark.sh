#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BENCH_DIR="$ROOT_DIR/benchmarks"
PORT="${RUSTICONTAINER_BENCH_PORT:-4710}"
ADDR="127.0.0.1:${PORT}"
CSV_FILE="$BENCH_DIR/results.csv"
MD_FILE="$BENCH_DIR/RESULTS.md"

TIMESTAMP="$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
CPU_MODEL="$(awk -F: '/model name/{print $2; exit}' /proc/cpuinfo 2>/dev/null | xargs || echo "unknown")"
CPU_CORES="$(nproc 2>/dev/null || echo "1")"
RAM_TOTAL_MB="$(awk '/MemTotal/{printf "%.0f", $2/1024}' /proc/meminfo 2>/dev/null || echo "0")"
KERNEL_VER="$(uname -r)"

read_rss_mb() {
  local pid="$1"
  if [[ -r "/proc/${pid}/status" ]]; then
    local kb
    kb="$(awk '/^VmRSS:/{print $2}' "/proc/${pid}/status" 2>/dev/null || echo "0")"
    awk "BEGIN { printf \"%.2f\", ${kb:-0} / 1024 }"
  else
    local kb
    kb="$(ps -o rss= -p "$pid" 2>/dev/null | xargs || echo "0")"
    awk "BEGIN { printf \"%.2f\", ${kb:-0} / 1024 }"
  fi
}

now_ms() {
  date +%s%3N
}

# Asegurar que no haya instancias previas de RustiContainer
pkill -f "rusticontainer-core-generated" >/dev/null 2>&1 || true

# 1) Benchmark Docker (si está instalado)
DOCKER_IDLE_MB="N/A"
DOCKER_STARTUP_MS="N/A"
DOCKER_POST_MB="N/A"
DOCKER_STARTED_BY_SCRIPT=0

if command -v docker >/dev/null 2>&1; then
  if ! docker info >/dev/null 2>&1 && command -v dockerd >/dev/null 2>&1; then
    dockerd >/tmp/bench-dockerd.log 2>&1 &
    DOCKERD_PID=$!
    DOCKER_STARTED_BY_SCRIPT=1
    sleep 3
  fi

  if docker info >/dev/null 2>&1; then
    DOCKER_PID="$(pgrep -x dockerd | head -n1 || true)"
    if [[ -n "$DOCKER_PID" ]]; then
      DOCKER_IDLE_MB="$(read_rss_mb "$DOCKER_PID")"
    fi
    T0="$(now_ms)"
    docker run --rm alpine:latest echo ok >/dev/null 2>&1 || true
    T1="$(now_ms)"
    DOCKER_STARTUP_MS="$((T1 - T0))"
    if [[ -n "$DOCKER_PID" ]]; then
      DOCKER_POST_MB="$(read_rss_mb "$DOCKER_PID")"
    fi
  fi

  if [[ "$DOCKER_STARTED_BY_SCRIPT" -eq 1 ]]; then
    kill "$DOCKERD_PID" >/dev/null 2>&1 || true
    wait "$DOCKERD_PID" >/dev/null 2>&1 || true
  fi
fi

# 2) Benchmark RustiContainer (Headless ENABLE_UI=false)
BIN_REL="$ROOT_DIR/rusticontainer-core/.flowrust/generated/target/release/rusticontainer-core-generated"
if [[ ! -x "$BIN_REL" ]]; then
  BIN_REL="$ROOT_DIR/rusticontainer-core/.flowrust/generated/target/debug/rusticontainer-core-generated"
fi
if [[ ! -x "$BIN_REL" ]]; then
  (cd "$ROOT_DIR" && flowrust build rusticontainer-core/src/main.fr)
fi

BENCH_DATA="$ROOT_DIR/data-bench"
mkdir -p "$BENCH_DATA"

ENABLE_UI=false \
SERVER_ADDR="$ADDR" \
RUSTICONTAINER_DATA_DIR="$BENCH_DATA" \
DATABASE_URL="sqlite://${BENCH_DATA}/bench.db?mode=rwc" \
JWT_SECRET="bench-secret-key" \
RATE_LIMIT_MAX=1000 \
"$BIN_REL" >/tmp/bench-rusticontainer.log 2>&1 &
RC_PID=$!

trap 'kill "$RC_PID" >/dev/null 2>&1 || true; rm -rf "$BENCH_DATA"' EXIT

for _ in $(seq 1 40); do
  if curl -fsS "http://${ADDR}/health/live" >/dev/null 2>&1; then
    break
  fi
  sleep 0.2
done

RC_IDLE_MB="$(read_rss_mb "$RC_PID")"

T0="$(now_ms)"
CREATE_JSON="$(curl -fsS -X POST "http://${ADDR}/api/v1/containers" \
  -H "Content-Type: application/json" \
  -d '{"name":"bench-box","image":"alpine:latest","command":"echo ok","cpu_limit":0.5,"memory_limit_mb":64}')"
CID="$(printf "%s" "$CREATE_JSON" | sed -n 's/.*"id":\([0-9]*\).*/\1/p' | head -n1)"
curl -fsS -X POST "http://${ADDR}/api/v1/containers/${CID}/start" >/dev/null
T1="$(now_ms)"
RC_STARTUP_MS="$((T1 - T0))"
RC_POST_MB="$(read_rss_mb "$RC_PID")"

curl -fsS -X POST "http://${ADDR}/api/v1/containers/${CID}/stop" >/dev/null || true
curl -fsS -X DELETE "http://${ADDR}/api/v1/containers/${CID}" >/dev/null || true

kill "$RC_PID" >/dev/null 2>&1 || true
wait "$RC_PID" >/dev/null 2>&1 || true

if [[ ! -f "$CSV_FILE" ]]; then
  echo "timestamp,os,kernel,cpu,cores,ram_total_mb,runtime,idle_rss_mb,startup_ms,post_load_rss_mb" > "$CSV_FILE"
fi
echo "${TIMESTAMP},Linux,${KERNEL_VER},\"${CPU_MODEL}\",${CPU_CORES},${RAM_TOTAL_MB},docker,${DOCKER_IDLE_MB},${DOCKER_STARTUP_MS},${DOCKER_POST_MB}" >> "$CSV_FILE"
echo "${TIMESTAMP},Linux,${KERNEL_VER},\"${CPU_MODEL}\",${CPU_CORES},${RAM_TOTAL_MB},rusticontainer-headless,${RC_IDLE_MB},${RC_STARTUP_MS},${RC_POST_MB}" >> "$CSV_FILE"

cat > "$MD_FILE" <<EOF
# Resultados de Benchmark — Docker vs. RustiContainer (Headless)

- **Fecha (UTC):** ${TIMESTAMP}
- **Sistema:** Linux (Kernel \`${KERNEL_VER}\`)
- **CPU:** ${CPU_MODEL} (${CPU_CORES} cores)
- **RAM Total:** ${RAM_TOTAL_MB} MiB

| Runtime | RSS en Reposo (MiB) | Carga de Arranque (ms) | RSS Post-Carga (MiB) |
| :--- | ---: | ---: | ---: |
| Docker | ${DOCKER_IDLE_MB} | ${DOCKER_STARTUP_MS} | ${DOCKER_POST_MB} |
| RustiContainer (Headless) | ${RC_IDLE_MB} | ${RC_STARTUP_MS} | ${RC_POST_MB} |
EOF

echo "Benchmark completado. Resultados guardados en $MD_FILE y $CSV_FILE"

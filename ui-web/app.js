const defaultApi = window.location.protocol.startsWith("http") && window.location.pathname.startsWith("/ui")
  ? window.location.origin
  : (localStorage.getItem("rc_api_base") || "http://127.0.0.1:4700");

let apiBase = defaultApi;
let streaming = true;
let containersCache = [];
const selectedIds = new Set();
const cpuHistory = [];
const ramHistory = [];

// Theme init
const savedTheme = localStorage.getItem("rc_theme") || "dark";
document.documentElement.setAttribute("data-theme", savedTheme);

function syncThemeLogo(theme) {
  const logoEl = document.getElementById("brand-logo");
  if (!logoEl) return;
  const isHttpUi = window.location.protocol.startsWith("http") && window.location.pathname.startsWith("/ui");
  const prefix = isHttpUi ? "/ui/" : "";
  logoEl.src = theme === "light" ? `${prefix}logo-light.png` : `${prefix}logo-dark.png`;
}
syncThemeLogo(savedTheme);

function toast(msg) {
  const el = document.getElementById("toast");
  el.textContent = msg;
  el.classList.remove("hidden");
  setTimeout(() => el.classList.add("hidden"), 2600);
}

async function api(path, options = {}) {
  const res = await fetch(`${apiBase}${path}`, {
    headers: { "Content-Type": "application/json", ...(options.headers || {}) },
    ...options,
  });
  if (res.status === 204) return null;
  const json = await res.json();
  if (!res.ok || json.success === false) {
    throw new Error(json.message || json.mensaje || `HTTP ${res.status}`);
  }
  return json.data !== undefined ? json.data : json;
}

function setView(viewName) {
  document.querySelectorAll(".nav-btn").forEach((b) => {
    b.classList.toggle("active", b.dataset.view === viewName);
  });
  document.querySelectorAll(".view").forEach((v) => {
    v.classList.toggle("active", v.id === `view-${viewName}`);
  });
}

function renderSparkline(svgId, values, maxVal, color) {
  const svg = document.getElementById(svgId);
  if (!svg || values.length === 0) return;
  const w = 300;
  const h = 70;
  const pts = values.map((v, i) => {
    const x = values.length === 1 ? w : (i / (values.length - 1)) * w;
    const y = h - Math.min(1, Math.max(0, v / Math.max(1, maxVal))) * (h - 10) - 5;
    return `${x.toFixed(1)},${y.toFixed(1)}`;
  }).join(" ");
  svg.innerHTML = `<polyline fill="none" stroke="${color}" stroke-width="2.2" points="${pts}" />`;
}

function updateBulkBar() {
  const bar = document.getElementById("bulk-bar");
  const cnt = document.getElementById("bulk-count");
  if (selectedIds.size > 0) {
    bar.classList.remove("hidden");
    cnt.textContent = `${selectedIds.size} seleccionados`;
  } else {
    bar.classList.add("hidden");
  }
}

async function loadStats() {
  try {
    const s = await api("/api/v1/system/stats");
    document.getElementById("hdr-cpu").textContent = `${s.cpu_usage_percent.toFixed(1)}%`;
    document.getElementById("hdr-ram").textContent = `${s.memory_used_mb} MB / ${s.memory_total_mb} MB`;
    document.getElementById("sb-cpu").textContent = `${s.cpu_usage_percent.toFixed(1)}%`;
    document.getElementById("sb-ram").textContent = `${(s.memory_used_mb / 1024).toFixed(2)} GB`;
    document.getElementById("sb-disk").textContent = `${s.disk_used_gb.toFixed(1)} GB / ${s.disk_total_gb.toFixed(1)} GB`;
    document.getElementById("driver-badge").textContent = `${s.os_name} · ${s.driver_mode}`;
    document.getElementById("engine-status-text").textContent = `Engine running (${s.containers_running} active)`;
    document.getElementById("api-dot").style.background = "#22c55e";

    cpuHistory.push(s.cpu_usage_percent);
    ramHistory.push(s.memory_used_mb);
    if (cpuHistory.length > 24) cpuHistory.shift();
    if (ramHistory.length > 24) ramHistory.shift();
    renderSparkline("cpu-chart", cpuHistory, 100, "#f97316");
    renderSparkline("ram-chart", ramHistory, s.memory_total_mb || 16384, "#22c55e");
  } catch (e) {
    document.getElementById("api-dot").style.background = "#ef4444";
    document.getElementById("engine-status-text").textContent = `Disconnected (${e.message})`;
  }
}

function renderContainersTable() {
  const q = (document.getElementById("container-filter").value || document.getElementById("global-search").value || "").toLowerCase();
  const onlyRun = document.getElementById("only-running-toggle").checked;
  const tbody = document.getElementById("containers-tbody");
  tbody.innerHTML = "";

  const filtered = containersCache.filter((c) => {
    if (onlyRun && c.status !== "running") return false;
    if (q && !c.name.toLowerCase().includes(q) && !c.image.toLowerCase().includes(q)) return false;
    return true;
  });

  for (const c of filtered) {
    const dotCls = c.status === "running" ? "dot-running" : (c.status === "stopped" ? "dot-stopped" : "dot-created");
    const checked = selectedIds.has(c.id) ? "checked" : "";
    const tr = document.createElement("tr");
    tr.innerHTML = `
      <td><input type="checkbox" class="row-check" data-id="${c.id}" ${checked} /></td>
      <td><span class="status-pill"><span class="dot ${dotCls}"></span><strong>${c.name}</strong></span></td>
      <td>#${c.id}</td>
      <td>${c.image}</td>
      <td><code>${c.ports_json || "[]"}</code></td>
      <td><span class="badge-sec">${c.security_profile || "default"}</span></td>
      <td>${c.started_at || "-"}</td>
      <td>${c.cpu_limit} vCPU / ${c.memory_limit_mb} MB</td>
      <td class="row-actions">
        ${c.status !== "running"
          ? `<button class="btn btn-primary btn-sm" onclick="containerAction(${c.id}, 'start')">▶ Start</button>`
          : `<button class="btn btn-secondary btn-sm" onclick="containerAction(${c.id}, 'stop')">■ Stop</button>`}
        <button class="btn btn-secondary btn-sm" onclick="containerAction(${c.id}, 'restart')">↻</button>
        <button class="btn btn-secondary btn-sm" onclick="openLogsFor(${c.id})">Exec/Logs</button>
        <button class="btn btn-danger btn-sm" onclick="deleteContainer(${c.id})">🗑</button>
      </td>
    `;
    tbody.appendChild(tr);
  }

  tbody.querySelectorAll(".row-check").forEach((cb) => {
    cb.addEventListener("change", (e) => {
      const id = parseInt(e.target.dataset.id, 10);
      if (e.target.checked) selectedIds.add(id);
      else selectedIds.delete(id);
      updateBulkBar();
    });
  });
  updateBulkBar();
}

async function loadContainers() {
  containersCache = await api("/api/v1/containers?per_page=100");
  renderContainersTable();

  const logSel = document.getElementById("log-container-select");
  const snapSel = document.getElementById("snap-container-select");
  const pxSel = document.getElementById("px-container");
  const prevLog = logSel.value;
  const prevSnap = snapSel.value;
  const prevPx = pxSel.value;

  logSel.innerHTML = "";
  snapSel.innerHTML = "";
  pxSel.innerHTML = "";

  if (containersCache.length === 0) {
    const emptyOpt = () => new Option("Sin contenedores (crea uno primero)", "", true, true);
    const o1 = emptyOpt(); o1.disabled = true;
    const o2 = emptyOpt(); o2.disabled = true;
    const o3 = emptyOpt(); o3.disabled = true;
    logSel.add(o1);
    snapSel.add(o2);
    pxSel.add(o3);
    return;
  }

  for (const c of containersCache) {
    logSel.add(new Option(`${c.name} (#${c.id})`, c.id));
    snapSel.add(new Option(`${c.name} (#${c.id})`, c.id));
    pxSel.add(new Option(`${c.name} (#${c.id})`, c.id));
  }

  if (prevLog) logSel.value = prevLog;
  if (prevSnap) snapSel.value = prevSnap;
  if (prevPx) pxSel.value = prevPx;
}

window.openLogsFor = async (id) => {
  document.getElementById("log-container-select").value = id;
  setView("logs");
  await loadLiveLogs();
};

window.containerAction = async (id, action) => {
  try {
    await api(`/api/v1/containers/${id}/${action}`, { method: "POST" });
    toast(`Contenedor #${id}: ${action}`);
    await refreshAll();
  } catch (e) {
    toast(`Error: ${e.message}`);
  }
};

window.deleteContainer = async (id) => {
  try {
    await api(`/api/v1/containers/${id}`, { method: "DELETE" });
    selectedIds.delete(id);
    toast(`Contenedor #${id} eliminado`);
    await refreshAll();
  } catch (e) {
    toast(`Error: ${e.message}`);
  }
};

async function loadImages() {
  const imgs = await api("/api/v1/images?per_page=100");
  const tbody = document.getElementById("images-tbody");
  tbody.innerHTML = "";
  for (const img of imgs) {
    const tr = document.createElement("tr");
    tr.innerHTML = `
      <td>#${img.id}</td>
      <td><strong>${img.tag}</strong></td>
      <td><code>${img.digest.slice(0, 28)}...</code></td>
      <td>${(img.size_bytes / 1024).toFixed(1)} KB</td>
      <td class="row-actions">
        <button class="btn btn-secondary btn-sm" onclick="scoutImage(${img.id})">🛡 Scout</button>
        <button class="btn btn-secondary btn-sm" onclick="signImage(${img.id})">✍ Sign</button>
        <button class="btn btn-secondary btn-sm" onclick="verifyImage(${img.id})">✓ Verify</button>
        <button class="btn btn-danger btn-sm" onclick="deleteImage(${img.id})">Eliminar</button>
      </td>
    `;
    tbody.appendChild(tr);
  }

  const cfgs = await api("/api/v1/images/configs?per_page=50");
  const ctbody = document.getElementById("configs-tbody");
  ctbody.innerHTML = "";
  for (const cfg of cfgs) {
    const tr = document.createElement("tr");
    tr.innerHTML = `
      <td><strong>${cfg.tag}</strong></td>
      <td><code>${cfg.default_command}</code></td>
      <td><code>${cfg.working_dir}</code></td>
      <td><code>${cfg.exposed_ports_json}</code></td>
    `;
    ctbody.appendChild(tr);
  }
}

window.deleteImage = async (id) => {
  try {
    await api(`/api/v1/images/${id}`, { method: "DELETE" });
    toast("Imagen eliminada");
    await loadImages();
  } catch (e) {
    toast(`Error: ${e.message}`);
  }
};

window.scoutImage = async (id) => {
  try {
    const rep = await api(`/api/v1/images/${id}/scout`);
    alert(`RustiScout Report (Riesgo: ${rep.risk_score})\nOS: ${rep.os_release}\nArchivos: ${rep.total_files} (${(rep.total_bytes / 1024).toFixed(1)} KB)\nPaquetes SBOM: ${rep.sbom_packages.length}\nHallazgos: ${rep.findings.length}`);
  } catch (e) {
    toast(`Error Scout: ${e.message}`);
  }
};

window.signImage = async (id) => {
  try {
    const sig = await api(`/api/v1/images/${id}/sign`, { method: "POST" });
    toast(`Imagen #${id} firmada (Ed25519: ${sig.signature_hex.slice(0, 14)}...)`);
  } catch (e) {
    toast(`Error Sign: ${e.message}`);
  }
};

window.verifyImage = async (id) => {
  try {
    const valid = await api(`/api/v1/images/${id}/verify`, { method: "POST" });
    toast(valid ? `✓ Firma Ed25519 VÁLIDA para imagen #${id}` : `✗ Firma INVÁLIDA`);
  } catch (e) {
    toast(`Error Verify: ${e.message}`);
  }
};

window.pullFromHub = async (repo) => {
  document.getElementById("pull-ref").value = `${repo}:latest`;
  try {
    toast(`Descargando ${repo}:latest...`);
    await api("/api/v1/images/pull", {
      method: "POST",
      body: JSON.stringify({ reference: `${repo}:latest` }),
    });
    toast(`${repo}:latest descargado`);
    await loadImages();
  } catch (e) {
    toast(`Error: ${e.message}`);
  }
};

async function loadVolumes() {
  const vols = await api("/api/v1/volumes?per_page=100");
  const tbody = document.getElementById("volumes-tbody");
  tbody.innerHTML = "";
  for (const v of vols) {
    const tr = document.createElement("tr");
    tr.innerHTML = `
      <td>#${v.id}</td>
      <td><strong>${v.name}</strong></td>
      <td><span class="badge-sec">${v.driver}</span></td>
      <td><code>${v.mount_path}</code></td>
      <td><button class="btn btn-secondary btn-sm" onclick="backupVolume('${v.name}')">Backup</button> <button class="btn btn-danger btn-sm" onclick="deleteVolume(${v.id})">Eliminar</button></td>
    `;
    tbody.appendChild(tr);
  }
}

window.deleteVolume = async (id) => {
  try {
    await api(`/api/v1/volumes/${id}`, { method: "DELETE" });
    toast("Volumen eliminado");
    await loadVolumes();
  } catch (e) {
    toast(`Error: ${e.message}`);
  }
};

async function loadStacks() {
  const stacks = await api("/api/v1/stacks?per_page=50");
  const tbody = document.getElementById("stacks-tbody");
  tbody.innerHTML = "";
  for (const s of stacks) {
    const dotCls = s.status === "running" ? "dot-running" : "dot-stopped";
    const tr = document.createElement("tr");
    tr.innerHTML = `
      <td>#${s.id}</td>
      <td><strong>${s.name}</strong></td>
      <td><span class="status-pill"><span class="dot ${dotCls}"></span>${s.status}</span></td>
      <td>${s.services_count}</td>
      <td class="row-actions">
        <button class="btn btn-secondary btn-sm" onclick="exportK8s(${s.id})">Export K8s</button>
        <button class="btn btn-secondary btn-sm" onclick="stackDown(${s.id})">Down</button>
        <button class="btn btn-danger btn-sm" onclick="deleteStack(${s.id})">Eliminar</button>
      </td>
    `;
    tbody.appendChild(tr);
  }
}

window.stackDown = async (id) => {
  try {
    await api(`/api/v1/stacks/${id}/down`, { method: "POST" });
    toast("Stack detenido");
    await refreshAll();
  } catch (e) {
    toast(`Error: ${e.message}`);
  }
};

window.exportK8s = async (id) => {
  try {
    const yaml = await api(`/api/v1/stacks/${id}/k8s`);
    document.getElementById("k8s-output").textContent = yaml;
    document.getElementById("k8s-panel").classList.remove("hidden");
  } catch (e) {
    toast(`Error: ${e.message}`);
  }
};

window.deleteStack = async (id) => {
  try {
    await api(`/api/v1/stacks/${id}`, { method: "DELETE" });
    toast("Stack eliminado");
    await loadStacks();
  } catch (e) {
    toast(`Error: ${e.message}`);
  }
};

async function loadSandboxes() {
  try {
    const caps = await api("/api/v1/sandboxes/capabilities");
    document.getElementById("kvm-badge").textContent = `KVM: ${caps.kvm_available ? "Disponible" : "No disponible"} · Modo: ${caps.recommended_mode}`;
  } catch (_) {}

  const list = await api("/api/v1/sandboxes?per_page=50");
  const tbody = document.getElementById("sandboxes-tbody");
  tbody.innerHTML = "";
  for (const sb of list) {
    const dotCls = sb.status === "running" ? "dot-running" : "dot-stopped";
    let egress = "unrestricted";
    try {
      const p = JSON.parse(sb.policy_json || "{}");
      if (p.allowed_egress_domains && p.allowed_egress_domains.length) {
        egress = p.allowed_egress_domains.join(", ");
      }
    } catch (_) {}
    const tr = document.createElement("tr");
    tr.innerHTML = `
      <td>#${sb.id}</td>
      <td><strong>${sb.name}</strong></td>
      <td><span class="badge-sec">${sb.agent_type}</span></td>
      <td><code>${sb.isolation_mode}</code></td>
      <td><span class="status-pill"><span class="dot ${dotCls}"></span>${sb.status}</span></td>
      <td><code>${egress}</code></td>
      <td class="row-actions">
        <button class="btn btn-secondary btn-sm" onclick="stopSandbox(${sb.id})">Stop</button>
        <button class="btn btn-danger btn-sm" onclick="deleteSandbox(${sb.id})">Eliminar</button>
      </td>
    `;
    tbody.appendChild(tr);
  }
}

window.stopSandbox = async (id) => {
  try {
    await api(`/api/v1/sandboxes/${id}/stop`, { method: "POST" });
    toast("Sandbox detenido");
    await refreshAll();
  } catch (e) {
    toast(`Error: ${e.message}`);
  }
};

window.deleteSandbox = async (id) => {
  try {
    await api(`/api/v1/sandboxes/${id}`, { method: "DELETE" });
    toast("Sandbox eliminado");
    await refreshAll();
  } catch (e) {
    toast(`Error: ${e.message}`);
  }
};

async function loadSnapshots() {
  const cid = document.getElementById("snap-container-select").value;
  const tbody = document.getElementById("snapshots-tbody");
  tbody.innerHTML = "";
  if (!cid) return;
  const snaps = await api(`/api/v1/containers/${cid}/snapshots?per_page=50`);
  for (const s of snaps) {
    const tr = document.createElement("tr");
    tr.innerHTML = `
      <td>#${s.id}</td>
      <td>${s.label}</td>
      <td>${s.created_at}</td>
      <td><button class="btn btn-secondary btn-sm" onclick="rollbackTo(${cid}, ${s.id})">Rollback</button></td>
    `;
    tbody.appendChild(tr);
  }
}

window.rollbackTo = async (cid, snapId) => {
  try {
    await api(`/api/v1/containers/${cid}/rollback`, {
      method: "POST",
      body: JSON.stringify({ snapshot_id: snapId }),
    });
    toast("Rollback aplicado");
    await refreshAll();
  } catch (e) {
    toast(`Error: ${e.message}`);
  }
};

async function loadNetworkAndProxy() {
  const hosts = await api("/api/v1/network/hosts");
  const ntbody = document.getElementById("network-tbody");
  ntbody.innerHTML = "";
  for (const h of hosts) {
    const tr = document.createElement("tr");
    tr.innerHTML = `
      <td><strong>${h.container_name}</strong></td>
      <td><code>${h.hostname}</code></td>
      <td><code>${h.ip_address}</code></td>
      <td>${h.bridge}</td>
    `;
    ntbody.appendChild(tr);
  }

  const routes = await api("/api/v1/proxy/routes?per_page=50");
  const ptbody = document.getElementById("proxy-tbody");
  ptbody.innerHTML = "";
  for (const r of routes) {
    const tr = document.createElement("tr");
    const tlsBadge = r.tls_enabled ? `<span class="badge-sec">TLS: ${r.domain || r.name}</span>` : `<button class="btn btn-secondary btn-sm" onclick="enableProxyTls(${r.id})">Activar TLS</button>`;
    const wakeBadge = r.auto_wake ? `Wake-on-HTTP (${r.idle_timeout_secs || 0}s)` : "Siempre activo";
    tr.innerHTML = `
      <td>#${r.id}</td>
      <td><strong>${r.name}</strong></td>
      <td><a href="${apiBase}/proxy/${r.name}" target="_blank" style="color:var(--accent)">/proxy/${r.name}</a></td>
      <td>${tlsBadge}</td>
      <td>${wakeBadge}</td>
      <td>${r.target_port}</td>
      <td><button class="btn btn-danger btn-sm" onclick="deleteProxyRoute(${r.id})">Eliminar</button></td>
    `;
    ptbody.appendChild(tr);
  }
}

window.enableProxyTls = async (id) => {
  try {
    await api(`/api/v1/proxy/routes/${id}/tls`, { method: "POST", body: JSON.stringify({}) });
    toast("Certificado TLS activado");
    await loadNetworkAndProxy();
  } catch (e) {
    toast(`Error: ${e.message}`);
  }
};

async function loadSecrets() {
  try {
    const secrets = await api("/api/v1/secrets?per_page=100");
    const tbody = document.getElementById("vault-tbody");
    if (!tbody) return;
    tbody.innerHTML = "";
    for (const s of secrets) {
      const tr = document.createElement("tr");
      tr.innerHTML = `
        <td>#${s.id}</td>
        <td><strong>${s.name}</strong></td>
        <td><span class="badge-sec">AES-256-GCM Cifrado</span></td>
        <td>${s.created_at}</td>
        <td><button class="btn btn-danger btn-sm" onclick="deleteSecret(${s.id})">Eliminar</button></td>
      `;
      tbody.appendChild(tr);
    }
  } catch (_) {}
}

window.deleteSecret = async (id) => {
  try {
    await api(`/api/v1/secrets/${id}`, { method: "DELETE" });
    toast("Secreto eliminado");
    await loadSecrets();
  } catch (e) {
    toast(`Error: ${e.message}`);
  }
};

window.loadVolumeBackups = async (volName) => {
  if (!volName) return;
  document.getElementById("bak-vol-name").value = volName;
  try {
    const baks = await api(`/api/v1/volumes/${encodeURIComponent(volName)}/backups?per_page=20`);
    const tbody = document.getElementById("backups-tbody");
    tbody.innerHTML = "";
    for (const b of baks) {
      const tr = document.createElement("tr");
      tr.innerHTML = `
        <td>#${b.id}</td>
        <td>${b.volume_name}</td>
        <td>${b.size_bytes} B</td>
        <td>${b.encrypted ? "AES-256-GCM" : "tar.gz"}</td>
        <td><code>${String(b.sha256).slice(0, 14)}...</code></td>
        <td><button class="btn btn-secondary btn-sm" onclick="restoreBackup('${b.volume_name}', ${b.id})">Restaurar</button></td>
      `;
      tbody.appendChild(tr);
    }
  } catch (e) {
    toast(`Error: ${e.message}`);
  }
};

window.backupVolume = async (volName) => {
  try {
    await api(`/api/v1/volumes/${encodeURIComponent(volName)}/backup`, {
      method: "POST",
      body: JSON.stringify({ encrypt: true }),
    });
    toast(`Backup cifrado creado para ${volName}`);
    await window.loadVolumeBackups(volName);
  } catch (e) {
    toast(`Error: ${e.message}`);
  }
};

window.restoreBackup = async (volName, bid) => {
  try {
    await api(`/api/v1/volumes/${encodeURIComponent(volName)}/restore/${bid}`, { method: "POST" });
    toast(`Volumen ${volName} restaurado`);
  } catch (e) {
    toast(`Error: ${e.message}`);
  }
};

window.deleteProxyRoute = async (id) => {
  try {
    await api(`/api/v1/proxy/routes/${id}`, { method: "DELETE" });
    toast("Ruta eliminada");
    await loadNetworkAndProxy();
  } catch (e) {
    toast(`Error: ${e.message}`);
  }
};

async function loadLiveLogs() {
  if (!streaming) return;
  const cid = document.getElementById("log-container-select").value;
  if (!cid) return;
  try {
    const lines = await api(`/api/v1/containers/${cid}/logs/live`);
    const consoleEl = document.getElementById("logs-console");
    consoleEl.textContent = lines.length ? lines.join("\n") : "(Sin logs en stdout/stderr todavía)";
    consoleEl.scrollTop = consoleEl.scrollHeight;
  } catch (_) {}
}

async function refreshAll() {
  await loadStats();
  await loadContainers();
  await loadImages();
  await loadVolumes();
  await loadSecrets();
  await loadStacks();
  await loadSandboxes();
  await loadSnapshots();
  await loadNetworkAndProxy();
  await loadLiveLogs();
}

document.querySelectorAll(".nav-btn").forEach((btn) => {
  btn.addEventListener("click", () => setView(btn.dataset.view));
});
document.querySelectorAll("[data-jump]").forEach((btn) => {
  btn.addEventListener("click", () => setView(btn.dataset.jump));
});

document.getElementById("theme-toggle-btn").addEventListener("click", () => {
  const cur = document.documentElement.getAttribute("data-theme") || "dark";
  const next = cur === "dark" ? "light" : "dark";
  document.documentElement.setAttribute("data-theme", next);
  localStorage.setItem("rc_theme", next);
  syncThemeLogo(next);
  toast(`Tema ${next === "light" ? "Claro" : "Oscuro"} activado`);
});

document.getElementById("select-all-c").addEventListener("change", (e) => {
  if (e.target.checked) {
    containersCache.forEach((c) => selectedIds.add(c.id));
  } else {
    selectedIds.clear();
  }
  renderContainersTable();
});

async function runBulk(action) {
  for (const id of Array.from(selectedIds)) {
    try {
      if (action === "delete") {
        await api(`/api/v1/containers/${id}`, { method: "DELETE" });
        selectedIds.delete(id);
      } else {
        await api(`/api/v1/containers/${id}/${action}`, { method: "POST" });
      }
    } catch (_) {}
  }
  toast(`Acción en lote (${action}) completada`);
  await refreshAll();
}

document.getElementById("bulk-start-btn").addEventListener("click", () => runBulk("start"));
document.getElementById("bulk-stop-btn").addEventListener("click", () => runBulk("stop"));
document.getElementById("bulk-del-btn").addEventListener("click", () => runBulk("delete"));

document.getElementById("refresh-btn").addEventListener("click", refreshAll);
document.getElementById("container-filter").addEventListener("input", renderContainersTable);
document.getElementById("global-search").addEventListener("input", renderContainersTable);
document.getElementById("only-running-toggle").addEventListener("change", renderContainersTable);

document.getElementById("toggle-charts-btn").addEventListener("click", (e) => {
  const panel = document.getElementById("charts-panel");
  const hidden = panel.classList.toggle("hidden");
  e.target.textContent = hidden ? "Show charts" : "Hide charts";
});

document.getElementById("open-create-btn").addEventListener("click", () => {
  document.getElementById("create-modal").classList.remove("hidden");
});
document.getElementById("close-create-btn").addEventListener("click", () => {
  document.getElementById("create-modal").classList.add("hidden");
});

document.getElementById("create-container-form").addEventListener("submit", async (e) => {
  e.preventDefault();
  const cmdVal = document.getElementById("c-cmd").value.trim();
  const portsVal = document.getElementById("c-ports").value.trim();
  const volsVal = document.getElementById("c-vols").value.trim();
  try {
    await api("/api/v1/containers", {
      method: "POST",
      body: JSON.stringify({
        name: document.getElementById("c-name").value,
        image: document.getElementById("c-image").value,
        command: cmdVal || null,
        cpu_limit: parseFloat(document.getElementById("c-cpu").value) || 0.5,
        memory_limit_mb: parseInt(document.getElementById("c-mem").value, 10) || 128,
        ports_json: portsVal || null,
        volumes_json: volsVal || null,
        security_profile: document.getElementById("c-seccomp").value,
      }),
    });
    document.getElementById("create-modal").classList.add("hidden");
    toast("Contenedor creado");
    await refreshAll();
  } catch (err) {
    toast(`Error: ${err.message}`);
  }
});

document.getElementById("pull-image-form").addEventListener("submit", async (e) => {
  e.preventDefault();
  try {
    toast("Descargando imagen OCI en paralelo...");
    await api("/api/v1/images/pull", {
      method: "POST",
      body: JSON.stringify({ reference: document.getElementById("pull-ref").value }),
    });
    toast("Imagen OCI descargada");
    await loadImages();
  } catch (err) {
    toast(`Error: ${err.message}`);
  }
});

document.getElementById("hub-search-form").addEventListener("submit", async (e) => {
  e.preventDefault();
  const q = document.getElementById("hub-q").value.trim();
  try {
    const list = await api(`/api/v1/images/search?q=${encodeURIComponent(q)}`);
    const tbody = document.getElementById("hub-tbody");
    tbody.innerHTML = "";
    for (const r of list) {
      const tr = document.createElement("tr");
      tr.innerHTML = `
        <td><strong>${r.repo_name}</strong></td>
        <td class="muted">${(r.short_description || "").slice(0, 60)}</td>
        <td>★ ${r.star_count}</td>
        <td>${r.is_official ? "✓" : "-"}</td>
        <td><button class="btn btn-primary btn-sm" onclick="pullFromHub('${r.repo_name}')">Pull</button></td>
      `;
      tbody.appendChild(tr);
    }
  } catch (err) {
    toast(`Error búsqueda: ${err.message}`);
  }
});

document.getElementById("close-k8s-btn").addEventListener("click", () => {
  document.getElementById("k8s-panel").classList.add("hidden");
});

let selectedUploadFile = null;

document.getElementById("img-pick-btn").addEventListener("click", () => {
  document.getElementById("img-file-picker").click();
});

document.getElementById("img-file-picker").addEventListener("change", (e) => {
  const f = e.target.files[0];
  if (f) {
    selectedUploadFile = f;
    document.getElementById("img-path").value = f.name;
    toast(`Archivo seleccionado: ${f.name}`);
  }
});

document.getElementById("import-image-form").addEventListener("submit", async (e) => {
  e.preventDefault();
  const tagVal = document.getElementById("img-tag").value.trim();
  const pathVal = document.getElementById("img-path").value.trim();
  try {
    if (selectedUploadFile && pathVal === selectedUploadFile.name) {
      toast("Subiendo e importando archivo...");
      const res = await fetch(`${apiBase}/api/v1/images/upload?tag=${encodeURIComponent(tagVal)}&filename=${encodeURIComponent(selectedUploadFile.name)}`, {
        method: "POST",
        body: selectedUploadFile,
      });
      const json = await res.json();
      if (!res.ok || json.success === false) {
        throw new Error(json.message || json.mensaje || `HTTP ${res.status}`);
      }
      selectedUploadFile = null;
      document.getElementById("img-file-picker").value = "";
      toast("Imagen subida e importada");
    } else {
      if (!pathVal) return toast("Elige un archivo o escribe una ruta local");
      await api("/api/v1/images/import", {
        method: "POST",
        body: JSON.stringify({
          tag: tagVal,
          archive_path: pathVal,
        }),
      });
      toast("Imagen importada");
    }
    await loadImages();
  } catch (err) {
    toast(`Error: ${err.message}`);
  }
});

document.querySelectorAll(".cmd-chip").forEach((chip) => {
  chip.addEventListener("click", () => {
    document.getElementById("exec-cmd").value = chip.dataset.cmd;
    document.getElementById("exec-cmd").focus();
  });
});

document.getElementById("build-form").addEventListener("submit", async (e) => {
  e.preventDefault();
  const ctxVal = document.getElementById("bld-ctx").value.trim();
  try {
    await api("/api/v1/images/build", {
      method: "POST",
      body: JSON.stringify({
        tag: document.getElementById("bld-tag").value,
        dockerfile: document.getElementById("bld-df").value,
        context_dir: ctxVal || null,
      }),
    });
    toast("Imagen construida desde Containerfile");
    await loadImages();
  } catch (err) {
    toast(`Error: ${err.message}`);
  }
});

document.getElementById("volume-form").addEventListener("submit", async (e) => {
  e.preventDefault();
  try {
    await api("/api/v1/volumes", {
      method: "POST",
      body: JSON.stringify({ name: document.getElementById("vol-name").value }),
    });
    document.getElementById("vol-name").value = "";
    toast("Volumen creado");
    await loadVolumes();
  } catch (err) {
    toast(`Error: ${err.message}`);
  }
});

document.getElementById("stack-form").addEventListener("submit", async (e) => {
  e.preventDefault();
  try {
    await api("/api/v1/stacks/up", {
      method: "POST",
      body: JSON.stringify({
        name: document.getElementById("stk-name").value,
        yaml_content: document.getElementById("stk-yaml").value,
      }),
    });
    toast("Stack Compose levantado");
    await refreshAll();
  } catch (err) {
    toast(`Error: ${err.message}`);
  }
});

document.getElementById("sandbox-form").addEventListener("submit", async (e) => {
  e.preventDefault();
  const rawEg = document.getElementById("sb-egress").value.trim();
  const domains = rawEg ? rawEg.split(",").map((s) => s.trim()).filter(Boolean) : [];
  try {
    await api("/api/v1/sandboxes", {
      method: "POST",
      body: JSON.stringify({
        name: document.getElementById("sb-name").value,
        agent_type: document.getElementById("sb-agent").value,
        isolation_mode: document.getElementById("sb-iso").value,
        allowed_egress_domains: domains,
      }),
    });
    toast("Agent Sandbox iniciado");
    await refreshAll();
  } catch (err) {
    toast(`Error: ${err.message}`);
  }
});

document.getElementById("exec-form").addEventListener("submit", async (e) => {
  e.preventDefault();
  const cid = document.getElementById("log-container-select").value;
  const cmd = document.getElementById("exec-cmd").value;
  if (!cid) return toast("Selecciona un contenedor primero");
  try {
    const res = await api(`/api/v1/containers/${cid}/exec`, {
      method: "POST",
      body: JSON.stringify({ command: cmd }),
    });
    const out = document.getElementById("exec-output");
    out.textContent = `$ ${cmd}\n${res.stdout}${res.stderr ? `[stderr]\n${res.stderr}` : ""}\n[exit ${res.exit_code}]`;
  } catch (err) {
    toast(`Error: ${err.message}`);
  }
});

document.getElementById("proxy-form").addEventListener("submit", async (e) => {
  e.preventDefault();
  try {
    await api("/api/v1/proxy/routes", {
      method: "POST",
      body: JSON.stringify({
        name: document.getElementById("px-name").value,
        container_id: parseInt(document.getElementById("px-container").value, 10),
        target_port: parseInt(document.getElementById("px-port").value, 10) || 80,
        domain: document.getElementById("px-domain").value.trim() || null,
        idle_timeout_secs: parseInt(document.getElementById("px-idle").value, 10) || 0,
        auto_wake: document.getElementById("px-autowake").checked,
        tls_enabled: document.getElementById("px-tls").checked,
      }),
    });
    toast("Ruta Reverse Proxy creada");
    await loadNetworkAndProxy();
  } catch (err) {
    toast(`Error: ${err.message}`);
  }
});

document.getElementById("vault-form")?.addEventListener("submit", async (e) => {
  e.preventDefault();
  try {
    await api("/api/v1/secrets", {
      method: "POST",
      body: JSON.stringify({
        name: document.getElementById("sec-name").value.trim(),
        value: document.getElementById("sec-value").value,
      }),
    });
    document.getElementById("sec-name").value = "";
    document.getElementById("sec-value").value = "";
    toast("Secreto cifrado guardado en Vault");
    await loadSecrets();
  } catch (err) {
    toast(`Error: ${err.message}`);
  }
});

document.getElementById("bak-create-btn")?.addEventListener("click", () => {
  const v = document.getElementById("bak-vol-name").value.trim();
  if (v) window.backupVolume(v);
});

document.getElementById("bak-load-btn")?.addEventListener("click", () => {
  const v = document.getElementById("bak-vol-name").value.trim();
  if (v) window.loadVolumeBackups(v);
});

document.getElementById("create-snap-btn").addEventListener("click", async () => {
  const cid = document.getElementById("snap-container-select").value;
  if (!cid) return;
  const label = document.getElementById("snap-label").value || null;
  try {
    await api(`/api/v1/containers/${cid}/snapshot`, {
      method: "POST",
      body: JSON.stringify({ label }),
    });
    toast("Snapshot creado");
    await loadSnapshots();
  } catch (err) {
    toast(`Error: ${err.message}`);
  }
});

document.getElementById("rollback-latest-btn").addEventListener("click", async () => {
  const cid = document.getElementById("snap-container-select").value;
  if (!cid) return;
  await window.rollbackTo(cid, null);
});

document.getElementById("heal-btn").addEventListener("click", async () => {
  try {
    const healed = await api("/api/v1/system/heal", { method: "POST" });
    toast(`Auto-heal ejecutado (${healed} recuperados)`);
    await refreshAll();
  } catch (e) {
    toast(`Error: ${e.message}`);
  }
});

document.getElementById("toggle-stream-btn").addEventListener("click", (e) => {
  streaming = !streaming;
  e.target.textContent = streaming ? "Pausar Logs" : "Reanudar Logs";
});
document.getElementById("clear-logs-btn").addEventListener("click", () => {
  document.getElementById("logs-console").textContent = "";
});

document.getElementById("api-base-input").value = apiBase;
document.getElementById("docs-link").href = `${apiBase}/docs`;
document.getElementById("health-link").href = `${apiBase}/health/live`;

document.getElementById("settings-form").addEventListener("submit", async (e) => {
  e.preventDefault();
  apiBase = document.getElementById("api-base-input").value.replace(/\/+$/, "");
  localStorage.setItem("rc_api_base", apiBase);
  document.getElementById("docs-link").href = `${apiBase}/docs`;
  document.getElementById("health-link").href = `${apiBase}/health/live`;
  toast("Instancia actualizada");
  await refreshAll();
});

document.getElementById("snap-container-select").addEventListener("change", loadSnapshots);
document.getElementById("log-container-select").addEventListener("change", loadLiveLogs);

refreshAll();
setInterval(() => {
  loadStats();
  loadLiveLogs();
}, 2500);

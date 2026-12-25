(function () {
  const UI_LANG_KEY = "rc_ui_lang";

  const UI_I18N = {
    es: {
      refresh: "↻ Actualizar",
      newContainer: "+ Nuevo Contenedor",
      searchPlaceholder: "Buscar contenedores, imágenes, volúmenes, stacks...",
      nav: {
        containers: "Containers",
        images: "Images",
        builds: "Builds",
        volumes: "Volumes",
        vault: "Vault (Secrets)",
        stacks: "Stacks (Compose)",
        sandboxes: "Agent Sandboxes",
        snapshots: "Snapshots",
        network: "Networks & Proxy",
        logs: "Logs & Exec",
        settings: "Settings",
      },
    },
    en: {
      refresh: "↻ Refresh",
      newContainer: "+ New Container",
      searchPlaceholder: "Search containers, images, volumes, stacks...",
      nav: {
        containers: "Containers",
        images: "Images",
        builds: "Builds",
        volumes: "Volumes",
        vault: "Vault (Secrets)",
        stacks: "Stacks (Compose)",
        sandboxes: "Agent Sandboxes",
        snapshots: "Snapshots",
        network: "Networks & Proxy",
        logs: "Logs & Exec",
        settings: "Settings",
      },
    },
    pt: {
      refresh: "↻ Atualizar",
      newContainer: "+ Novo Contêiner",
      searchPlaceholder: "Buscar contêineres, imagens, volumes, stacks...",
      nav: {
        containers: "Contêineres",
        images: "Imagens",
        builds: "Builds",
        volumes: "Volumes",
        vault: "Cofre (Secrets)",
        stacks: "Stacks (Compose)",
        sandboxes: "Agent Sandboxes",
        snapshots: "Snapshots",
        network: "Redes & Proxy",
        logs: "Logs & Exec",
        settings: "Configurações",
      },
    },
    fr: {
      refresh: "↻ Actualiser",
      newContainer: "+ Nouveau Conteneur",
      searchPlaceholder: "Rechercher conteneurs, images, volumes, stacks...",
      nav: {
        containers: "Conteneurs",
        images: "Images",
        builds: "Builds",
        volumes: "Volumes",
        vault: "Coffre (Secrets)",
        stacks: "Stacks (Compose)",
        sandboxes: "Agent Sandboxes",
        snapshots: "Snapshots",
        network: "Réseaux & Proxy",
        logs: "Logs & Exec",
        settings: "Paramètres",
      },
    },
  };

  function getSavedUiLang() {
    try {
      const saved = localStorage.getItem(UI_LANG_KEY);
      if (saved && UI_I18N[saved]) return saved;
      const nav = (navigator.language || "es").slice(0, 2).toLowerCase();
      if (UI_I18N[nav]) return nav;
    } catch (_) {}
    return "es";
  }

  function applyUiI18n(lang) {
    const dict = UI_I18N[lang] || UI_I18N.es;
    document.documentElement.lang = lang;
    const refreshBtn = document.getElementById("refresh-btn");
    if (refreshBtn) refreshBtn.textContent = dict.refresh;
    const createBtn = document.getElementById("open-create-btn");
    if (createBtn) createBtn.textContent = dict.newContainer;
    const searchInput = document.getElementById("global-search");
    if (searchInput) searchInput.placeholder = dict.searchPlaceholder;

    document.querySelectorAll(".nav-btn[data-view]").forEach((btn) => {
      const view = btn.getAttribute("data-view");
      const iconEl = btn.querySelector(".nav-icon");
      const label = dict.nav[view];
      if (label && iconEl) {
        btn.innerHTML = `${iconEl.outerHTML} ${label}`;
      }
    });
  }

  document.addEventListener("DOMContentLoaded", () => {
    const select = document.getElementById("ui-lang-select");
    const initial = getSavedUiLang();
    if (select) {
      select.value = initial;
      select.addEventListener("change", () => {
        const next = select.value;
        try {
          localStorage.setItem(UI_LANG_KEY, next);
        } catch (_) {}
        applyUiI18n(next);
      });
    }
    applyUiI18n(initial);
  });
})();

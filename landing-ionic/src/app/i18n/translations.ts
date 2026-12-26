export type LangCode = 'es' | 'en' | 'pt' | 'fr';

export interface LandingTranslations {
  nav: {
    performance: string;
    architecture: string;
    ecosystem: string;
    install: string;
    freeBadge: string;
    download: string;
  };
  hero: {
    eyebrow: string;
    titleLine1: string;
    titleAccent: string;
    subtitle: string;
    ctaInstall: string;
    ctaExplore: string;
    osPills: string[];
  };
  previewTabs: {
    id: 'daemon' | 'tui' | 'sandbox';
    label: string;
    command: string;
    lines: { text: string; tone?: 'ok' | 'accent' | 'muted' }[];
  }[];
  metrics: {
    value: string;
    label: string;
    detail: string;
  }[];
  showcase: {
    kicker: string;
    heading: string;
    subheading: string;
    containersTitle: string;
    containersDesc: string;
    imagesTitle: string;
    imagesDesc: string;
  };
  architecture: {
    kicker: string;
    heading: string;
    subheading: string;
    cards: {
      badge: string;
      title: string;
      desc: string;
      wide: boolean;
    }[];
  };
  ecosystem: {
    kicker: string;
    heading: string;
    subheading: string;
    authorRole: string;
    linkedinProfile: string;
    linkedinActivity: string;
    projects: {
      name: string;
      tag: string;
      desc: string;
      url?: string;
      linkLabel?: string;
    }[];
  };
  install: {
    kicker: string;
    heading: string;
    subheading: string;
    copyBtn: string;
    copiedBtn: string;
    tabs: {
      linux: { label: string; title: string; note: string };
      windows: { label: string; title: string; note: string };
      systemd: { label: string; title: string; note: string };
      desktop: { label: string; title: string; note: string };
    };
  };
  footer: {
    tagline: string;
  };
}

export const TRANSLATIONS: Record<LangCode, LandingTranslations> = {
  es: {
    nav: {
      performance: 'Rendimiento',
      architecture: 'Arquitectura',
      ecosystem: 'Ecosistema',
      install: 'Instalar',
      freeBadge: 'AGPL-3.0 · Gratis',
      download: 'Descargar',
    },
    hero: {
      eyebrow: 'FLOWRUST + RUST NATIVO · MULTIPLATAFORMA',
      titleLine1: 'Contenedores y Sandboxes',
      titleAccent: 'a la velocidad de Rust.',
      subtitle:
        'Orquestador ultra-ligero con arranque en milisegundos, consumo mínimo de memoria y aislamiento MicroVM para contenedores y agentes autónomos. Sin suscripciones ni planes.',
      ctaInstall: 'Instalar en 1 línea',
      ctaExplore: 'Explorar Arquitectura',
      osPills: ['Linux (x86_64 / ARM64)', 'Windows (WSL2 / Sandbox)', 'macOS (Lima)', 'Systemd Ready'],
    },
    previewTabs: [
      {
        id: 'daemon',
        label: 'Daemon & Web /ui',
        command: '$ ENABLE_UI=true rusticontainerd',
        lines: [
          { text: '[core] FlowRust Control Plane v0.1.3 listo en 127.0.0.1:4700', tone: 'ok' },
          { text: '[driver] OverlayFS multi-capa + Netlink rcbr0 + DNAT 127.0.0.1 listos', tone: 'muted' },
          { text: '[ui] Dashboard embebido disponible en http://127.0.0.1:4700/ui', tone: 'accent' },
          { text: '[heal] Reconciliación real de PIDs y restart_policy activa', tone: 'muted' },
        ],
      },
      {
        id: 'tui',
        label: 'Consola TUI',
        command: '$ rusticontainer tui',
        lines: [
          { text: '┌─ RustiContainer TUI ── [1] Containers [2] Images [3] Volumes ─┐', tone: 'accent' },
          { text: '│ api-gateway    Running   10.47.0.12   seccomp:default   14 MB │', tone: 'ok' },
          { text: '│ worker-agent   Running   10.47.0.13   microvm:/dev/kvm  22 MB │', tone: 'ok' },
          { text: '└─ [c] Create  [s] Start/Stop  [l] Live Logs  [q] Quit ─────────┘', tone: 'muted' },
        ],
      },
      {
        id: 'sandbox',
        label: 'Agent Sandbox',
        command: '$ rusticontainer sandbox verify worker-agent',
        lines: [
          { text: 'Driver: Firecracker MicroVM (/dev/kvm) · RootFS: Read-Only', tone: 'ok' },
          { text: 'Signature: Ed25519 Verified (sha256:9f84...e21c)', tone: 'ok' },
          { text: 'Egress Policy: allowlist [api.github.com, crates.io]', tone: 'accent' },
          { text: 'Limits: pids.max=64 · cpu=1.0 · mem=256 MiB', tone: 'muted' },
        ],
      },
    ],
    metrics: [
      { value: '~18 MB', label: 'RAM en reposo (Headless)', detail: 'Sin runtime Node.js ni daemons pesados' },
      { value: '< 25 ms', label: 'Montaje Copy-on-Write', detail: 'OverlayFS + Netlink directo en kernel' },
      { value: '4 Modos', label: 'Una sola API REST/SSE', detail: 'Headless, Web /ui, Desktop Tauri y TUI' },
      { value: 'Gratis', label: '100% Open Source', detail: 'Sin planes, sin licencias ni límites' },
    ],
    showcase: {
      kicker: 'INTERFAZ REAL EN PRODUCCIÓN',
      heading: 'Dashboard ligero sin Node.js en producción',
      subheading:
        'Explora tus contenedores, capas OCI agrupadas, Vault y métricas en vivo desde /ui o la app Desktop Tauri.',
      containersTitle: 'Control de Contenedores y Métricas',
      containersDesc: 'Estado en tiempo real, límites de CPU/RAM, perfiles seccomp y consola exec.',
      imagesTitle: 'Registry OCI v2 y Capas Deduplicadas',
      imagesDesc: 'Pull paralelo, agrupación por tag, RustiScout y firmas criptográficas Ed25519.',
    },
    architecture: {
      kicker: 'ARQUITECTURA MODULAR',
      heading: 'Diseñado para servidores ligeros y flujos modernos',
      subheading:
        'El mismo binario puede correr en modo headless en un VPS o exponer su API REST/SSE hacia la interfaz web embebida, la app Desktop Tauri o la consola TUI.',
      cards: [
        {
          badge: 'CORE EN RUST + FLOWRUST',
          title: 'Aislamiento nativo sin sobrecarga',
          desc: 'Namespaces (CLONE_NEWNET/NEWNS/IPC/UTS), cgroups v2, env_clear(), bind-mounts MS_BIND, seccomp BPF y reconciliación real de PIDs con restart_policy.',
          wide: true,
        },
        {
          badge: 'AGENT SANDBOXES',
          title: 'MicroVMs y firmas Ed25519',
          desc: 'Ejecuta agentes autónomos con rootfs de solo lectura, límites de PIDs y listas blancas de egress.',
          wide: false,
        },
        {
          badge: 'INTERFACES OPCIONALES',
          title: 'Headless, Web /ui, Tauri o TUI',
          desc: 'En servidores corre solo el binario headless; en tu equipo elige entre la app Desktop, el dashboard embebido o la terminal TUI.',
          wide: false,
        },
        {
          badge: 'ECOSISTEMA OCI + BUILDKIT',
          title: 'Builds aislados, DNS por stack y Prometheus /metrics',
          desc: 'RUN aislado en rootfs FROM con caché por capa, DNS interno por stack (/etc/resolv.conf), healthcheck/depends_on, K8s ConfigMap/Probes, export OCI y GitHub Action.',
          wide: true,
        },
        {
          badge: 'VAULT + BACKUPS AES-256',
          title: 'Secretos cifrados y backups programados',
          desc: 'Almacén AES-256-GCM sin .env en texto plano y respaldos .tar.gz cifrados de volúmenes con restauración en 1 clic.',
          wide: false,
        },
        {
          badge: 'SCALE-TO-ZERO + TLS',
          title: 'Wake-on-HTTP, HTTPS automático y Egress Inspector',
          desc: 'Hiberna contenedores inactivos, despiértalos al instante al recibir tráfico HTTP con TLS/ACME y aprueba dominios egress en vivo.',
          wide: true,
        },
      ],
    },
    ecosystem: {
      kicker: 'CREADOR Y ECOSISTEMA',
      heading: 'Impulsado por FlowRust y herramientas open source',
      subheading:
        'RustiContainer nace junto a un ecosistema de lenguajes y librerías diseñadas para alto rendimiento y productividad.',
      authorRole: 'Creador de RustiContainer y FlowRust',
      linkedinProfile: 'Perfil de LinkedIn',
      linkedinActivity: 'Publicaciones y Proyectos',
      projects: [
        {
          name: 'FlowRust',
          tag: 'LENGUAJE PROPIO',
          desc: 'Lenguaje de programación con sintaxis { } tipada que compila a Rust nativo y potencia el Control Plane de RustiContainer.',
          url: 'https://edwinabreu47.github.io/FlowRust/',
          linkLabel: 'Sitio oficial →',
        },
        {
          name: 'RustLift',
          tag: 'MOTOR UNIVERSAL EN RUST',
          desc: 'Motor universal en Rust que acelera aplicaciones en Python, Django / DRF, TypeScript / Node.js (N-API) y WebAssembly mediante serialización JSON de alto rendimiento, validación paralela, transformaciones y consultas SQL-to-JSON sin diccionarios intermedios.',
          url: 'https://edwinabreu47.github.io/rustlift/',
          linkLabel: 'Sitio oficial →',
        },
        {
          name: 'Calck',
          tag: 'SEGURIDAD / CAP AUTH LOCK',
          desc: 'Implementación de CAP Auth Lock v1 para firma contextual de peticiones HTTP y sesiones con estado usando X25519, HKDF-SHA256 y HMAC-SHA256 (Java y .NET).',
          url: 'https://edwinabreu47.github.io/CALCK/',
          linkLabel: 'Sitio oficial →',
        },
        {
          name: 'BlazorSugar',
          tag: 'BLAZOR / .NET 10+',
          desc: 'Librería moderna y accesible de componentes compuestos para Blazor (WASM y SSR) estilizada con Tailwind CSS v4 y tokens de diseño OKLCH.',
          url: 'https://blazorsugar.cpro47.com/',
          linkLabel: 'Sitio oficial →',
        },
        {
          name: 'FlowPDF',
          tag: 'MOTOR RUST · COLABORACIÓN FELIX BENZAN',
          desc: 'Motor nativo en Rust para generación y extracción de PDF (y exportación a Word/Excel) con tablas, gráficos vectoriales y SDKs para .NET, Python, Java, Node.js y Rust.',
          url: 'https://codepro47rd.github.io/FlowPDF/',
          linkLabel: 'Sitio oficial →',
        },
      ],
    },
    install: {
      kicker: 'DESCARGA GRATUITA',
      heading: 'Instala RustiContainer en segundos',
      subheading: 'Elige tu sistema operativo y copia el comando de instalación.',
      copyBtn: 'Copiar comando',
      copiedBtn: 'Copiado',
      tabs: {
        linux: {
          label: 'Linux / macOS',
          title: 'Linux / macOS (1 línea)',
          note: 'Instala rusticontainerd y rusticontainer (CLI + TUI) en /usr/local/bin con verificación SHA-256.',
        },
        windows: {
          label: 'Windows',
          title: 'Windows PowerShell (1 línea)',
          note: 'Descarga los binarios nativos para Windows y agrega la carpeta al PATH del usuario.',
        },
        systemd: {
          label: 'Systemd',
          title: 'Systemd (Servidor Linux)',
          note: 'Configura /etc/systemd/system/rusticontainer.service en modo headless listo para producción.',
        },
        desktop: {
          label: 'TUI & Desktop',
          title: 'App de Escritorio (Tauri) y TUI',
          note: 'La app Desktop (Tauri) y la consola TUI consumen la misma API REST/SSE sin sobrecargar el daemon.',
        },
      },
    },
    footer: {
      tagline: 'RustiContainer · Edwin Miguel Abreu Cruz · Licencia AGPL-3.0',
    },
  },
  en: {
    nav: {
      performance: 'Performance',
      architecture: 'Architecture',
      ecosystem: 'Ecosystem',
      install: 'Install',
      freeBadge: 'AGPL-3.0 · Free',
      download: 'Download',
    },
    hero: {
      eyebrow: 'FLOWRUST + NATIVE RUST · CROSS-PLATFORM',
      titleLine1: 'Containers and Sandboxes',
      titleAccent: 'at Rust speed.',
      subtitle:
        'Ultra-lightweight orchestrator with millisecond startup, minimal memory footprint, and MicroVM isolation for containers and autonomous agents. No subscriptions or paid tiers.',
      ctaInstall: '1-Line Install',
      ctaExplore: 'Explore Architecture',
      osPills: ['Linux (x86_64 / ARM64)', 'Windows (WSL2 / Sandbox)', 'macOS (Lima)', 'Systemd Ready'],
    },
    previewTabs: [
      {
        id: 'daemon',
        label: 'Daemon & Web /ui',
        command: '$ ENABLE_UI=true rusticontainerd',
        lines: [
          { text: '[core] FlowRust Control Plane v0.1.3 ready on 127.0.0.1:4700', tone: 'ok' },
          { text: '[driver] Multi-layer OverlayFS + Netlink rcbr0 + 127.0.0.1 DNAT ready', tone: 'muted' },
          { text: '[ui] Embedded dashboard available at http://127.0.0.1:4700/ui', tone: 'accent' },
          { text: '[heal] Real PID reconciliation & restart_policy active', tone: 'muted' },
        ],
      },
      {
        id: 'tui',
        label: 'TUI Console',
        command: '$ rusticontainer tui',
        lines: [
          { text: '┌─ RustiContainer TUI ── [1] Containers [2] Images [3] Volumes ─┐', tone: 'accent' },
          { text: '│ api-gateway    Running   10.47.0.12   seccomp:default   14 MB │', tone: 'ok' },
          { text: '│ worker-agent   Running   10.47.0.13   microvm:/dev/kvm  22 MB │', tone: 'ok' },
          { text: '└─ [c] Create  [s] Start/Stop  [l] Live Logs  [q] Quit ─────────┘', tone: 'muted' },
        ],
      },
      {
        id: 'sandbox',
        label: 'Agent Sandbox',
        command: '$ rusticontainer sandbox verify worker-agent',
        lines: [
          { text: 'Driver: Firecracker MicroVM (/dev/kvm) · RootFS: Read-Only', tone: 'ok' },
          { text: 'Signature: Ed25519 Verified (sha256:9f84...e21c)', tone: 'ok' },
          { text: 'Egress Policy: allowlist [api.github.com, crates.io]', tone: 'accent' },
          { text: 'Limits: pids.max=64 · cpu=1.0 · mem=256 MiB', tone: 'muted' },
        ],
      },
    ],
    metrics: [
      { value: '~18 MB', label: 'Idle RAM (Headless)', detail: 'No Node.js runtime or heavy daemons' },
      { value: '< 25 ms', label: 'Copy-on-Write Mount', detail: 'Kernel OverlayFS + direct Netlink' },
      { value: '4 Modes', label: 'Single REST/SSE API', detail: 'Headless, Web /ui, Tauri Desktop & TUI' },
      { value: 'Free', label: '100% Open Source', detail: 'No plans, no licenses, no limits' },
    ],
    showcase: {
      kicker: 'PRODUCTION DASHBOARD PREVIEW',
      heading: 'Lightweight UI with zero Node.js at runtime',
      subheading:
        'Manage containers, grouped OCI image layers, Vault secrets, and live metrics from /ui or the Tauri Desktop app.',
      containersTitle: 'Containers & Live Resource Metrics',
      containersDesc: 'Real-time status, CPU/RAM limits, seccomp profiles, and exec console.',
      imagesTitle: 'OCI Registry v2 & Deduplicated Layers',
      imagesDesc: 'Parallel image pulls, tag grouping, RustiScout scanning, and Ed25519 signing.',
    },
    architecture: {
      kicker: 'MODULAR ARCHITECTURE',
      heading: 'Built for lean servers and modern workflows',
      subheading:
        'The exact same binary can run headless on a VPS or expose its REST/SSE API to the embedded web dashboard, Tauri Desktop app, or terminal TUI.',
      cards: [
        {
          badge: 'RUST + FLOWRUST CORE',
          title: 'Native isolation with zero bloat',
          desc: 'Namespaces (CLONE_NEWNET/NEWNS/IPC/UTS), cgroups v2, env_clear(), MS_BIND mounts, seccomp BPF, and real PID reconciliation with restart_policy.',
          wide: true,
        },
        {
          badge: 'AGENT SANDBOXES',
          title: 'MicroVMs & Ed25519 signatures',
          desc: 'Run autonomous agents with read-only rootfs, PID limits, and egress domain allowlists.',
          wide: false,
        },
        {
          badge: 'OPTIONAL INTERFACES',
          title: 'Headless, Web /ui, Tauri or TUI',
          desc: 'Run only the headless binary on servers; on your workstation pick Desktop, embedded Web UI, or TUI.',
          wide: false,
        },
        {
          badge: 'OCI + BUILDKIT PARITY',
          title: 'Isolated builds, stack DNS & Prometheus /metrics',
          desc: 'Isolated RUN inside FROM rootfs with layer caching, per-stack internal DNS (/etc/resolv.conf), healthcheck/depends_on, K8s ConfigMap/Probes, OCI export & GitHub Action.',
          wide: true,
        },
        {
          badge: 'VAULT + AES-256 BACKUPS',
          title: 'Encrypted secrets & scheduled backups',
          desc: 'AES-256-GCM vault without plaintext .env files and encrypted .tar.gz volume backups with 1-click restore.',
          wide: false,
        },
        {
          badge: 'SCALE-TO-ZERO + TLS',
          title: 'Wake-on-HTTP, auto HTTPS & Egress Inspector',
          desc: 'Hibernate idle containers, wake them instantly on incoming HTTP traffic with TLS/ACME, and approve egress domains live.',
          wide: true,
        },
      ],
    },
    ecosystem: {
      kicker: 'CREATOR & ECOSYSTEM',
      heading: 'Powered by FlowRust and open-source libraries',
      subheading:
        'RustiContainer is part of a broader ecosystem of languages and libraries built for native performance and developer productivity.',
      authorRole: 'Creator of RustiContainer & FlowRust',
      linkedinProfile: 'LinkedIn Profile',
      linkedinActivity: 'Posts & Activity',
      projects: [
        {
          name: 'FlowRust',
          tag: 'PROGRAMMING LANGUAGE',
          desc: 'Typed { } programming language that compiles to native Rust and powers the RustiContainer Control Plane.',
          url: 'https://edwinabreu47.github.io/FlowRust/',
          linkLabel: 'Official site →',
        },
        {
          name: 'RustLift',
          tag: 'UNIVERSAL RUST ENGINE',
          desc: 'Universal Rust engine that accelerates Python, Django / DRF, TypeScript / Node.js (N-API), and WebAssembly apps with high-performance JSON serialization, parallel validation, transformations, and direct SQL-to-JSON queries without intermediate dicts.',
          url: 'https://edwinabreu47.github.io/rustlift/',
          linkLabel: 'Official site →',
        },
        {
          name: 'Calck',
          tag: 'SECURITY / CAP AUTH LOCK',
          desc: 'CAP Auth Lock v1 implementation for contextual HTTP request signing and stateful session auth using X25519, HKDF-SHA256, and HMAC-SHA256 (Java & .NET).',
          url: 'https://edwinabreu47.github.io/CALCK/',
          linkLabel: 'Official site →',
        },
        {
          name: 'BlazorSugar',
          tag: 'BLAZOR / .NET 10+',
          desc: 'Modern, accessible compound component library for Blazor (WASM & SSR) powered by Tailwind CSS v4 and OKLCH design tokens.',
          url: 'https://blazorsugar.cpro47.com/',
          linkLabel: 'Official site →',
        },
        {
          name: 'FlowPDF',
          tag: 'RUST ENGINE · COLLAB FELIX BENZAN',
          desc: 'Multi-language document generation and extraction engine (PDF, Word, Excel, tables, charts, TTF) with a native Rust core and SDKs for .NET, Python, Java, Node.js, and Rust.',
          url: 'https://codepro47rd.github.io/FlowPDF/',
          linkLabel: 'Official site →',
        },
      ],
    },
    install: {
      kicker: 'FREE DOWNLOAD',
      heading: 'Install RustiContainer in seconds',
      subheading: 'Pick your operating system and copy the install command.',
      copyBtn: 'Copy command',
      copiedBtn: 'Copied',
      tabs: {
        linux: {
          label: 'Linux / macOS',
          title: 'Linux / macOS (1-line)',
          note: 'Installs rusticontainerd and rusticontainer (CLI + TUI) to /usr/local/bin with SHA-256 verification.',
        },
        windows: {
          label: 'Windows',
          title: 'Windows PowerShell (1-line)',
          note: 'Downloads native Windows binaries and adds them to your user PATH.',
        },
        systemd: {
          label: 'Systemd',
          title: 'Systemd (Linux Server)',
          note: 'Sets up /etc/systemd/system/rusticontainer.service in production headless mode.',
        },
        desktop: {
          label: 'TUI & Desktop',
          title: 'Desktop App (Tauri) & TUI',
          note: 'Both Tauri Desktop and the TUI console connect to the same REST/SSE API with zero daemon overhead.',
        },
      },
    },
    footer: {
      tagline: 'RustiContainer · Edwin Miguel Abreu Cruz · AGPL-3.0 License',
    },
  },
  pt: {
    nav: {
      performance: 'Desempenho',
      architecture: 'Arquitetura',
      ecosystem: 'Ecossistema',
      install: 'Instalar',
      freeBadge: 'AGPL-3.0 · Grátis',
      download: 'Baixar',
    },
    hero: {
      eyebrow: 'FLOWRUST + RUST NATIVO · MULTIPLATAFORMA',
      titleLine1: 'Contêineres e Sandboxes',
      titleAccent: 'na velocidade do Rust.',
      subtitle:
        'Orquestrador ultraleve com inicialização em milissegundos, consumo mínimo de memória e isolamento MicroVM para contêineres e agentes autônomos. Sem assinaturas nem planos.',
      ctaInstall: 'Instalar em 1 linha',
      ctaExplore: 'Explorar Arquitetura',
      osPills: ['Linux (x86_64 / ARM64)', 'Windows (WSL2 / Sandbox)', 'macOS (Lima)', 'Systemd Ready'],
    },
    previewTabs: [
      {
        id: 'daemon',
        label: 'Daemon & Web /ui',
        command: '$ ENABLE_UI=true rusticontainerd',
        lines: [
          { text: '[core] FlowRust Control Plane v0.1.3 pronto em 127.0.0.1:4700', tone: 'ok' },
          { text: '[driver] OverlayFS + Netlink rcbr0 (10.47.0.0/16) inicializados', tone: 'muted' },
          { text: '[ui] Dashboard embutido em http://127.0.0.1:4700/ui', tone: 'accent' },
          { text: '[docs] OpenAPI 3.1 Scalar UI em http://127.0.0.1:4700/docs', tone: 'muted' },
        ],
      },
      {
        id: 'tui',
        label: 'Console TUI',
        command: '$ rusticontainer tui',
        lines: [
          { text: '┌─ RustiContainer TUI ── [1] Containers [2] Images [3] Volumes ─┐', tone: 'accent' },
          { text: '│ api-gateway    Running   10.47.0.12   seccomp:default   14 MB │', tone: 'ok' },
          { text: '│ worker-agent   Running   10.47.0.13   microvm:/dev/kvm  22 MB │', tone: 'ok' },
          { text: '└─ [c] Create  [s] Start/Stop  [l] Live Logs  [q] Quit ─────────┘', tone: 'muted' },
        ],
      },
      {
        id: 'sandbox',
        label: 'Agent Sandbox',
        command: '$ rusticontainer sandbox verify worker-agent',
        lines: [
          { text: 'Driver: Firecracker MicroVM (/dev/kvm) · RootFS: Read-Only', tone: 'ok' },
          { text: 'Signature: Ed25519 Verified (sha256:9f84...e21c)', tone: 'ok' },
          { text: 'Egress Policy: allowlist [api.github.com, crates.io]', tone: 'accent' },
          { text: 'Limits: pids.max=64 · cpu=1.0 · mem=256 MiB', tone: 'muted' },
        ],
      },
    ],
    metrics: [
      { value: '~18 MB', label: 'RAM em repouso (Headless)', detail: 'Sem Node.js nem daemons pesados' },
      { value: '< 25 ms', label: 'Montagem Copy-on-Write', detail: 'OverlayFS + Netlink direto no kernel' },
      { value: '4 Modos', label: 'API REST/SSE única', detail: 'Headless, Web /ui, Desktop Tauri e TUI' },
      { value: 'Grátis', label: '100% Open Source', detail: 'Sem planos, licenças ou limites' },
    ],
    showcase: {
      kicker: 'INTERFACE EM PRODUÇÃO',
      heading: 'Dashboard leve sem Node.js em produção',
      subheading:
        'Gerencie contêineres, camadas OCI agrupadas, Cofre e métricas em tempo real pelo /ui ou app Desktop Tauri.',
      containersTitle: 'Controle de Contêineres e Métricas',
      containersDesc: 'Status em tempo real, limites CPU/RAM, seccomp e console exec.',
      imagesTitle: 'Registry OCI v2 e Camadas Deduplicadas',
      imagesDesc: 'Pull paralelo, agrupamento por tag, RustiScout e assinaturas Ed25519.',
    },
    architecture: {
      kicker: 'ARQUITETURA MODULAR',
      heading: 'Feito para servidores enxutos e fluxos modernos',
      subheading:
        'O mesmo binário roda em modo headless em um VPS ou expõe sua API REST/SSE para a interface web embutida, app Desktop Tauri ou console TUI.',
      cards: [
        {
          badge: 'CORE EM RUST + FLOWRUST',
          title: 'Isolamento nativo sem sobrecarga',
          desc: 'Control plane tipado em FlowRust integrado a um motor em Rust puro com namespaces, cgroups v2, seccomp BPF e OverlayFS.',
          wide: true,
        },
        {
          badge: 'AGENT SANDBOXES',
          title: 'MicroVMs e assinaturas Ed25519',
          desc: 'Execute agentes autônomos com rootfs somente leitura, limites de PIDs e allowlist de egress.',
          wide: false,
        },
        {
          badge: 'INTERFACES OPCIONAIS',
          title: 'Headless, Web /ui, Tauri ou TUI',
          desc: 'Nos servidores rode apenas o binário headless; na sua máquina escolha Desktop, Web UI ou TUI.',
          wide: false,
        },
        {
          badge: 'ECOSSISTEMA OCI',
          title: 'Registry v2, Containerfile, RustiScout e K8s',
          desc: 'Pull paralelo com deduplicação SHA-256, build via Containerfile, auditoria SBOM/segredos e exportação Kubernetes.',
          wide: true,
        },
        {
          badge: 'VAULT + BACKUPS AES-256',
          title: 'Segredos criptografados e backups',
          desc: 'Cofre AES-256-GCM sem .env em texto plano e backups .tar.gz criptografados com restauração em 1 clique.',
          wide: false,
        },
        {
          badge: 'SCALE-TO-ZERO + TLS',
          title: 'Wake-on-HTTP, HTTPS automático e Egress Inspector',
          desc: 'Hiberne contêineres ociosos, acorde-os ao receber tráfego HTTP com TLS/ACME e aprove domínios ao vivo.',
          wide: true,
        },
      ],
    },
    ecosystem: {
      kicker: 'CRIADOR E ECOSSISTEMA',
      heading: 'Impulsionado por FlowRust e bibliotecas open source',
      subheading:
        'O RustiContainer integra um ecossistema de linguagens e bibliotecas criadas para desempenho nativo e produtividade.',
      authorRole: 'Criador do RustiContainer e FlowRust',
      linkedinProfile: 'Perfil no LinkedIn',
      linkedinActivity: 'Publicações e Projetos',
      projects: [
        {
          name: 'FlowRust',
          tag: 'LINGUAGEM PRÓPRIA',
          desc: 'Linguagem tipada com sintaxe { } que compila para Rust nativo e move o Control Plane do RustiContainer.',
          url: 'https://edwinabreu47.github.io/FlowRust/',
          linkLabel: 'Site oficial →',
        },
        {
          name: 'RustLift',
          tag: 'MOTOR UNIVERSAL EM RUST',
          desc: 'Motor universal em Rust que acelera aplicações Python, Django / DRF, TypeScript / Node.js (N-API) e WebAssembly com serialização JSON de alto desempenho, validação paralela, transformações e consultas SQL-to-JSON sem dicionários intermediários.',
          url: 'https://edwinabreu47.github.io/rustlift/',
          linkLabel: 'Site oficial →',
        },
        {
          name: 'Calck',
          tag: 'SEGURANÇA / CAP AUTH LOCK',
          desc: 'Implementação do protocolo CAP Auth Lock v1 para assinatura contextual HTTP e sessões com X25519, HKDF-SHA256 e HMAC-SHA256 (Java e .NET).',
          url: 'https://edwinabreu47.github.io/CALCK/',
          linkLabel: 'Site oficial →',
        },
        {
          name: 'BlazorSugar',
          tag: 'BLAZOR / .NET 10+',
          desc: 'Biblioteca moderna e acessível de componentes compostos para Blazor (WASM e SSR) com Tailwind CSS v4 e tokens OKLCH.',
          url: 'https://blazorsugar.cpro47.com/',
          linkLabel: 'Site oficial →',
        },
        {
          name: 'FlowPDF',
          tag: 'MOTOR RUST · COLAB FELIX BENZAN',
          desc: 'Motor nativo em Rust para geração e extração de documentos (PDF, Word, Excel, tabelas e gráficos) com SDKs para .NET, Python, Java, Node.js e Rust.',
          url: 'https://codepro47rd.github.io/FlowPDF/',
          linkLabel: 'Site oficial →',
        },
      ],
    },
    install: {
      kicker: 'DOWNLOAD GRATUITO',
      heading: 'Instale o RustiContainer em segundos',
      subheading: 'Escolha seu sistema operacional e copie o comando de instalação.',
      copyBtn: 'Copiar comando',
      copiedBtn: 'Copiado',
      tabs: {
        linux: {
          label: 'Linux / macOS',
          title: 'Linux / macOS (1 linha)',
          note: 'Instala rusticontainerd e rusticontainer (CLI + TUI) em /usr/local/bin com verificação SHA-256.',
        },
        windows: {
          label: 'Windows',
          title: 'Windows PowerShell (1 linha)',
          note: 'Baixa os binários nativos para Windows e adiciona ao PATH do usuário.',
        },
        systemd: {
          label: 'Systemd',
          title: 'Systemd (Servidor Linux)',
          note: 'Configura /etc/systemd/system/rusticontainer.service em modo headless para produção.',
        },
        desktop: {
          label: 'TUI & Desktop',
          title: 'App Desktop (Tauri) e TUI',
          note: 'O app Desktop (Tauri) e o console TUI usam a mesma API REST/SSE sem sobrecarregar o daemon.',
        },
      },
    },
    footer: {
      tagline: 'RustiContainer · Edwin Miguel Abreu Cruz · Licença AGPL-3.0',
    },
  },
  fr: {
    nav: {
      performance: 'Performance',
      architecture: 'Architecture',
      ecosystem: 'Écosystème',
      install: 'Installer',
      freeBadge: 'AGPL-3.0 · Gratuit',
      download: 'Télécharger',
    },
    hero: {
      eyebrow: 'FLOWRUST + RUST NATIF · MULTIPLATEFORME',
      titleLine1: 'Conteneurs et Sandboxes',
      titleAccent: 'à la vitesse de Rust.',
      subtitle:
        'Orchestrateur ultra-léger avec démarrage en millisecondes, empreinte mémoire minimale et isolation MicroVM pour conteneurs et agents autonomes. Sans abonnement ni forfait.',
      ctaInstall: 'Installation en 1 ligne',
      ctaExplore: 'Explorer l’Architecture',
      osPills: ['Linux (x86_64 / ARM64)', 'Windows (WSL2 / Sandbox)', 'macOS (Lima)', 'Systemd Ready'],
    },
    previewTabs: [
      {
        id: 'daemon',
        label: 'Daemon & Web /ui',
        command: '$ ENABLE_UI=true rusticontainerd',
        lines: [
          { text: '[core] FlowRust Control Plane v0.1.3 prêt sur 127.0.0.1:4700', tone: 'ok' },
          { text: '[driver] OverlayFS + Netlink rcbr0 (10.47.0.0/16) initialisés', tone: 'muted' },
          { text: '[ui] Tableau de bord intégré sur http://127.0.0.1:4700/ui', tone: 'accent' },
          { text: '[docs] OpenAPI 3.1 Scalar UI sur http://127.0.0.1:4700/docs', tone: 'muted' },
        ],
      },
      {
        id: 'tui',
        label: 'Console TUI',
        command: '$ rusticontainer tui',
        lines: [
          { text: '┌─ RustiContainer TUI ── [1] Containers [2] Images [3] Volumes ─┐', tone: 'accent' },
          { text: '│ api-gateway    Running   10.47.0.12   seccomp:default   14 MB │', tone: 'ok' },
          { text: '│ worker-agent   Running   10.47.0.13   microvm:/dev/kvm  22 MB │', tone: 'ok' },
          { text: '└─ [c] Create  [s] Start/Stop  [l] Live Logs  [q] Quit ─────────┘', tone: 'muted' },
        ],
      },
      {
        id: 'sandbox',
        label: 'Agent Sandbox',
        command: '$ rusticontainer sandbox verify worker-agent',
        lines: [
          { text: 'Driver: Firecracker MicroVM (/dev/kvm) · RootFS: Read-Only', tone: 'ok' },
          { text: 'Signature: Ed25519 Verified (sha256:9f84...e21c)', tone: 'ok' },
          { text: 'Egress Policy: allowlist [api.github.com, crates.io]', tone: 'accent' },
          { text: 'Limits: pids.max=64 · cpu=1.0 · mem=256 MiB', tone: 'muted' },
        ],
      },
    ],
    metrics: [
      { value: '~18 Mo', label: 'RAM au repos (Headless)', detail: 'Sans Node.js ni daemons lourds' },
      { value: '< 25 ms', label: 'Montage Copy-on-Write', detail: 'OverlayFS + Netlink direct noyau' },
      { value: '4 Modes', label: 'API REST/SSE unique', detail: 'Headless, Web /ui, Desktop Tauri & TUI' },
      { value: 'Gratuit', label: '100% Open Source', detail: 'Sans forfait, sans licence, sans limite' },
    ],
    showcase: {
      kicker: 'INTERFACE EN PRODUCTION',
      heading: 'Tableau de bord léger sans Node.js en production',
      subheading:
        'Pilotez vos conteneurs, couches OCI regroupées, coffre et métriques en direct via /ui ou l’app Desktop Tauri.',
      containersTitle: 'Contrôle des Conteneurs et Métriques',
      containersDesc: 'État en temps réel, limites CPU/RAM, seccomp et console exec.',
      imagesTitle: 'Registry OCI v2 & Couches Dédupliquées',
      imagesDesc: 'Pull parallèle, regroupement par tag, RustiScout et signatures Ed25519.',
    },
    architecture: {
      kicker: 'ARCHITECTURE MODULAIRE',
      heading: 'Conçu pour les serveurs légers et les flux modernes',
      subheading:
        'Le même binaire fonctionne en mode headless sur un VPS ou expose son API REST/SSE vers l’interface web intégrée, l’app Desktop Tauri ou la console TUI.',
      cards: [
        {
          badge: 'CŒUR RUST + FLOWRUST',
          title: 'Isolation native sans surcharge',
          desc: 'Control plane typé en FlowRust relié à un moteur Rust pur avec namespaces, cgroups v2, seccomp BPF et OverlayFS.',
          wide: true,
        },
        {
          badge: 'AGENT SANDBOXES',
          title: 'MicroVMs et signatures Ed25519',
          desc: 'Exécutez des agents autonomes avec rootfs en lecture seule, limites de PIDs et liste blanche egress.',
          wide: false,
        },
        {
          badge: 'INTERFACES OPTIONNELLES',
          title: 'Headless, Web /ui, Tauri ou TUI',
          desc: 'Sur serveur exécutez le binaire headless ; sur votre poste choisissez Desktop, Web UI ou TUI.',
          wide: false,
        },
        {
          badge: 'ÉCOSYSTÈME OCI',
          title: 'Registry v2, Containerfile, RustiScout et K8s',
          desc: 'Pull parallèle avec déduplication SHA-256, build Containerfile, audit SBOM/secrets et export Kubernetes.',
          wide: true,
        },
        {
          badge: 'VAULT + BACKUPS AES-256',
          title: 'Secrets chiffrés et sauvegardes',
          desc: 'Coffre AES-256-GCM sans .env en clair et sauvegardes .tar.gz chiffrées restaurables en 1 clic.',
          wide: false,
        },
        {
          badge: 'SCALE-TO-ZERO + TLS',
          title: 'Wake-on-HTTP, HTTPS auto & Egress Inspector',
          desc: 'Hibernez les conteneurs inactifs, réveillez-les au trafic HTTP avec TLS/ACME et gérez l’egress en direct.',
          wide: true,
        },
      ],
    },
    ecosystem: {
      kicker: 'CRÉATEUR ET ÉCOSYSTÈME',
      heading: 'Propulsé par FlowRust et des bibliothèques open source',
      subheading:
        'RustiContainer fait partie d’un écosystème de langages et de bibliothèques conçus pour la performance native.',
      authorRole: 'Créateur de RustiContainer et FlowRust',
      linkedinProfile: 'Profil LinkedIn',
      linkedinActivity: 'Publications et Projets',
      projects: [
        {
          name: 'FlowRust',
          tag: 'LANGAGE PROPRE',
          desc: 'Langage typé avec syntaxe { } compilant vers Rust natif, cœur du Control Plane de RustiContainer.',
          url: 'https://edwinabreu47.github.io/FlowRust/',
          linkLabel: 'Site officiel →',
        },
        {
          name: 'RustLift',
          tag: 'MOTEUR UNIVERSEL EN RUST',
          desc: 'Moteur universel en Rust qui accélère les applications Python, Django / DRF, TypeScript / Node.js (N-API) et WebAssembly via une sérialisation JSON haute performance, validation parallèle, transformations et requêtes SQL-to-JSON directes.',
          url: 'https://edwinabreu47.github.io/rustlift/',
          linkLabel: 'Site officiel →',
        },
        {
          name: 'Calck',
          tag: 'SÉCURITÉ / CAP AUTH LOCK',
          desc: 'Implémentation CAP Auth Lock v1 pour signature contextuelle HTTP et sessions via X25519, HKDF-SHA256 et HMAC-SHA256 (Java & .NET).',
          url: 'https://edwinabreu47.github.io/CALCK/',
          linkLabel: 'Site officiel →',
        },
        {
          name: 'BlazorSugar',
          tag: 'BLAZOR / .NET 10+',
          desc: 'Bibliothèque moderne et accessible de composants composés pour Blazor (WASM & SSR) avec Tailwind CSS v4 et tokens OKLCH.',
          url: 'https://blazorsugar.cpro47.com/',
          linkLabel: 'Site officiel →',
        },
        {
          name: 'FlowPDF',
          tag: 'MOTEUR RUST · COLLAB FELIX BENZAN',
          desc: 'Moteur natif Rust de génération et extraction de documents (PDF, Word, Excel, tableaux et graphiques) avec SDKs .NET, Python, Java, Node.js et Rust.',
          url: 'https://codepro47rd.github.io/FlowPDF/',
          linkLabel: 'Site officiel →',
        },
      ],
    },
    install: {
      kicker: 'TÉLÉCHARGEMENT GRATUIT',
      heading: 'Installez RustiContainer en quelques secondes',
      subheading: 'Choisissez votre système et copiez la commande d’installation.',
      copyBtn: 'Copier la commande',
      copiedBtn: 'Copié',
      tabs: {
        linux: {
          label: 'Linux / macOS',
          title: 'Linux / macOS (1 ligne)',
          note: 'Installe rusticontainerd et rusticontainer (CLI + TUI) dans /usr/local/bin avec vérification SHA-256.',
        },
        windows: {
          label: 'Windows',
          title: 'Windows PowerShell (1 ligne)',
          note: 'Télécharge les binaires natifs Windows et les ajoute au PATH utilisateur.',
        },
        systemd: {
          label: 'Systemd',
          title: 'Systemd (Serveur Linux)',
          note: 'Configure /etc/systemd/system/rusticontainer.service en mode headless pour la production.',
        },
        desktop: {
          label: 'TUI & Desktop',
          title: 'App Desktop (Tauri) & TUI',
          note: 'L’app Desktop (Tauri) et la console TUI utilisent la même API REST/SSE sans alourdir le daemon.',
        },
      },
    },
    footer: {
      tagline: 'RustiContainer · Edwin Miguel Abreu Cruz · Licence AGPL-3.0',
    },
  },
};

import { Component } from '@angular/core';
import { LangCode, LandingTranslations, TRANSLATIONS } from '../i18n/translations';

const LANG_STORAGE_KEY = 'rc_landing_lang';

@Component({
  selector: 'app-home',
  templateUrl: 'home.page.html',
  styleUrls: ['home.page.scss'],
  standalone: false,
})
export class HomePage {
  lang: LangCode = 'es';
  selectedOs: 'linux' | 'windows' | 'systemd' | 'desktop' = 'linux';
  selectedPreview: 'daemon' | 'tui' | 'sandbox' = 'daemon';
  copiedKey = '';
  scrollY = 0;
  tiltX = 0;
  tiltY = 0;

  readonly installCmdStrings: Record<'linux' | 'windows' | 'systemd' | 'desktop', string> = {
    linux: 'curl -fsSL https://raw.githubusercontent.com/edwinabreu47/RustiContainer/main/install.sh | sh',
    windows: 'irm https://raw.githubusercontent.com/edwinabreu47/RustiContainer/main/install.ps1 | iex',
    systemd: 'curl -fsSL https://raw.githubusercontent.com/edwinabreu47/RustiContainer/main/install.sh | sh -s -- --with-systemd',
    desktop: 'rusticontainer tui   # o descarga el instalador Desktop en GitHub Releases',
  };

  constructor() {
    this.lang = this.loadSavedLang();
    document.documentElement.lang = this.lang;
  }

  get t(): LandingTranslations {
    return TRANSLATIONS[this.lang];
  }

  get activePreview() {
    return this.t.previewTabs.find((tab) => tab.id === this.selectedPreview) || this.t.previewTabs[0];
  }

  private loadSavedLang(): LangCode {
    try {
      const saved = localStorage.getItem(LANG_STORAGE_KEY);
      if (saved === 'es' || saved === 'en' || saved === 'pt' || saved === 'fr') {
        return saved;
      }
      const nav = (navigator.language || 'es').slice(0, 2).toLowerCase();
      if (nav === 'en' || nav === 'pt' || nav === 'fr' || nav === 'es') {
        return nav;
      }
    } catch {
      // ignore storage errors
    }
    return 'es';
  }

  changeLang(event: Event) {
    const val = (event.target as HTMLSelectElement).value as LangCode;
    if (val === 'es' || val === 'en' || val === 'pt' || val === 'fr') {
      this.lang = val;
      document.documentElement.lang = val;
      try {
        localStorage.setItem(LANG_STORAGE_KEY, val);
      } catch {
        // ignore storage errors
      }
    }
  }

  selectOs(event: CustomEvent) {
    const val = event.detail?.value;
    if (val === 'linux' || val === 'windows' || val === 'systemd' || val === 'desktop') {
      this.selectedOs = val;
    }
  }

  scrollTo(sectionId: string) {
    const el = document.getElementById(sectionId);
    if (el) {
      el.scrollIntoView({ behavior: 'smooth', block: 'start' });
    }
  }

  async copyCommand(text: string, key: string) {
    try {
      await navigator.clipboard.writeText(text);
      this.copiedKey = key;
      setTimeout(() => {
        if (this.copiedKey === key) this.copiedKey = '';
      }, 2000);
    } catch {
      this.copiedKey = key;
    }
  }

  onContentScroll(ev: CustomEvent) {
    const top = ev.detail?.scrollTop ?? 0;
    this.scrollY = top;
  }

  onShowcaseMove(ev: MouseEvent) {
    const el = ev.currentTarget as HTMLElement | null;
    if (!el) return;
    const rect = el.getBoundingClientRect();
    const nx = ((ev.clientX - rect.left) / rect.width - 0.5) * 2;
    const ny = ((ev.clientY - rect.top) / rect.height - 0.5) * 2;
    this.tiltX = Number((nx * 6).toFixed(2));
    this.tiltY = Number((ny * -6).toFixed(2));
  }

  onShowcaseLeave() {
    this.tiltX = 0;
    this.tiltY = 0;
  }

  get parallaxBackTransform(): string {
    const offset = Math.max(-28, Math.min(28, (this.scrollY - 700) * 0.04));
    return `perspective(1200px) translate3d(${this.tiltX * -1.4}px, ${offset}px, 0) rotateX(${this.tiltY * 0.7}deg) rotateY(${this.tiltX * 0.8}deg)`;
  }

  get parallaxFrontTransform(): string {
    const offset = Math.max(-36, Math.min(36, (this.scrollY - 700) * -0.055));
    return `perspective(1200px) translate3d(${this.tiltX * 1.8}px, ${offset}px, 40px) rotateX(${this.tiltY * 0.9}deg) rotateY(${this.tiltX * 1.1}deg)`;
  }
}

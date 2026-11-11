import { api } from "../api";
import { i18n } from "../i18n/index.svelte";
import type {
  AppLocale,
  BootstrapResponse,
  HistoryEntry,
  MediaItem,
  MediaType,
  Profile,
  ProfilePatch,
  RecommendMode,
  RecommendationFilters,
  RecommendedItem,
  RouteName,
} from "../types";

export interface ToastItem {
  id: number;
  message: string;
  error: boolean;
}

export type ModalState =
  | { kind: "none" }
  | { kind: "details"; id: string }
  | { kind: "info"; infoKind: "how" | "about" };

export const VALID_ROUTES: RouteName[] = ["discover", "saved", "taste", "history", "settings"];

export const MOOD_OPTIONS: Array<{ key: string; icon: string }> = [
  { key: "mroczny", icon: "moon" },
  { key: "lekki", icon: "leaf" },
  { key: "zagadkowy", icon: "search" },
  { key: "energetyczny", icon: "bolt" },
  { key: "emocjonalny", icon: "heart" },
];

function parseHashRoute(): RouteName {
  if (typeof location === "undefined") return "discover";
  const raw = location.hash.replace(/^#/, "");
  return (VALID_ROUTES as string[]).includes(raw) ? (raw as RouteName) : "discover";
}

class AppStore {
  bootStatus = $state<"loading" | "auth" | "ready" | "error">("loading");
  bootError = $state("");

  data = $state<BootstrapResponse | null>(null);
  profile = $state<Profile | null>(null);

  route = $state<RouteName>("discover");
  type = $state<MediaType>("movies");
  mode = $state<RecommendMode>("mood");
  query = $state("");
  seedId = $state<string | null>(null);
  moods = $state<string[]>([]);
  filters = $state<RecommendationFilters>({});
  filterOpen = $state(false);
  results = $state<RecommendedItem[]>([]);
  resultLabel = $state<"initial" | RecommendMode>("initial");
  sort = $state<"match" | "year" | "title">("match");
  view = $state<"grid" | "list">("grid");
  limit = $state(5);
  busy = $state(false);
  error = $state("");

  collectionType = $state<"all" | MediaType>("all");
  collectionQuery = $state("");
  menuOpen = $state(false);

  draftGenres = $state<string[]>([]);
  draftCreators = $state<string[]>([]);

  toasts = $state<ToastItem[]>([]);
  modal = $state<ModalState>({ kind: "none" });
  lastFocus = $state<HTMLElement | null>(null);
  fontScalePreview = $state<number | null>(null);

  private requestSeq = 0;
  private toastSeq = 0;

  get hasDraftChanges(): boolean {
    if (!this.profile) return false;
    const g1 = [...this.draftGenres].sort().join("\0");
    const g2 = [...this.profile.genres].sort().join("\0");
    const c1 = [...this.draftCreators].sort().join("\0");
    const c2 = [...this.profile.creators].sort().join("\0");
    return g1 !== g2 || c1 !== c2;
  }

  get activeFontScale(): number {
    return this.fontScalePreview ?? this.profile?.settings.fontScale ?? 1.5;
  }

  itemById(id: string | null | undefined): MediaItem | undefined {
    if (!id || !this.data) return undefined;
    return this.data.catalog.find((x) => x.id === id);
  }

  makeDraft() {
    if (!this.profile) return;
    this.draftGenres = [...this.profile.genres];
    this.draftCreators = [...this.profile.creators];
  }

  applyDocumentSettings() {
    if (typeof document === "undefined") return;
    const scale = this.activeFontScale;
    document.documentElement.style.setProperty("--font-scale", String(scale));
    if (this.profile) {
      document.body.classList.toggle("no-motion", !this.profile.settings.animations);
      document.body.classList.toggle("compact", this.profile.settings.compact);
    } else {
      document.body.classList.remove("no-motion", "compact");
    }
    document.body.classList.toggle("menu-open", this.menuOpen);
  }

  toast(message: string, error = false) {
    const id = ++this.toastSeq;
    this.toasts = [...this.toasts, { id, message, error }];
    setTimeout(() => {
      this.toasts = this.toasts.filter((t) => t.id !== id);
    }, 4200);
  }

  async boot() {
    this.bootStatus = "loading";
    this.bootError = "";
    try {
      const session = await api.session();
      if (!session.user) {
        this.bootStatus = "auth";
        this.applyDocumentSettings();
        return;
      }
      const bootstrap = await api.bootstrap();
      this.data = bootstrap;
      this.profile = bootstrap.profile;
      if (bootstrap.profile.settings.language) {
        i18n.setLocale(bootstrap.profile.settings.language);
      }
      this.makeDraft();
      this.results = bootstrap.recommendations;
      this.resultLabel = "initial";
      this.route = parseHashRoute();
      this.bootStatus = "ready";
      this.applyDocumentSettings();
    } catch (err) {
      this.bootError = i18n.formatError(err);
      this.bootStatus = "error";
    }
  }

  forgetAccount() {
    this.requestSeq++;
    this.modal = { kind: "none" };
    this.data = null;
    this.profile = null;
    this.draftGenres = [];
    this.draftCreators = [];
    this.type = "movies";
    this.mode = "mood";
    this.query = "";
    this.seedId = null;
    this.moods = [];
    this.filters = {};
    this.filterOpen = false;
    this.results = [];
    this.resultLabel = "initial";
    this.sort = "match";
    this.view = "grid";
    this.limit = 5;
    this.busy = false;
    this.error = "";
    this.collectionType = "all";
    this.collectionQuery = "";
    this.menuOpen = false;
    this.fontScalePreview = null;
    this.bootStatus = "auth";
    this.applyDocumentSettings();
  }

  async logout() {
    await api.logout();
    this.forgetAccount();
    if (typeof history !== "undefined") {
      history.replaceState(null, "", location.pathname);
    }
  }

  navigate(route: RouteName) {
    if (!this.profile) return;
    this.route = route;
    this.menuOpen = false;
    this.collectionQuery = "";
    if (route === "taste" && !this.draftGenres.length && this.profile.genres.length) {
      this.makeDraft();
    }
    this.applyDocumentSettings();
    if (typeof window !== "undefined") {
      window.scrollTo({ top: 0, behavior: "instant" });
    }
  }

  go(route: RouteName) {
    if (typeof location !== "undefined" && location.hash !== `#${route}`) {
      location.hash = route;
    } else {
      this.navigate(route);
    }
  }

  async generate(scroll = false) {
    if (this.busy) return;
    this.error = "";
    const req = ++this.requestSeq;
    this.busy = true;
    this.limit = this.type === "music" ? 8 : 5;
    try {
      const response = await api.recommend({
        type: this.type,
        mode: this.mode,
        query: this.query,
        seedId: this.seedId,
        moods: this.mode === "mood" ? this.moods : [],
        filters: this.filters,
      });
      if (req !== this.requestSeq) return;
      this.results = response.results;
      this.profile = response.profile;
      this.resultLabel = this.mode;
      this.busy = false;
      if (scroll && this.route === "discover") {
        setTimeout(() => {
          document
            .querySelector("#results")
            ?.scrollIntoView({ behavior: "smooth", block: "start" });
        }, 20);
      }
    } catch (err) {
      if (req !== this.requestSeq) return;
      this.busy = false;
      const message = i18n.formatError(err);
      this.error = message;
      if (this.route !== "discover") {
        this.toast(message, true);
      }
    }
  }

  async toggleSaved(id: string) {
    try {
      this.profile = await api.save(id);
      const saved = this.profile.saved.includes(id);
      this.toast(
        i18n.t(saved ? "toasts.addedToCollection" : "toasts.removedFromCollection"),
      );
    } catch (err) {
      this.toast(i18n.formatError(err), true);
    }
  }

  async toggleSeen(id: string) {
    try {
      this.profile = await api.seen(id);
      const seen = this.profile.seen.includes(id);
      this.toast(i18n.t(seen ? "toasts.markedSeen" : "toasts.unmarkedSeen"));
    } catch (err) {
      this.toast(i18n.formatError(err), true);
    }
  }

  async rateItem(id: string, rating: number) {
    try {
      this.profile = await api.rate(id, rating);
      this.toast(i18n.t(rating ? "toasts.ratingSaved" : "toasts.ratingRemoved"));
    } catch (err) {
      this.toast(i18n.formatError(err), true);
    }
  }

  async updateProfile(patch: ProfilePatch, toastKey?: string) {
    try {
      this.profile = await api.profile(patch);
      this.fontScalePreview = null;
      this.applyDocumentSettings();
      if (toastKey) this.toast(i18n.t(toastKey));
      return true;
    } catch (err) {
      this.fontScalePreview = null;
      this.applyDocumentSettings();
      this.toast(i18n.formatError(err), true);
      return false;
    }
  }

  async setLanguage(locale: AppLocale) {
    i18n.setLocale(locale);
    if (this.profile) {
      await this.updateProfile({ settings: { language: locale } }, "settings.toastLanguageSaved");
    }
  }

  async saveDraft() {
    const ok = await this.updateProfile(
      { genres: this.draftGenres, creators: this.draftCreators },
      "taste.toastSaved",
    );
    if (ok) this.makeDraft();
  }

  async repeatHistory(entry: HistoryEntry) {
    this.type = entry.type;
    this.mode = entry.mode;
    this.query = entry.query;
    this.seedId = entry.seedId;
    this.moods = [...entry.moods];
    this.filters = { ...entry.filters };
    this.go("discover");
    await this.generate(true);
  }

  openDetails(id: string) {
    this.lastFocus = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    this.modal = { kind: "details", id };
  }

  openInfo(infoKind: "how" | "about") {
    this.lastFocus = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    this.modal = { kind: "info", infoKind };
  }

  closeModal() {
    this.modal = { kind: "none" };
    const prev = this.lastFocus;
    this.lastFocus = null;
    setTimeout(() => prev?.focus?.(), 0);
  }
}

export const store = new AppStore();

import pl from "./locales/pl.json";
import en from "./locales/en.json";
import type { AppLocale, MediaItem, ReasonDetail } from "../types";

type LocaleDict = typeof pl;

const LOCALES: Record<AppLocale, LocaleDict> = { pl, en };
const STORAGE_KEY = "rezonance_locale";

function detectInitialLocale(): AppLocale {
  if (typeof window !== "undefined") {
    try {
      const saved = window.localStorage.getItem(STORAGE_KEY);
      if (saved === "pl" || saved === "en") return saved;
    } catch {
      // Ignore storage access errors
    }
  }
  return "pl";
}

class I18nStore {
  locale = $state<AppLocale>(detectInitialLocale());

  get dict(): LocaleDict {
    return LOCALES[this.locale] ?? pl;
  }

  setLocale(next: AppLocale) {
    this.locale = next;
    if (typeof document !== "undefined") {
      document.documentElement.lang = next;
    }
    if (typeof window !== "undefined") {
      try {
        window.localStorage.setItem(STORAGE_KEY, next);
      } catch {
        // Ignore storage errors
      }
    }
  }

  t(path: string, vars?: Record<string, string | number>): string {
    const template = resolveKey(this.dict, path) ?? resolveKey(pl, path) ?? path;
    if (!vars) return template;
    return template.replace(/\{(\w+)\}/g, (_, key: string) =>
      vars[key] !== undefined ? String(vars[key]) : `{${key}}`,
    );
  }

  genre(rawGenre: string): string {
    return resolveKey(this.dict.genres, rawGenre) ?? rawGenre;
  }

  formatDate(value: string): string {
    const bcp47 = this.locale === "pl" ? "pl-PL" : "en-US";
    return new Intl.DateTimeFormat(bcp47, {
      day: "numeric",
      month: "long",
      hour: "2-digit",
      minute: "2-digit",
    }).format(new Date(value));
  }

  formatDuration(item: MediaItem): string {
    if (item.type === "music") {
      return `${Math.floor(item.duration / 60)}:${String(item.duration % 60).padStart(2, "0")}`;
    }
    if (item.type === "series") {
      return this.t("modal.durationSeries", { minutes: item.duration });
    }
    return this.t("modal.durationMovies", {
      hours: Math.floor(item.duration / 60),
      minutes: item.duration % 60,
    });
  }

  formatReason(detail: ReasonDetail): string {
    switch (detail.kind) {
      case "shared_vibe":
        return this.t("reasons.sharedVibe", {
          seedTitle: detail.seedTitle,
          tags: detail.tags.map((tag) => this.genre(tag).toLowerCase()).join(", "),
        });
      case "same_creator":
        return this.t("reasons.sameCreator", { creator: detail.creator });
      case "matches_selection":
        return this.t("reasons.matchesSelection", {
          tags: detail.tags.map((tag) => this.genre(tag).toLowerCase()).join(", "),
        });
      case "in_your_taste":
        return this.t("reasons.inYourTaste", {
          genres: detail.genres.map((g) => this.genre(g)).join(", "),
        });
      case "liked_creator":
        return this.t("reasons.likedCreator", { creator: detail.creator });
      case "discovery_fallback":
        return this.t("reasons.discoveryFallback");
    }
  }

  formatReasons(item: {
    reasons?: string[];
    reasonDetails?: ReasonDetail[];
  }): string[] {
    if (item.reasonDetails?.length) {
      return item.reasonDetails.map((d) => this.formatReason(d));
    }
    return item.reasons ?? [];
  }

  formatError(err: unknown): string {
    if (err && typeof err === "object") {
      if ("code" in err && typeof err.code === "string") {
        const translated = resolveKey(this.dict, `errors.${err.code}`);
        if (translated) return translated;
      }
      if ("message" in err && typeof err.message === "string" && err.message) {
        return err.message;
      }
      if ("error" in err && typeof err.error === "string" && err.error) {
        return err.error;
      }
    }
    return this.t("errors.generic_save_error");
  }
}

function resolveKey(obj: unknown, path: string): string | undefined {
  let curr: unknown = obj;
  for (const part of path.split(".")) {
    if (!curr || typeof curr !== "object" || !(part in curr)) return undefined;
    curr = Reflect.get(curr, part);
  }
  return typeof curr === "string" ? curr : undefined;
}

export const i18n = new I18nStore();

if (typeof document !== "undefined") {
  document.documentElement.lang = i18n.locale;
}

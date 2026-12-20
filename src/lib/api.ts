import { invoke } from "@tauri-apps/api/core";
import type {
  AniListImportResponse,
  BootstrapResponse,
  ExportResponse,
  HistoryEntry,
  MediaItem,
  Profile,
  ProfilePatch,
  RecommendInput,
  RecommendResponse,
} from "./types";

export class ApiError extends Error {
  status: number;
  code?: string;

  constructor(message: string, status = 500, code?: string) {
    super(message);
    this.status = status;
    this.code = code;
  }
}

export const asset = (path: string): string => {
  if (/^(https?:\/\/|data:)/.test(path)) return path;
  return `/assets/${path.replace(/^\/+/, "")}`;
};

export function fallbackCover(e: Event): void {
  const img = e.currentTarget as HTMLImageElement | null;
  if (!img || img.dataset.fallbackApplied) return;
  img.dataset.fallbackApplied = "1";
  img.src = asset("logo.png");
}

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

function parseErrorShape(err: unknown): { message: string; code?: string; status: number } {
  if (err && typeof err === "object") {
    const code = "code" in err && typeof err.code === "string" ? err.code : undefined;
    const msg =
      "error" in err && typeof err.error === "string"
        ? err.error
        : "message" in err && typeof err.message === "string"
          ? err.message
          : "";
    if (msg) return { message: msg, code, status: 400 };
  }
  if (typeof err === "string") {
    try {
      const parsed: unknown = JSON.parse(err);
      return parseErrorShape(parsed);
    } catch {
      return { message: err, status: 500 };
    }
  }
  return { message: "Operation failed.", code: "generic_save_error", status: 500 };
}

async function tauriCall<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(cmd, args);
  } catch (err) {
    if (err instanceof ApiError) throw err;
    const parsed = parseErrorShape(err);
    throw new ApiError(parsed.message, parsed.status, parsed.code);
  }
}

async function httpRequest<T>(path: string, options: RequestInit = {}): Promise<T> {
  let response: Response;
  try {
    response = await fetch(`/api${path}`, {
      ...options,
      credentials: "same-origin",
      cache: "no-store",
      headers: {
        "Content-Type": "application/json",
        "X-Rezonance-Client": "web",
        ...(options.headers ?? {}),
      },
    });
  } catch {
    throw new ApiError(
      "Nie można połączyć się z serwerem. Uruchom serwer Rezonance i spróbuj ponownie.",
      0,
      "network_error",
    );
  }

  let data: unknown = {};
  try {
    data = await response.json();
  } catch {
    // Non-JSON response handled below
  }

  if (!response.ok) {
    const parsed = parseErrorShape(data);
    throw new ApiError(
      parsed.message || "Nie udało się zapisać zmiany. Spróbuj ponownie.",
      response.status,
      parsed.code,
    );
  }

  return data as T;
}

export const api = {
  bootstrap: (): Promise<BootstrapResponse> =>
    isTauriRuntime() ? tauriCall("bootstrap") : httpRequest("/bootstrap"),

  recommend: (input: RecommendInput): Promise<RecommendResponse> =>
    isTauriRuntime()
      ? tauriCall("recommend_items", { input })
      : httpRequest("/recommend", { method: "POST", body: JSON.stringify(input) }),

  search: (query: string): Promise<MediaItem[]> =>
    isTauriRuntime()
      ? tauriCall("search_catalog", { query })
      : httpRequest(`/search?q=${encodeURIComponent(query)}`),

  profile: (patch: ProfilePatch): Promise<Profile> =>
    isTauriRuntime()
      ? tauriCall("patch_profile", { patch })
      : httpRequest("/profile", { method: "PATCH", body: JSON.stringify(patch) }),

  save: (id: string): Promise<Profile> =>
    isTauriRuntime()
      ? tauriCall("toggle_saved", { id })
      : httpRequest("/saved", { method: "POST", body: JSON.stringify({ id }) }),

  rate: (id: string, rating: number): Promise<Profile> =>
    isTauriRuntime()
      ? tauriCall("rate_item", { id, rating })
      : httpRequest("/ratings", { method: "POST", body: JSON.stringify({ id, rating }) }),

  seen: (id: string): Promise<Profile> =>
    isTauriRuntime()
      ? tauriCall("toggle_seen", { id })
      : httpRequest("/seen", { method: "POST", body: JSON.stringify({ id }) }),

  history: (): Promise<HistoryEntry[]> =>
    isTauriRuntime() ? tauriCall("get_history") : httpRequest("/history"),

  export: (): Promise<ExportResponse> =>
    isTauriRuntime() ? tauriCall("export_profile") : httpRequest("/export"),

  importAnilist: (username: string): Promise<AniListImportResponse> =>
    isTauriRuntime()
      ? tauriCall("import_anilist", { username })
      : httpRequest("/import/anilist", { method: "POST", body: JSON.stringify({ username }) }),
};

import { invoke } from "@tauri-apps/api/core";
import type {
  AuthResponse,
  BootstrapResponse,
  ExportResponse,
  HistoryEntry,
  MediaItem,
  Profile,
  ProfilePatch,
  RecommendInput,
  RecommendResponse,
  SessionResponse,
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

let csrf: string | null = null;
let epoch = 0;

export const asset = (path: string): string => `/assets/${path.replace(/^\/+/, "")}`;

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
    if (msg) return { message: msg, code, status: code === "unauthorized" ? 401 : 400 };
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

async function tauriCall<T>(cmd: string, args?: Record<string, unknown>, isAuth = false): Promise<T> {
  const requestEpoch = epoch;
  try {
    const data = await invoke<T>(cmd, args);
    if (!isAuth && requestEpoch !== epoch) {
      throw new ApiError("Sesja została zmieniona.", 409, "session_changed");
    }
    return data;
  } catch (err) {
    if (err instanceof ApiError) throw err;
    const parsed = parseErrorShape(err);
    if (!isAuth && parsed.code === "unauthorized") {
      csrf = null;
      epoch++;
      window.dispatchEvent(new Event("auth-required"));
    }
    throw new ApiError(parsed.message, parsed.status, parsed.code);
  }
}

async function httpRequest<T>(path: string, options: RequestInit = {}): Promise<T> {
  let response: Response;
  const requestEpoch = epoch;
  try {
    response = await fetch(`/api${path}`, {
      ...options,
      credentials: "same-origin",
      cache: "no-store",
      headers: {
        "Content-Type": "application/json",
        "X-Rezonance-Client": "web",
        ...(csrf ? { "X-CSRF-Token": csrf } : {}),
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

  if (requestEpoch !== epoch) {
    throw new ApiError("Sesja została zmieniona.", 409, "session_changed");
  }

  if (!response.ok) {
    if (response.status === 401 && !path.startsWith("/auth/")) {
      csrf = null;
      epoch++;
      window.dispatchEvent(new Event("auth-required"));
    }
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
  session: async (): Promise<SessionResponse> => {
    const data = isTauriRuntime()
      ? await tauriCall<SessionResponse>("auth_session", undefined, true)
      : await httpRequest<SessionResponse>("/auth/session");
    csrf = data.csrf;
    return data;
  },

  register: async (input: {
    email: string;
    name: string;
    password: string;
  }): Promise<AuthResponse> => {
    const data = isTauriRuntime()
      ? await tauriCall<AuthResponse>("auth_register", { input }, true)
      : await httpRequest<AuthResponse>("/auth/register", {
          method: "POST",
          body: JSON.stringify(input),
        });
    epoch++;
    csrf = data.csrf;
    return data;
  },

  login: async (input: { email: string; password: string }): Promise<AuthResponse> => {
    const data = isTauriRuntime()
      ? await tauriCall<AuthResponse>("auth_login", { input }, true)
      : await httpRequest<AuthResponse>("/auth/login", {
          method: "POST",
          body: JSON.stringify(input),
        });
    epoch++;
    csrf = data.csrf;
    return data;
  },

  logout: async (): Promise<void> => {
    if (isTauriRuntime()) {
      await tauriCall("auth_logout", undefined, true);
    } else {
      await httpRequest("/auth/logout", { method: "POST" });
    }
    csrf = null;
    epoch++;
  },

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
};

export type MediaType = "movies" | "series" | "music";
export type RecommendMode = "mood" | "title" | "taste";
export type RouteName = "discover" | "saved" | "taste" | "history" | "settings";
export type AppLocale = "pl" | "en";

export interface MediaItem {
  id: string;
  type: MediaType;
  title: string;
  original?: string | null;
  year: number;
  duration: number;
  creator: string;
  genres: string[];
  tags: string[];
  description: string;
  image: string;
}

export type ReasonDetail =
  | { kind: "shared_vibe"; seedTitle: string; tags: string[] }
  | { kind: "same_creator"; creator: string }
  | { kind: "matches_selection"; tags: string[] }
  | { kind: "in_your_taste"; genres: string[] }
  | { kind: "liked_creator"; creator: string }
  | { kind: "discovery_fallback" };

export interface RecommendedItem extends MediaItem {
  match: number;
  reasons: string[];
  reasonDetails?: ReasonDetail[];
}

export interface PublicUser {
  id: string;
  email: string;
  createdAt?: number;
}

export interface ProfileSettings {
  compact: boolean;
  animations: boolean;
  hideSeen: boolean;
  fontScale: number;
  language?: AppLocale | null;
}

export interface RecommendationFilters {
  genre?: string;
  year?: string;
  maxDuration?: string;
}

export interface HistoryEntry {
  id: string;
  at: string;
  type: MediaType;
  mode: RecommendMode;
  query: string;
  seedId: string | null;
  moods: string[];
  filters: RecommendationFilters;
  resultIds: string[];
}

export interface Profile {
  name: string;
  genres: string[];
  creators: string[];
  saved: string[];
  ratings: Record<string, number>;
  seen: string[];
  history: HistoryEntry[];
  settings: ProfileSettings;
}

export interface SessionResponse {
  user: PublicUser | null;
  csrf: string | null;
}

export interface AuthResponse {
  user: PublicUser;
  csrf: string;
}

export interface BootstrapResponse {
  catalog: MediaItem[];
  profile: Profile;
  user: PublicUser;
  genres: string[];
  creators: string[];
  recommendations: RecommendedItem[];
}

export interface RecommendResponse {
  results: RecommendedItem[];
  entry: HistoryEntry;
  profile: Profile;
}

export interface ExportResponse {
  application: string;
  version: number;
  exportedAt: string;
  account: PublicUser;
  profile: Profile;
}

export interface RecommendInput {
  type: MediaType;
  mode: RecommendMode;
  query: string;
  seedId: string | null;
  moods: string[];
  filters: RecommendationFilters;
}

export interface ProfilePatch {
  name?: string;
  genres?: string[];
  creators?: string[];
  settings?: Partial<ProfileSettings>;
}

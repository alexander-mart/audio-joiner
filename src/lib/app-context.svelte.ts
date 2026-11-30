import { getContext, setContext } from "svelte";

export type AppScreen =
  | "assign"
  | "topics"
  | "topic"
  | "chunks"
  | "settings"
  | "history";

const APP_CTX = Symbol("audio-joiner-app");

export type NavigateFn = (screen: AppScreen, topicId?: string | null) => void;

export interface AppContext {
  navigate: NavigateFn;
  readonly selectedTopicId: string | null;
  refreshKey: number;
  bumpRefresh: () => void;
}

export function setAppContext(ctx: AppContext): void {
  setContext(APP_CTX, ctx);
}

export function useApp(): AppContext {
  const ctx = getContext<AppContext>(APP_CTX);
  if (!ctx) throw new Error("App context is not available");
  return ctx;
}
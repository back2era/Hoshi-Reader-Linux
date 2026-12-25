import { persisted } from "./persisted.svelte";

export type LanguageMode = "system" | "zh" | "en";
export type ResolvedLocale = "zh" | "en";

const store = persisted<{ language: LanguageMode }>("app.language", { language: "system" });

export const languageConfig = store.config;

export function resolveLocale(mode: LanguageMode = store.config.language): ResolvedLocale {
  if (mode === "zh" || mode === "en") return mode;
  return navigator.language.toLowerCase().startsWith("zh") ? "zh" : "en";
}

export function getLocale(): ResolvedLocale {
  return resolveLocale(store.config.language);
}

export function isZh(): boolean {
  return getLocale() === "zh";
}

export function tr(zh: string, en: string): string {
  return getLocale() === "zh" ? zh : en;
}

export function intlLocale(): string {
  return getLocale() === "zh" ? "zh-CN" : "en-US";
}

export function syncDocumentLang() {
  if (typeof document !== "undefined") {
    document.documentElement.lang = getLocale() === "zh" ? "zh-CN" : "en";
  }
}

export function setLanguage(language: LanguageMode) {
  store.config.language = language;
  store.save();
  syncDocumentLang();
}

syncDocumentLang();

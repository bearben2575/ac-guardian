import zhCn from "./zh-CN.json";
import enUs from "./en-US.json";
import type { AppLanguage } from "../types/ipc";

type Dict = Record<string, string>;

export function resolveLang(pref: AppLanguage): "zh-cn" | "en-us" {
  if (pref === "zh-cn" || pref === "en-us") return pref;
  return navigator.language.toLowerCase().startsWith("zh") ? "zh-cn" : "en-us";
}

export function createTranslator(lang: "zh-cn" | "en-us") {
  const dict: Dict = lang === "zh-cn" ? zhCn : enUs;
  return (key: string): string => dict[key] ?? (enUs as Dict)[key] ?? key;
}

/**
 * Extracts the localized section from bilingual GitHub Release notes generated
 * with `<!-- lang:zh-CN --> ... <!-- /lang:zh-CN -->` and `<!-- lang:en --> ... <!-- /lang:en -->` markers.
 * Falls back gracefully to the full text for legacy single-language releases.
 */
export function extractReleaseNotesForLang(raw: string, lang: "zh-cn" | "en-us"): string {
  if (!raw) return "";
  const tag = lang === "zh-cn" ? "zh-CN" : "en";
  const otherTag = lang === "zh-cn" ? "en" : "zh-CN";
  const matchTag = (t: string) => {
    const re = new RegExp(`<!--\\s*lang:${t}\\s*-->([\\s\\S]*?)<!--\\s*\\/lang:${t}\\s*-->`, "i");
    const m = raw.match(re);
    return m ? m[1].trim() : null;
  };
  return matchTag(tag) ?? matchTag(otherTag) ?? raw.trim();
}

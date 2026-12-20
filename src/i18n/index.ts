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

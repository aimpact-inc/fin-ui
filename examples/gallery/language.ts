import { locale as deviceLocale, UrlScheme } from "nsh";
import type { Locale } from "fin-ui";

/** `?lang=en` or `?lang=zh` in the page's address, which a site that frames the gallery sets. */
const asked = UrlScheme.url()?.match(/[?&]lang=(en|zh)(?![\w-])/)?.[1];

/** The gallery's language: the address's, else the device's, with English for every language but Chinese. */
export const lang: "en" | "zh" = (asked ?? deviceLocale()).startsWith("zh") ? "zh" : "en";
export const locale: Locale = lang === "en" ? "en" : "zh-Hans";
export const t = (en: string, zh: string) => (lang === "en" ? en : zh);

/** A rise and a fall on a chart, in the colors the cards take from the locale: red up in simplified Chinese. */
export const [upClass, downClass] = lang === "en"
  ? ["fill-price-up stroke-price-up", "fill-price-down stroke-price-down"]
  : ["fill-price-down stroke-price-down", "fill-price-up stroke-price-up"];

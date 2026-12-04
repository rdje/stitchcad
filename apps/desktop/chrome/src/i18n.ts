import { FluentBundle, FluentResource, type FluentVariable } from "@fluent/bundle";
import english from "./locales/en.ftl";

declare function createShellMessage(locale: string, fluent: {
  FluentBundle: typeof FluentBundle;
  FluentResource: typeof FluentResource;
}, source: string, pseudoPreview: boolean): (id: string, args?: Record<string, FluentVariable>) => string;

const pseudoPreview = document.documentElement.hasAttribute("data-pseudo-preview");
export const shellMessage = createShellMessage("en", { FluentBundle, FluentResource }, english, pseudoPreview);

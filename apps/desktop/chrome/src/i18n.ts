import { FluentBundle, FluentResource } from "@fluent/bundle";
import english from "./locales/en.ftl";

const messages = new FluentBundle("en");
const resourceErrors = messages.addResource(new FluentResource(english));
if (resourceErrors.length) throw resourceErrors[0];

export function shellMessage(id: string): string {
  const pattern = messages.getMessage(id)?.value;
  if (pattern == null) throw new Error(`Missing English shell message ${id}`);
  const errors: Error[] = [];
  const text = messages.formatPattern(pattern, null, errors);
  if (errors.length) throw errors[0];
  return text;
}

"use strict";

function createShellMessage(locale, {FluentBundle, FluentResource}, source) {
  const messages = new FluentBundle(locale);
  const resourceErrors = messages.addResource(new FluentResource(source));
  if (resourceErrors.length) throw resourceErrors[0];

  return function shellMessage(id, args) {
    const pattern = messages.getMessage(id)?.value;
    if (pattern == null) throw new Error(`Missing ${locale} shell message ${id}`);
    const errors = [];
    const text = messages.formatPattern(pattern, args, errors);
    if (errors.length) throw errors[0];
    return text;
  };
}

"use strict";

const PSEUDO_LETTERS = "ȧƀƈḓḗƒɠħīĵķŀḿńǿƥɋřşŧŭṽẇẋẏẑ";

function expandMessage(text) {
  let letters = 0;
  return text.replace(/[a-z]/gi, (letter) => {
    const lower = letter.toLowerCase();
    const accent = PSEUDO_LETTERS[lower.charCodeAt(0) - 97];
    const replacement = letter === lower ? accent : accent.toUpperCase();
    return letters++ % 2 === 0 ? replacement.repeat(2) : replacement;
  });
}

function createShellMessage(locale, {FluentBundle, FluentResource}, source, pseudoPreview = false) {
  const integers = new Intl.NumberFormat(locale, {useGrouping: false});
  const messages = new FluentBundle(locale, {
    transform: pseudoPreview ? expandMessage : undefined,
    functions: {
      INTEGER: ([decimal]) => {
        if (typeof decimal !== "string" || !/^-?\d+$/.test(decimal)) {
          throw new TypeError("INTEGER expects canonical decimal text.");
        }
        return integers.format(BigInt(decimal));
      },
    },
  });
  const resourceErrors = messages.addResource(new FluentResource(source));
  if (resourceErrors.length) throw resourceErrors[0];

  return function shellMessage(id, args) {
    const pattern = messages.getMessage(id)?.value;
    if (pattern == null) throw new Error(`Missing ${locale} shell message ${id}`);
    const errors = [];
    const text = messages.formatPattern(pattern, args, errors);
    if (errors.length) throw errors[0];
    if (!pseudoPreview) return text;
    return `⟦${text.replaceAll("\u2068", "\u2068‹").replaceAll("\u2069", "›\u2069")}⟧`;
  };
}

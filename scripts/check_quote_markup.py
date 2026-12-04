"""Check that static quote controls get their visible text from Fluent."""

import argparse
from collections import Counter
from html.parser import HTMLParser
from pathlib import Path
import sys


QUOTE_ELEMENTS = {
    'quote-pack-order': 'details',
    'quote-order-heading': 'summary',
    'quote-order-hint': 'p',
    'quote-order-fields': 'fieldset',
    'preview-quote-pack': 'button',
    'save-quote-pack': 'button',
    'quote-pack-result': 'section',
    'quote-pack-downloads': 'div',
    'quote-pack-json': 'a',
    'quote-pack-html': 'a',
}
TEXT_ATTRIBUTES = {
    'alt', 'aria-description', 'aria-label', 'aria-roledescription', 'aria-valuetext',
    'label', 'placeholder', 'title',
}
VOID_ELEMENTS = {'area', 'base', 'br', 'col', 'embed', 'hr', 'img', 'input',
                 'link', 'meta', 'param', 'source', 'track', 'wbr'}


class QuoteMarkup(HTMLParser):
    def __init__(self):
        super().__init__()
        self.open_tags = []
        self.controls = Counter()
        self.failures = []

    def problem(self, message):
        line, _ = self.getpos()
        self.failures.append(f'{line} {message}')

    def handle_starttag(self, tag, attrs):
        fields = dict(attrs)
        control = fields.get('id')
        if control in QUOTE_ELEMENTS:
            self.controls[control] += 1
            if tag != QUOTE_ELEMENTS[control]:
                self.problem(f'{control} must use a {QUOTE_ELEMENTS[control]} element')
        if not self.open_tags and control not in QUOTE_ELEMENTS:
            return
        for attribute, value in attrs:
            if attribute in TEXT_ATTRIBUTES and value and value.strip():
                self.problem(f'Inline quote {attribute} belongs in the Fluent catalogue')
        if tag == 'input' and (fields.get('type') or '').lower() in {'button', 'submit', 'reset'}:
            if (fields.get('value') or '').strip():
                self.problem('Inline quote button text belongs in the Fluent catalogue')
        if tag not in VOID_ELEMENTS:
            self.open_tags.append(tag)

    def handle_startendtag(self, tag, attrs):
        self.handle_starttag(tag, attrs)
        if tag not in VOID_ELEMENTS:
            self.handle_endtag(tag)

    def handle_endtag(self, tag):
        if tag in self.open_tags:
            while self.open_tags.pop() != tag:
                pass

    def handle_data(self, data):
        if self.open_tags and data.strip():
            self.problem('Inline quote text belongs in the Fluent catalogue')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('page', type=Path, nargs='?', default=Path('apps/web/index.html'))
    page = parser.parse_args().page
    markup = QuoteMarkup()
    markup.feed(page.read_text(encoding='utf-8'))
    markup.close()
    for control in QUOTE_ELEMENTS:
        count = markup.controls[control]
        if count != 1:
            markup.failures.append(f'expected one {control} element, found {count}')
    if markup.failures:
        for failure in markup.failures:
            print(f'{page}:{failure}', file=sys.stderr)
        return 1
    print(f'Quote markup: {len(QUOTE_ELEMENTS)} controls and regions checked.')
    return 0


if __name__ == '__main__':
    sys.exit(main())

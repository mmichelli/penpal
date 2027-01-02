#!/usr/bin/env python3
"""Check words.json and build index.html from it, and credits.html from CREDITS.md.

The Norwegian page, no/index.html, is the same template with no/ord.json in it. no/page.json says what
each English text in the template is in Norwegian."""

import base64
import json
import re
from html import escape
from pathlib import Path

ROOT = Path(__file__).parent
SPEAKER = (
    '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 9.5v5h4l5 4v-13l-5 4z'
    'M16.5 9a4 4 0 0 1 0 6M19 6.5a8 8 0 0 1 0 11"/></svg>'
)


def curly(text: str) -> str:
    return text.replace("'", "’")


def whole_word(word: str) -> re.Pattern:
    return re.compile(rf"(?<![\w’]){re.escape(curly(word))}(?![\w’])", re.IGNORECASE)


def check(groups: list) -> None:
    seen = {}
    for group in groups:
        for entry in group:
            word = entry["word"]
            if seen.setdefault(word, entry) != entry:
                raise SystemExit(f"{word}: not the same in all its groups")
            if not whole_word(word).search(curly(entry["example"])):
                raise SystemExit(f"{word}: not in its own example")
            if "drawing" in entry and not (ROOT / entry["drawing"]).is_file():
                raise SystemExit(f"{word}: {entry['drawing']} is missing")


def norwegian_form(word: str, example: str) -> str:
    """The word as it stands in its example. Norwegian puts "the" and more at the end: låve, låven; veske, veska."""
    for form in (re.escape(word), re.escape(word) + r"\w+", re.escape(word[:-1]) + r"\w+"):
        if found := re.search(rf"(?<!\w){form}(?!\w)", example, re.IGNORECASE):
            return found[0]
    raise SystemExit(f"{word}: not in its own example")


def check_norwegian(groups: list) -> None:
    used = set()
    for entry in (entry for group in groups for entry in group):
        norwegian_form(entry["word"], entry["example"])
        if not (ROOT / entry["drawing"]).is_file():
            raise SystemExit(f"{entry['word']}: {entry['drawing']} is missing")
        used.add(entry["drawing"])
    for file in sorted((ROOT / "no/drawings").iterdir()):
        if f"no/drawings/{file.name}" not in used:
            raise SystemExit(f"no/drawings/{file.name}: no word uses it")


def drawing_html(entry: dict) -> str:
    svg = ""
    if "drawing" in entry:
        svg = (ROOT / entry["drawing"]).read_text().strip()
        svg = svg.replace("<svg ", '<svg aria-hidden="true" ', 1)
    return f'<div class="drawing">{svg}</div>'


def tip_html(tip: str) -> str:
    """*Letters* to notice are marked, and [letters] that go away are crossed out."""
    html = escape(curly(tip))
    html = re.sub(r"\*(.+?)\*", r"<mark>\1</mark>", html)
    return re.sub(r"\[(.+?)\]", r"<s>\1</s>", html)


def word_html(entry: dict, drawing: str, norwegian: bool) -> str:
    word = curly(entry["word"])
    example = curly(entry["example"])
    shown = norwegian_form(word, example) if norwegian else word
    marked = whole_word(shown).sub(lambda match: f"<b>{match[0]}</b>", escape(example))
    tip = f'<p class="tip">{tip_html(entry["tip"])}</p>' if "tip" in entry else ""
    nynorsk = f' <small>nynorsk: <span lang="nn">{escape(entry["nn"])}</span></small>' if "nn" in entry else ""
    english = f'<p class="english">engelsk: <span lang="en">{escape(curly(entry["en"]))}</span></p>' if "en" in entry else ""
    read = f"Les «{word}» høyt" if norwegian else f"Read {word} aloud"
    return (
        f'<div class="word">{drawing}<h2>{word}{nynorsk}</h2>'
        f'<p class="meaning">{escape(curly(entry["meaning"]))}</p>{english}'
        f'<p class="example">{marked}</p>{tip}'
        f'<button data-say="{escape(f"{word}. {example}")}" aria-label="{read}">'
        f"{SPEAKER}</button></div>"
    )


def group_html(group: list, norwegian: bool = False) -> str:
    size = "three" if len(group) > 2 else "two"
    # The page splits this at the spaces, so "i dag" is held together by one that does not break.
    words = escape(" ".join(entry["word"].replace(" ", "\u00a0") for entry in group))
    has_drawings = any("drawing" in entry for entry in group)
    return (
        f'<section class="group {size}" data-words="{words}">'
        + "".join(
            word_html(entry, drawing_html(entry) if has_drawings else "", norwegian)
            for entry in group
        )
        + "</section>"
    )


def inline_html(text: str) -> str:
    html = escape(curly(text), quote=False)
    html = re.sub(r"\*\*(.+?)\*\*", r"<b>\1</b>", html)
    return re.sub(r"\[(.+?)\]\((.+?)\)", r'<a href="\2">\1</a>', html)


def credits_html(text: str) -> str:
    """The Markdown that CREDITS.md uses: headings, paragraphs and lists, each on one line."""
    out = []
    for block in text.strip().split("\n\n"):
        if block.startswith("- "):
            items = "\n".join(f"<li>{inline_html(line[2:])}</li>" for line in block.splitlines())
            out.append(f"<ul>\n{items}\n</ul>")
        elif block.startswith("#"):
            marks, heading = block.split(" ", 1)
            out.append(f"<h{len(marks)}>{inline_html(heading)}</h{len(marks)}>")
        else:
            out.append(f"<p>{inline_html(block)}</p>")
    return "\n".join(out)


def libraries_html(text: str) -> str:
    """The checker's libraries, as they are named at the top of LICENSES.txt."""
    listed = re.findall(r"^- (\S+) (\S+): (.+?)(?: (https?://\S+))?(?: \(changed here.*)?$", text.split("The model for typing")[0], re.MULTILINE)
    items = "\n".join(
        f'<li><a href="{escape(source or f"https://crates.io/crates/{name}")}">{name}</a> {version}, {escape(licence)}</li>'
        for name, version, licence, source in listed
    )
    return f"<details>\n<summary>All {len(listed)} libraries in the checker</summary>\n<ul>\n{items}\n</ul>\n</details>"


def build_credits() -> None:
    """The page looks like host.html, and takes its style from there."""
    style = re.search(r"<style>.*?</style>", (ROOT / "host.html").read_text(), re.DOTALL)[0]
    page = (ROOT / "credits.template.html").read_text()
    page = page.replace("{{style}}", style)
    page = page.replace("{{credits}}", credits_html((ROOT / "CREDITS.md").read_text()))
    # The licences have no ending to their names, so a web server would offer them as downloads.
    page = page.replace('href="LICENSE', 'href="https://github.com/mmichelli/penpal/blob/main/LICENSE')
    page = page.replace("{{libraries}}", libraries_html((ROOT / "write/LICENSES.txt").read_text()))
    (ROOT / "credits.html").write_text(page)


def fonts_in(page: str) -> str:
    for font in (ROOT / "fonts").glob("*.woff2"):
        page = page.replace(f"{{{{{font.stem}}}}}", base64.b64encode(font.read_bytes()).decode())
    return page


def build_norwegian(template: str) -> None:
    groups = [group["entries"] for group in json.loads((ROOT / "no/ord.json").read_text())]
    check_norwegian(groups)
    page = template
    for english, norwegian in json.loads((ROOT / "no/page.json").read_text()).items():
        if english not in page:
            raise SystemExit(f"no/page.json: template.html does not say {english!r} any more")
        page = page.replace(english, norwegian)
    # Penpal writes English only, so the way to the editor is not on this page.
    page = re.sub(r'<a class="write".*?</a>\n', "", page, flags=re.DOTALL)
    page = page.replace("</style>", (ROOT / "no/page.css").read_text() + "</style>")
    page = page.replace("{{groups}}", "\n".join(group_html(group, norwegian=True) for group in groups))
    (ROOT / "no/index.html").write_text(fonts_in(page))
    words = {entry["word"] for group in groups for entry in group}
    print(f"Norwegian: {len(groups)} groups, {len(words)} words")


def main() -> None:
    groups = json.loads((ROOT / "words.json").read_text())
    check(groups)
    template = (ROOT / "template.html").read_text()
    page = template.replace("{{groups}}", "\n".join(map(group_html, groups)))
    (ROOT / "index.html").write_text(fonts_in(page))
    build_norwegian(template)
    build_credits()
    words = {entry["word"] for group in groups for entry in group}
    print(f"{len(groups)} groups, {len(words)} words")


if __name__ == "__main__":
    main()

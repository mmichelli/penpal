#!/usr/bin/env python3
"""Check words.json and build index.html from it, and credits.html from CREDITS.md."""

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


def word_html(entry: dict, drawing: str) -> str:
    word = curly(entry["word"])
    example = curly(entry["example"])
    marked = whole_word(word).sub(lambda match: f"<b>{match[0]}</b>", escape(example))
    tip = f'<p class="tip">{tip_html(entry["tip"])}</p>' if "tip" in entry else ""
    return (
        f'<div class="word">{drawing}<h2>{word}</h2>'
        f'<p class="meaning">{escape(curly(entry["meaning"]))}</p>'
        f'<p class="example">{marked}</p>{tip}'
        f'<button data-say="{escape(f"{word}. {example}")}" aria-label="Read {word} aloud">'
        f"{SPEAKER}</button></div>"
    )


def group_html(group: list) -> str:
    size = "three" if len(group) > 2 else "two"
    words = escape(" ".join(entry["word"] for entry in group))
    has_drawings = any("drawing" in entry for entry in group)
    return (
        f'<section class="group {size}" data-words="{words}">'
        + "".join(
            word_html(entry, drawing_html(entry) if has_drawings else "")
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


def main() -> None:
    groups = json.loads((ROOT / "words.json").read_text())
    check(groups)
    template = (ROOT / "template.html").read_text()
    page = template.replace("{{groups}}", "\n".join(map(group_html, groups)))
    for font in (ROOT / "fonts").glob("*.woff2"):
        page = page.replace(f"{{{{{font.stem}}}}}", base64.b64encode(font.read_bytes()).decode())
    (ROOT / "index.html").write_text(page)
    build_credits()
    words = {entry["word"] for group in groups for entry in group}
    print(f"{len(groups)} groups, {len(words)} words")


if __name__ == "__main__":
    main()

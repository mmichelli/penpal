#!/usr/bin/env python3
"""Is the Norwegian page whole? Every word has its drawing and every drawing its word, all the page's own text is
Norwegian, and it says that it is.
  app/norsk.py         looks at ../no
  app/norsk.py break   the twins: one thing at a time is broken in a copy, and has to be noticed
"""

import json
import re
import shutil
import subprocess
import sys
import tempfile
from html.parser import HTMLParser
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
NEW = "Denne lista er ny, og ingen norsklærer har lest ordene eller sett på tegningene ennå."
SPOKEN = ("content", "placeholder", "aria-label", "title", "alt")


class Texts(HTMLParser):
    """What a page says by itself: its texts, and the ones in attributes. The words in #groups are left out."""

    def __init__(self, page: str):
        super().__init__()
        self.found, self.quiet, self.lang = [], False, None
        self.feed(re.sub(r'(<div id="groups">).*?(?=<p id="none")', r"\1</div>", page, flags=re.DOTALL))

    def handle_starttag(self, tag, attrs):
        self.quiet = tag in ("style", "script")
        attrs = dict(attrs)
        if tag == "html":
            self.lang = attrs.get("lang")
        if tag == "meta" and not (attrs.get("name") == "description" or attrs.get("property") in ("og:title", "og:description")):
            return
        self.found += [attrs[name] for name in SPOKEN if attrs.get(name)]

    def handle_endtag(self, tag):
        self.quiet = False

    def handle_data(self, text):
        if text.strip() and not self.quiet:
            self.found.append(text.strip())


def faults(root: Path) -> list:
    wrong = []
    used = set()
    for group in json.loads((root / "no/ord.json").read_text()):
        for entry in group["entries"]:
            used.add(entry.get("drawing"))
            if not entry.get("drawing") or not (root / entry["drawing"]).is_file():
                wrong.append(f"{entry['word']} has no drawing")
    wrong += [f"{file.name} is used by no word" for file in (root / "no/drawings").iterdir() if f"no/drawings/{file.name}" not in used]

    english = set(Texts((root / "template.html").read_text()).found)
    translated = " ".join(json.loads((root / "no/page.json").read_text()).values())
    pages = sorted((root / "no").rglob("*.html"))
    if not pages:
        wrong.append("there is no Norwegian page")
    for file in pages:
        name = file.relative_to(root)
        html = file.read_text()
        page = Texts(html)
        if page.lang != "nb":
            wrong.append(f"{name}: lang is {page.lang}")
        if NEW not in page.found:
            wrong.append(f"{name}: does not say that it is new and not read by a teacher")
        if "{{" in html:
            wrong.append(f"{name}: a place in the template is not filled in")
        for text in page.found:
            if text in english:
                wrong.append(f"{name}: still in English: {text}")
            elif text not in translated:
                wrong.append(f"{name}: not from no/page.json: {text}")
        for word in re.findall(r'aria-label="Read [^"]*"', html):
            wrong.append(f"{name}: still in English: {word}")
    for file in ("index.html", "write/index.html"):
        if re.search(r'href="(?:\.\./|/|https://penpal\.michelli\.no/)?no/', (root / file).read_text()):
            wrong.append(f"{file} links to no/, which waits for a teacher")

    # The published page is the one that build.py makes.
    before = (root / "no/index.html").read_bytes()
    built = subprocess.run([sys.executable, root / "build.py"], capture_output=True, text=True)
    if built.returncode:
        wrong.append(f"build.py stops: {built.stderr.strip()}")
    elif (root / "no/index.html").read_bytes() != before:
        wrong.append("no/index.html is not what build.py makes: run it again")
    return wrong


def copy_to(folder: str) -> Path:
    """Only a copy is built and broken, so nothing published is touched."""
    root = Path(folder) / "site"
    shutil.copytree(ROOT, root, ignore=shutil.ignore_patterns("app", ".git", "*.gz"))
    return root


def change(file: str, old: str, new: str):
    def broken(root: Path) -> None:
        text = (root / file).read_text()
        assert old in text, f"{file} does not say {old}"
        (root / file).write_text(text.replace(old, new, 1))

    return broken


def english_added(root: Path) -> None:
    change("template.html", "</header>", "<p>Hello there</p></header>")(root)
    subprocess.run([sys.executable, root / "build.py"], check=True, capture_output=True)


TWINS = {
    "a word without its drawing": (lambda root: (root / "no/drawings/hver.svg").unlink(), "hver has no drawing"),
    "a drawing without a word": (lambda root: shutil.copy(root / "no/drawings/hver.svg", root / "no/drawings/kvar.svg"), "kvar.svg is used by no word"),
    "a text left in English": (change("no/index.html", "Det ordet er ikke her ennå.", "That word isn’t here yet."), "still in English: That word isn’t here yet."),
    "a new English text in the template": (english_added, "still in English: Hello there"),
    "the wrong language": (change("no/index.html", 'lang="nb"', 'lang="en"'), "lang is en"),
    "the line about the teacher gone": (change("no/index.html", NEW, ""), "does not say that it is new"),
    "a link from the English page": (change("index.html", 'href="host.html"', 'href="no/"'), "index.html links to no/"),
}


def main() -> int:
    if sys.argv[1:] != ["break"]:
        with tempfile.TemporaryDirectory() as folder:
            wrong = faults(copy_to(folder))
        print("\n".join(f"FAIL {line}" for line in wrong) or "ok   the Norwegian page: drawings, language and text")
        return bool(wrong)
    failed = 0
    for name, (broken, expected) in TWINS.items():
        with tempfile.TemporaryDirectory() as folder:
            root = copy_to(folder)
            broken(root)
            noticed = any(expected in line for line in faults(root))
        print("ok   noticed:" if noticed else "FAIL not noticed:", name)
        failed |= not noticed
    return failed


if __name__ == "__main__":
    sys.exit(main())

#!/usr/bin/env python3
"""The names Penpal calls a mistake today: `pick.py <folder from fetch.py> <penpal-checker>` prints lines for src/names.txt.

Nothing is added by itself. Somebody reads the lines first; those that are not wanted go into refused.txt, and are not
suggested again."""
import glob, json, os, re, subprocess, sys, threading

HERE = os.path.dirname(os.path.abspath(__file__))
PEOPLE = ("women", "men", "both")
# What a firm is called in a register, and nobody writes.
FIRM = re.compile(r",? (Inc\.?|AG|ASA|AS|A/S|Ltd\.?|Limited|plc|PLC|LLC|GmbH|S\.A\.|SE|N\.V\.|Co\.|Corporation|Company|Motor Company|Group|Holdings?)$")
WRITTEN = re.compile(r"[A-Za-zÆØÅæøåéèöüä0-9&'.-]+( [A-Za-zÆØÅæøåéèöüä0-9&'.-]+)?")


def plain(label):
    label = label.replace("’", "'").strip()
    while FIRM.search(label):
        label = FIRM.sub("", label)
    good = WRITTEN.fullmatch(label) and any(c.isupper() for c in label) and sum(c.isalpha() for c in label) > 2 and not label.endswith(".")
    return label if good else None


def bare(name):
    return "".join(c for c in name.lower() if c.isalnum())


def lines(path):
    with open(path) as file:
        return [line.strip() for line in file if line.strip() and not line.startswith("#")]


def look(checker, names):
    """For each name, in the middle of a sentence: whether it is marked, and what is offered for it."""
    asked = "".join(f"{len(text.encode())}\n{text}" for n, name in enumerate(names) for text in [f"rules\n{n}\nI like {name} a lot."])
    # It ends when nobody asks any more, so what is asked is sent beside the reading, and the line stays open until the last answer.
    seen = {}
    with subprocess.Popen([checker, "/nowhere"], stdin=subprocess.PIPE, stdout=subprocess.PIPE) as asking:
        def send():
            asking.stdin.write(asked.encode())
            asking.stdin.flush()

        threading.Thread(target=send, daemon=True).start()
        while len(seen) < len(names) and (long := asking.stdout.readline()):
            what, _, body = asking.stdout.read(int(long)).decode().partition("\n")
            if what == "found":
                about, _, found = body.partition("\n")
                seen[names[int(about)]] = spelling(names[int(about)], found)
        asking.stdin.close()
    assert len(seen) == len(names), f"{len(names)} asked, {len(seen)} answered"
    return seen


def spelling(name, found):
    offers, marked = [], False
    for one in filter(None, found.split("\x1e")):
        start, end, kind, _, _, to = one.split("\x1f")
        if kind == "spelling" and int(start) < 7 + len(name) and int(end) > 7:
            marked = True
            offers += to.split("\x1d")
    return marked, offers


def one_letter_off(a, b):
    if a == b or abs(len(a) - len(b)) > 1:
        return a == b
    n = next((n for n, (x, y) in enumerate(zip(a, b)) if x != y), min(len(a), len(b)))
    return a[n + 1 :] == b[n + 1 :] or a[n:] == b[n + 1 :] or a[n + 1 :] == b[n:] or (a[n : n + 2] == b[n : n + 2][::-1] and a[n + 2 :] == b[n + 2 :])


def main(folder, checker):
    known = {bare(line.lstrip("?")) for path in (f"{HERE}/../src/names.txt", f"{HERE}/refused.txt") for line in lines(path)}
    names = {}
    for path in sorted(glob.glob(f"{folder}/*.json")):
        kind = os.path.basename(path)[:-5]
        with open(path) as file:
            for _, label in json.load(file):
                name = plain(label)
                if name and bare(name) not in known and not (kind in PEOPLE and " " in name):
                    names.setdefault(name, kind)
    marked = [name for name, (wrong, _) in look(checker, list(names)).items() if wrong]
    small = look(checker, [name.lower() for name in marked])
    last = None
    for name in sorted(marked, key=lambda name: (names[name] in PEOPLE, names[name], name)):
        wrong, offers = small[name.lower()]
        # A word as well, or a slip away from one: small letters may then mean that word.
        also = names[name] in PEOPLE or not wrong or any(to.islower() and one_letter_off(name.lower(), to) for to in offers)
        if names[name] != last:
            last = names[name]
            print(f"# {last}")
        print("?" * also + name)


main(*sys.argv[1:])

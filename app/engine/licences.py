"""Prints whose work is in the checker, with every licence once."""
import collections
import pathlib
import subprocess

HERE = pathlib.Path(__file__).parent
REGISTRIES = list(pathlib.Path.home().glob(".cargo/registry/src/*"))
NAMES = ("LICEN", "COPYING", "NOTICE")

tree = subprocess.run(
    ["cargo", "tree", "--offline", "--target", "wasm32-unknown-unknown", "-e", "normal", "--prefix", "none", "-f", "{p}|{l}|{r}"],
    capture_output=True, text=True, check=True, cwd=HERE, stdin=subprocess.DEVNULL,
).stdout
packages = sorted({line.replace(" (*)", "") for line in tree.splitlines() if "|" in line})
texts = collections.defaultdict(list)

print("Whose work is in the checker of this editor\n")
print("The checker is Erle's (https://github.com/mmichelli/erle, MIT). It is made from these packages.")
print("The source of each is on https://crates.io/crates/<name>, at the version named here.\n")
for package in packages:
    name, licence, source = package.split("|")
    name, version = name.split()[:2]
    if name == "engine":
        continue
    changed = " (changed here: see app/engine/get-parts.sh)" if (HERE / "parts" / name).is_dir() else ""
    print(f"- {name} {version[1:]}: {licence} {source}".rstrip() + changed)
    for registry in REGISTRIES:
        folder = registry / f"{name}-{version[1:]}"
        for file in sorted(folder.glob("*")) if folder.is_dir() else []:
            if file.is_file() and file.name.upper().startswith(NAMES):
                texts[file.read_text(errors="replace").strip()].append(name)

print("\n\nThe model for typing\n")
print((HERE / "MODEL.md").read_text())
print((HERE / "erle/crates/tidy/NOTICE.md").read_text())
print("\nErle\n\n" + (HERE / "erle/LICENSE").read_text())
for text, names in texts.items():
    print("\n" + "=" * 80 + "\n" + ", ".join(sorted(set(names))) + "\n\n" + text)

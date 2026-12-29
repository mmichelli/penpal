# The word finder and the editor

`index.html` finds words that are easy to mix up. `write/` is a place to write, with help for the words.
Both are written in [Blood](https://github.com/anomalyco/blood). `./build.sh` makes them in `out/`.

    ERLE=~/code/erle BLOOD=/path/to/blood ./build.sh

- `mix/` is the app: what it knows, what happens, how it looks. `text.blood` is the text and the marks in it,
  `editor.blood` what happens, `desk.blood` how it looks, `history.blood` what was changed and how it is taken back,
  `cause.blood` why a word is spelt otherwise, `paper.blood` the text on paper, and `finder.blood` the word finder.
- `checker/` is the short list of words that are easy to mix up. It works at once, and when nothing else can be had.
- `engine/` is the full checker: Erle's own (dictionary, rules and the small model for typing) for a browser.
  `get-erle.sh` takes Erle at one version, and `browser.patch` is the only change to it. `get-parts.sh` does the
  same with Harper, and `harper.patch` leaves out what is not used here, so that there is half as much to fetch.
- `site/` puts the pages together. `write.js` and `worker.js` are what Blood cannot reach by itself.

What is in `out/write/` goes on a server; the site has it in `write/`. `LICENSES.txt` there says whose work is in the checker. The full checker is fetched once, from the
same folder, and kept in the browser. Nothing else is fetched, and no text leaves the device. Opened as a file
(`file://`), a browser does not allow the full checker, and the page says so and uses the short list.

## What the editor promises

Tested on the real editor with Blood's `verify` (`blood test mix`, in `mix/promises_tests.blood`). Each has a
second test that breaks something on purpose, and that must be noticed.

| | Promise | Test | How |
|---|---|---|---|
| 1 | Nothing written is lost: after a pause, or when the page is closed, the device has what the page has. If there is no room it says so, and the text stays on the page. | `promise 1: …` | every state of a small model, and the editor follows it at each step |
| 2 | Nothing is changed unasked. | `promise 2: …` | random writing |
| 3 | An answer about an older text never marks the new one. | `promise 3: …` | every state, and the editor follows it |
| 4 | A mark always lies on the word it was made for, also with emoji, æøå and new lines. | `promise 4: …` | random writing |
| 5 | One Undo takes back one step. "Fix all" and "Replace all" are one step. | `promise 5: …` | random writing |
| 6 | "Fix all" takes only what is sure. A word that was left, or is somebody's own, is not marked again. | `promise 6: …` | random writing, against the same done word by word |
| 7 | A text that is left alone gets its marks, also when the full checker is gone. | `promise 7: …` | every state, for ever |
| 8 | Whatever is changed can be taken back from the history. Take all of it back, and the text is what it was. | `promise: …` in `mix/history_tests.blood` | random writing and fixing |

What belongs to the browser is tried in a real Chrome (`tests/`): its own undo and redo, a tab that closes in the middle
of writing, two tabs at once, two fingers on the text, that no text leaves the device, and that a letter never waits
for the checker.
`tests/speed.mjs` measures the checker itself, and fails if it gets much slower. `./test.sh` runs everything, and
`./test.sh quick` all but the engine's own tests.

## Whose work this is

The full checker is [Erle](https://github.com/mmichelli/erle) (MIT), with [Harper](https://github.com/Automattic/harper)
(Apache 2.0) for the dictionary and the rules, and [tract](https://github.com/sonos/tract) (MIT or Apache 2.0) to run
the model. The pages run on [blood-web](https://github.com/anomalyco/blood-web) (MIT).

## The app for Android

`android/build.sh` puts `write/` in an app, `out/penpal.apk`. It needs Android's own tools and a JDK, and takes a few seconds. What people see is the same page, so all of it is Blood. Blood can't make the classes that Android starts an app with yet, so there is a small door in Java:

- `Page.java` opens the editor, and saves, opens and prints for it.
- `Lent.java` is "Penpal" in the menu over marked text in other apps. The text is put right and goes back where it came from. It is kept apart from people's own texts.
- `worker.js` lets the page hand the checker its files.

The app asks for no permissions, not even the internet. So Android itself makes sure that no text leaves the phone. That also means links open in the phone's browser.

Without `KEY` it is signed with a key for trying out. An app for others needs a key of its own from the first day, because Android only takes a new version that is signed with the same key. Ours is kept outside the repo. For every new version, make `CODE` one higher, and mark the release as not the latest: the Windows page points at the latest.

## The app for Linux

`native/` is Penpal in a window of its own. There is no web page and no browser in it: Blood draws every letter, with [the window kit](https://github.com/anomalyco/blood/tree/main/pkg/ui) of the language. What the editor knows and decides is the same `mix/` as on the web page.

- `penpal` opens the editor. Texts are kept in `~/.local/share/penpal`. There is one window: a second start brings it to the front.
- `penpal letter.txt` opens a file, as Ctrl+O does. Ctrl+S writes it, and nothing else does: until then what is new is kept in Penpal. It is written into the same file, with its own line ends and rights. If another program changed it, Penpal asks first. Taking it off the list leaves the file where it is.
- `penpal fix` puts right what is sure in the same place, without a window. A notice shows which words, with "Undo", and "Look" when there is more to look at. Undo changes back only that part: what was written after it stays.
- `penpal lend` takes what is marked in another program, or all of the field where nothing is marked, and opens it. Ctrl+Enter puts it back where it came from, and Escape leaves it as it was. A whole text with bold, links or pictures is only copied, because we give back words alone. If the field has changed meanwhile, the text stays on the clipboard. What was on the clipboard comes back too. It needs Hyprland, `wl-copy` and `wl-paste`; elsewhere the text is left on the clipboard.

| File | What it does |
|---|---|
| `window/box.blood` | the text, the caret and undo |
| `window/rows.blood` | how the text falls into rows |
| `window/grid.blood` | every colour, size, icon and button, as in `docs/brand.md`; nothing else has its own |
| `window/look.blood` | the page: the words, the waves, the bar at the top |
| `window/side.blood` | the list at the right, with all that was found |
| `window/help.blood` | the help beside a word, and the cards with drawings and meanings |
| `window/panels.blood` | your texts, find and replace, the menu, how it looks, and the keys |
| `window/files.blood` | texts that are files: which, whether they are saved, and the panel with the folders |
| `window/disk.blood` | reads folders and files, and writes them |
| `window/desk.blood` | obeys the editor in `mix/` |
| `window/main.blood` | the window, the files and the checker |
| `window/lend.blood` | takes a text from another program and puts it back |
| `window/fix.blood` | puts right what is sure without a window, and says so in a notice |
| `make/make.blood` | builds it all, into `out/penpal`, and on Windows into `out/penpal-windows` |

**All of `native/` is Blood, and `blood test make` fails if anything else gets in.** Two things it uses are not: the checker, which is Rust as on the web page and runs as a program beside the window, and what is under the window kit, where Blood itself talks to Linux in C and to the graphics card through [wgpu-native](https://github.com/gfx-rs/wgpu-native).

`blood run make.main` builds it, with `KIT`, `WGPU` and `MODEL` set: see the top of `make/make.blood`. The tests of the window run in the workspace that this makes: `cd out/native; blood test window`.

**Windows.** The same program is built, tested and tried on a Windows machine at GitHub (`.github/workflows/windows.yml`), each time something in it changes. `.github/windows/try.ps1` writes in it, takes what it suggests, opens a file and saves it, and takes pictures. What comes out is under the run, as `Penpal-for-Windows`: a folder with `Penpal.exe` in it, and nothing to install. Texts are kept in `%LOCALAPPDATA%\Penpal`. It is not signed, so Windows can warn the first time. `penpal lend` and `penpal fix`, for texts in other programs, are only on Linux.

**For other people's Linux.** `.github/workflows/linux.yml` builds it on Ubuntu 22.04, so that it opens there and on everything newer, and `linux/pack.sh` packs it: `Penpal.deb`, and a folder with `install.sh` for the rest. `.github/linux/try.sh` installs it on three systems with nothing on them, writes in it and takes pictures. In GNOME `linux/penpal` starts it as an X11 program, because the window kit draws no bar at the top of a window by itself.

Not there yet: screen readers (the window kit has them only on Mac), older versions of a text, reading aloud and printing. The web page has them all.

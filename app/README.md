# The word finder and the editor

`index.html` finds words that are easy to mix up. `write/` is a place to write, with help for the words.
Both are written in [Blood](https://github.com/anomalyco/blood). `./build.sh` makes them in `out/`.

    ERLE=~/code/erle BLOOD=/path/to/blood ./build.sh

- `finding/` is the word finder: what it knows, what happens, how it looks. `finder/` is the same as a small
  program for the browser.
- `site/` puts the pages together: the word finder, and the editor with Penpal's words, drawings, manifest and icons.
- `penpal-editor/` is the editor. It is not kept here: see below.

## Where the editor lives

The editor has a repository of its own, [penpal-editor](https://github.com/mmichelli/penpal-editor), so that other
apps can use it too. Penpal takes it at one fixed version: the line `rev=` in `get-editor.sh`. `./build.sh` fetches
that version into `penpal-editor/`, which is kept out of Git. The brain (`mix/`), the short list (`checker/`), the full
checker (`engine/`), other words (`others/`), the page (`page/`), the window (`window/`, `make/`) and the tests
(`tests/`) are there, with a README that says what each is.

A newer editor:

1. Write its version in `get-editor.sh`: `rev=`.
2. `./build.sh`, then `./same-as-live.sh`. It says which published files the new editor changes, by name. With the
   same editor it says `byte for byte`. `./same-as-live.sh break` is its twin: a changed letter has to be noticed.
3. `./test.sh`.

A change to the editor itself is made in its own repository, with its tests, and comes here as a new version.

What is in `out/write/` goes on a server; the site has it in `write/`. `LICENSES.txt` there says whose work is in the checker. The full checker is fetched once, from the
same folder, and kept in the browser. Nothing else is fetched, and no text leaves the device. Opened as a file
(`file://`), a browser does not allow the full checker, and the page says so and uses the short list.

## What the editor promises

They are the editor's promises, and are tested in the editor's repository, at the version Penpal takes:
`penpal-editor/spec/promises.md` has each with its test, and a second test that breaks something on purpose and must
be noticed. In short: nothing written is lost; nothing is changed unasked; a mark lies on its word, and an answer about
an older text never marks the new one; one Undo is one step, and whatever was changed can be taken back; a letter never
waits for the checker; no text leaves the device.

`./test.sh` runs the editor's tests from here: the brain (`blood test mix`), the word finder (`blood test finding`),
the engine, a real Chrome on the page as it is published in `../write`, and speed last and alone. `./test.sh quick` is
all but the engine's own tests.

The Norwegian word finder, `../no/index.html`, is made by `../build.py`: see `../no/README.md`. `norsk.py` and `norsk.mjs`
test it, and `./test.sh` runs them.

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

`penpal-editor/window/` is Penpal in a window of its own. There is no web page and no browser in it: Blood draws every letter, with [the window kit](https://github.com/anomalyco/blood/tree/main/pkg/ui) of the language. What the editor knows and decides is the same `mix/` as on the web page.

- `penpal` opens the editor. Texts are kept in `~/.local/share/penpal`. There is one window: a second start brings it to the front.
- `penpal letter.txt` opens a file, as Ctrl+O does. Ctrl+S writes it, and nothing else does: until then what is new is kept in Penpal. It is written into the same file, with its own line ends and rights. If another program changed it, Penpal asks first. Taking it off the list leaves the file where it is.
- `penpal fix` puts right what is sure in the same place, without a window. A notice shows which words, with "Undo", and "Look" when there is more to look at. Undo changes back only that part: what was written after it stays.
- `penpal lend` takes what is marked in another program, or all of the field where nothing is marked, and opens it. Ctrl+Enter puts it back where it came from, and Escape leaves it as it was. A whole text with bold, links or pictures is only copied, because we give back words alone. If the field has changed meanwhile, the text stays on the clipboard. What was on the clipboard comes back too. It needs Hyprland, `wl-copy` and `wl-paste`; elsewhere the text is left on the clipboard.

The editor's README and `spec/module.md` say what each file of the window does.

**All of the window is Blood, and the editor's `blood test make` fails if anything else gets in.** Two things it uses are not: the checker, which is Rust as on the web page and runs as a program beside the window, and what is under the window kit, where Blood itself talks to Linux in C and to the graphics card through [wgpu-native](https://github.com/gfx-rs/wgpu-native).

`./window.sh` builds it, with `KIT`, `WGPU` and `MODEL` set: see the top of `penpal-editor/make/make.blood`. It puts Penpal's words, drawings and icons in. The tests of the window run in the workspace that this makes: `cd penpal-editor/out/native; blood test window`.

**Windows.** The same program is built, tested and tried on a Windows machine at GitHub (`.github/workflows/windows.yml`), each time something in it changes. `.github/windows/try.ps1` writes in it, takes what it suggests, opens a file and saves it, and takes pictures. What comes out is under the run, as `Penpal-for-Windows`: a folder with `Penpal.exe` in it, and nothing to install. Texts are kept in `%LOCALAPPDATA%\Penpal`. It is not signed, so Windows can warn the first time. `penpal lend` and `penpal fix`, for texts in other programs, are only on Linux.

**For other people's Linux.** `.github/workflows/linux.yml` builds it on Ubuntu 22.04, so that it opens there and on everything newer, and `linux/pack.sh` packs it: `Penpal.deb`, and a folder with `install.sh` for the rest. `.github/linux/try.sh` installs it on three systems with nothing on them, writes in it and takes pictures. In GNOME `linux/penpal` starts it as an X11 program, because the window kit draws no bar at the top of a window by itself.

Not there yet: screen readers (the window kit has them only on Mac), older versions of a text, reading aloud and printing. The web page has them all.

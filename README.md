<p align="center"><img src="brand/lockup.svg" width="330" alt="Penpal"></p>

# Words that are easy to mix up

To, two or too? There, their or they're?

Drawings, short meanings and example sentences for 453 English words that look or sound alike. Made with people with dyslexia in mind, and free for anyone to use.

| <img src="drawings/dairy.svg" width="84" alt=""> | <img src="drawings/diary.svg" width="84" alt=""> |
|---|---|
| **dairy** | **diary** |
| milk, cheese and butter | a book for your dates |
| I can't eat **dairy**. | I wrote it in my **diary**. |

## Use it

- **Write with it:** [the editor](https://penpal.michelli.no/write/) marks words that may be wrong or mixed up, shows the drawings to choose from, and says why in a few words: *Double the n before -ing*. See [below](#the-editor).
- **On Windows:** [the editor as a program](https://penpal.michelli.no/windows.html), which works without internet.
- **On Android:** [the editor as an app](https://penpal.michelli.no/android.html), which has no access to the internet.
- **On Linux:** [the editor as a program](https://penpal.michelli.no/linux.html), which works without internet.
- **Host it yourself:** [how a school can put it on its own server](https://penpal.michelli.no/host.html).
- **Read it:** open `index.html` in a browser. Find a word, hear it read aloud, or print the page.
- **Use the drawings:** each is an SVG in `drawings/`, named after its word (`its-short.svg` is "it's"). They take the colour of the text around them when placed inline.
- **Use the words:** they are all in `words.json`.

```json
{
  "word": "dairy",
  "meaning": "milk, cheese and butter",
  "example": "I can’t eat dairy.",
  "drawing": "drawings/dairy.svg"
}
```

Some words also have a `tip` for remembering them, that shows more than it tells: `*letters*` to notice are marked, as in `h*ear*`, and `[letters]` that go away are crossed out, as in `we [a]re → we're`. Words like "of" can't be drawn, so their drawing shows the example instead: a cup of tea.

## The editor

A calm place to write, in the browser, on a phone or a computer. There is no account, and your text stays on your device.

| | |
|---|---|
| **Finds** | misspellings, words that are mixed up, grammar, commas and full stops |
| **Asks "Which one?"** | when two words could be meant, with their drawings side by side |
| **Says why** | "Two letters swapped", with those letters lit in the right word |
| **Fix** | one word at a time, or all that are sure at once |
| **Passive** | dots under "was broken". Say who did it, and "The window was broken" becomes "John broke the window" |
| **Other words** | for "big": large, huge or massive, sorted by what is meant |
| **Change history** | every change, and each can be taken back |
| **Made to read easily** | text size, space between lines, light or dark. On a phone, two fingers change the size |
| **Without internet** | works after the first visit, and can be installed as an app |

It only marks and suggests. Nothing is changed until you ask for it.

It is in `write/`, made from `app/`. [How it is made](app/README.md). The editor itself has a repository of its own, [penpal-editor](https://github.com/mmichelli/penpal-editor), so that other apps can use it: Penpal takes it at one fixed version, written in `app/get-editor.sh`. It is going to be called Penpal: [the brand guide](docs/brand.md) says who it is for, how it sounds and how it looks.

## Add a word

1. Add it to `words.json`, beside the words it is mixed up with. A word can be in several groups, written the same way in each.
2. Draw it as `drawings/<word>.svg`. If the word can't be drawn, draw its example.
3. Run `python3 build.py`. It checks the list and builds `index.html`. It needs nothing installed.

**Meanings:** a few plain, common words, without the word itself.

**Examples:** one short sentence where only that word fits.

**Drawings:** 52 by 52, lines 2 wide with round ends, one clear thing. If a good icon exists in Tabler, start from that. The words in a group should look clearly different from each other.

If a drawing is unclear to you, please say so. That is the most useful thing you can tell us.

## Where the words come from

- **What people really mix up:** Jennifer Pedler and Roger Mitton counted 833 real-word mistakes in texts written mostly by people with dyslexia, in [A Large List of Confusion Sets for Spellchecking Assessed Against a Corpus of Real-word Errors](https://aclanthology.org/L10-1077/) (2010). The pairs they saw most are near the top of the list.
Only 14% of the pairs they found sound the same. Most are close words, such as form and from.
- **Close words:** real swaps in the [Birkbeck spelling error corpus](https://titan.dcs.bbk.ac.uk/~ROGER/corpora.html), such as left and felt, or last and lost. Some common ones were added by hand.
- **What schools teach:** the homophones in [English Appendix 1: Spelling](https://www.gov.uk/government/publications/national-curriculum-in-england-english-programmes-of-study), from England's national curriculum.
- **What Norwegian pupils mix up:** counted in [CORYL](http://www.uib.no/en/rg/test/90615/corpus-research), English texts by Norwegian pupils in years 7, 10 and 11, collected at the University of Bergen ([CC BY](https://creativecommons.org/licenses/by/4.0/)). At the top: to for too, whit for with, her for here, sad for said. Some pairs that only sound alike to a Norwegian ear, such as wine and vine, were added by hand. The school site [NDLA](https://ndla.no/r/engelsk-1/pronunciation/a01e17621e) describes some of these sounds. Asked for by a teacher of English in Norway.

The meanings and examples were made for this list.

## Privacy

The page collects nothing: no cookies, no counting of visitors, and nothing is fetched from other companies. What you type in the search box stays in your browser, and words are read aloud only by a voice on your own device. The website is on GitHub Pages, and [GitHub logs visitors’ IP addresses](https://docs.github.com/en/pages/getting-started-with-github-pages/what-is-github-pages#data-collection). To avoid that, save `index.html` and open it from your own computer or server: it is the whole page in one file.

The editor works the same way. Your texts are kept only in your own browser, on your own device, and the checker runs there too. It is fetched once, from the same site (45 MB). Clearing the browser's data deletes your texts, so save the ones you want to keep as files. On a shared computer, *Delete everything on this device* is under *Your texts*.

## Licence

Penpal is made from other people's work as well as our own: [the credits](CREDITS.md) name them all. The licences are in full in `write/LICENSES.txt`.

The words, meanings, examples, page and the other drawings are [CC0](LICENSE): no rights reserved. Use them for anything, without asking.

252 of the 453 drawings are, or contain, icons from [Tabler Icons](https://tabler.io/icons) by Paweł Kuna. They are just as free to use, change and sell, under the [MIT licence](LICENSE-TABLER), as long as you keep its text with them:

accept, advise, affect, allowed, aloud, altar, alter, and, any, are, ate, back, bad, bake, ball, bawl, be, bed, been, beg, best, bit, blew, bought, brought, bury, but, butt, by, calm, came, can, cane, cent, cereal, certain, chance, change, cheap, choose, chose, cloths, collage, come, complement, cot, country, custom, dad, dairy, desert, devise, dig, diner, draft, draught, excited, exited, eyes, fall, far, farm, father, fell, felt, fill, find, fine, for, fur, further, god, good, grate, groan, guessed, guest, have, he, heal, heard, heart, hes-short, hi, high, his, hole, hoping, horse, hot, hour, hours, house, how, hurt, in, inn, isle, its, its-short, knew, know, knows, last, laying, led, left, life, lift, lightening, lightning, lock, lunch, lying, made, maid, main, many, massage, may, meat, meddle, meet, missed, mist, mourning, new, next, night, not, noting, now, of, off, on, or, ore, ours, own, pan, patience, patients, personal, picture, plan, poor, price, principal, principle, prize, profit, put, quit, quite, raise, ran, read, reign, reserve, reverse, rise, rode, root, run, sacred, sad, safe, said, sale, same, sat, save, saw, scared, scent, seat, seek, sell, serial, ship, shop, sight, sleep, slip, so, some, sow, stake, stars, steal, sum, suppose, supposed, sure, tale, tank, the, them, then, theyre-short, thin, thing, think, though, three, threw, too, tow, trail, tree, tried, under, use, vein, very, vet, vine, walk, wall, wander, want, warm, wary, weather, week, weigh, went, were, were-short, west, wet, when, whether, while, whole, whos-short, whose, will, wine, woke, woman, women, won, wonder, wont-short, word, work, world, would, yet, your, youre-short.

The page's letters are [Inter](https://github.com/rsms/inter) and [Space Grotesk](https://github.com/floriankarsten/space-grotesk), under the [SIL Open Font License](LICENSE-FONTS).

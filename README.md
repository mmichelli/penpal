# Words that are easy to mix up

To, two or too? There, their or they're?

Drawings, short meanings and example sentences for 376 English words that look or sound alike. Made with people with dyslexia in mind, and free for anyone to use.

| <img src="drawings/dairy.svg" width="84" alt=""> | <img src="drawings/diary.svg" width="84" alt=""> |
|---|---|
| **dairy** | **diary** |
| milk, cheese and butter | a book for your dates |
| I can't eat **dairy**. | I wrote it in my **diary**. |

## Use it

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

The meanings and examples were made for this list.

## Licence

The words, meanings, examples, page and the other drawings are [CC0](LICENSE): no rights reserved. Use them for anything, without asking.

205 of the 376 drawings are, or contain, icons from [Tabler Icons](https://tabler.io/icons) by Paweł Kuna. They are just as free to use, change and sell, under the [MIT licence](LICENSE-TABLER), as long as you keep its text with them:

accept, advise, affect, allowed, aloud, altar, alter, and, any, are, ate, bad, ball, bawl, be, bed, been, beg, best, bit, blew, bought, brought, bury, but, by, came, can, cane, cent, cereal, certain, chance, change, choose, chose, cloths, collage, come, complement, cot, country, custom, dad, dairy, desert, devise, dig, diner, draft, draught, fall, far, farm, father, fell, felt, fill, for, fur, further, grate, groan, guessed, guest, heal, heard, heart, hes-short, hi, high, his, hole, hoping, horse, hot, hour, house, how, hurt, isle, its, its-short, knew, know, knows, last, led, left, life, lift, lightening, lightning, lunch, made, maid, main, many, massage, may, meat, meddle, meet, missed, mist, mourning, new, next, night, not, now, of, off, on, own, pan, patience, patients, personal, picture, plan, poor, principal, principle, profit, put, quit, quite, ran, read, reign, reserve, reverse, rode, root, run, safe, sale, same, sat, save, saw, scent, sell, serial, ship, shop, sight, sleep, slip, so, some, sow, stake, stars, steal, sum, tale, them, then, theyre-short, thing, think, though, three, threw, too, tow, trail, tree, tried, under, vein, very, walk, wall, wander, want, wary, weather, week, weigh, went, were, were-short, wet, when, whether, while, whole, whos-short, whose, will, woke, woman, women, won, wonder, wont-short, word, work, world, would, your, youre-short.

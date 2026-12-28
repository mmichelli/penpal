# Words that are easy to mix up

To, two or too? There, their or they're?

Drawings, short meanings and example sentences for 279 English words that look or sound alike. Made with dyslexic readers and writers in mind, and free for anyone to use.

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

Some words also have a `tip` for remembering them. Words like "of" can't be drawn, so their drawing shows the example instead: a cup of tea.

## Add a word

1. Add it to `words.json`, beside the words it is mixed up with.
2. Draw it as `drawings/<word>.svg`. If the word can't be drawn, draw its example.
3. Run `python3 build.py`. It checks the list and builds `index.html`. It needs nothing installed.

**Meanings:** a few plain, common words, without the word itself.

**Examples:** one short sentence where only that word fits.

**Drawings:** 52 by 52, lines 2 wide with round ends, one clear thing. If a good icon exists in Tabler, start from that. The words in a group should look clearly different from each other.

If a drawing is unclear to you, please say so. That is the most useful thing you can tell us.

## Where the words come from

- **What people really mix up:** Jennifer Pedler and Roger Mitton counted 833 real-word mistakes in texts written mostly by dyslexic people, in [A Large List of Confusion Sets for Spellchecking Assessed Against a Corpus of Real-word Errors](https://aclanthology.org/L10-1077/) (2010). The pairs they saw most are near the top of the list.
- **What schools teach:** the homophones in [English Appendix 1: Spelling](https://www.gov.uk/government/publications/national-curriculum-in-england-english-programmes-of-study), from England's national curriculum.

The meanings and examples were made for this list.

## Licence

The words, meanings, examples, page and the other drawings are [CC0](LICENSE): no rights reserved. Use them for anything, without asking.

134 of the 279 drawings are, or contain, icons from [Tabler Icons](https://tabler.io/icons) by Paweł Kuna. They are just as free to use, change and sell, under the [MIT licence](LICENSE-TABLER), as long as you keep its text with them:

accept, advise, affect, allowed, aloud, altar, alter, are, ate, ball, bawl, be, been, blew, bury, by, cent, cereal, choose, chose, cloths, collage, complement, cot, country, custom, dairy, desert, devise, diner, draft, draught, fall, father, fell, for, further, grate, groan, guessed, guest, heal, heard, hes-short, hi, high, his, hole, hoping, hour, how, isle, its, its-short, knew, know, knows, led, lightening, lightning, lunch, made, maid, main, massage, meat, meddle, meet, missed, mist, mourning, new, night, not, now, of, off, patience, patients, personal, poor, principal, principle, profit, quit, quite, read, reign, reserve, reverse, rode, root, sale, saw, scent, sell, serial, sight, so, some, sow, stake, steal, sum, tale, then, theyre-short, thing, think, though, threw, too, tow, trail, vein, wander, want, wary, weather, week, weigh, went, were, were-short, whether, whole, whos-short, whose, won, wonder, wont-short, would, your, youre-short.

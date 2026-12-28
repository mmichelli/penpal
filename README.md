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
- **Use the drawings:** each is an SVG in `drawings/`, named after its word. They take the colour of the text around them when placed inline.
- **Use the words:** they are all in `words.json`.

```json
{
  "word": "dairy",
  "meaning": "milk, cheese and butter",
  "example": "I can’t eat dairy.",
  "drawing": "drawings/dairy.svg"
}
```

Some words also have a `tip` for remembering them. Others have no `drawing`, because no picture would be clear.

## Add a word

1. Add it to `words.json`, beside the words it is mixed up with.
2. If a picture would help, draw it as `drawings/<word>.svg`.
3. Run `python3 build.py`. It checks the list and builds `index.html`. It needs nothing installed.

**Meanings:** a few plain, common words, without the word itself.

**Examples:** one short sentence where only that word fits.

**Drawings:** 52 by 52, lines 2 wide with round ends, one clear thing, no letters. If a good icon exists in Tabler, start from that. The words in a group should look clearly different from each other.

If a drawing is unclear to you, please say so. That is the most useful thing you can tell us.

## Where the words come from

- **What people really mix up:** Jennifer Pedler and Roger Mitton counted 833 real-word mistakes in texts written mostly by dyslexic people, in [A Large List of Confusion Sets for Spellchecking Assessed Against a Corpus of Real-word Errors](https://aclanthology.org/L10-1077/) (2010). The pairs they saw most are near the top of the list.
- **What schools teach:** the homophones in [English Appendix 1: Spelling](https://www.gov.uk/government/publications/national-curriculum-in-england-english-programmes-of-study), from England's national curriculum.

The meanings and examples were made for this list.

## Licence

The words, meanings, examples, page and most of the drawings are [CC0](LICENSE): no rights reserved. Use them for anything, without asking.

77 of the 205 drawings are, or contain, icons from [Tabler Icons](https://tabler.io/icons) by Paweł Kuna. They are just as free to use, change and sell, under the [MIT licence](LICENSE-TABLER), as long as you keep its text with them:

advise, allowed, aloud, altar, alter, ate, ball, bawl, blew, bury, cereal, choose, cloths, collage, complement, cot, country, dairy, desert, diner, draft, draught, fall, father, for, grate, guessed, guest, heal, hi, high, hole, hoping, hour, isle, knows, led, lightning, lunch, maid, meat, meet, missed, mourning, new, night, off, patience, patients, principal, profit, reign, reserve, reverse, rode, root, sale, scent, sell, serial, sight, steal, sum, tale, think, threw, too, tow, trail, wander, want, weather, week, weigh, whole, won, wonder.

# Words that are easy to mix up

To, two or too? There, their or they're?

Drawings, short meanings and example sentences for 114 English words that look or sound alike. Made with dyslexic readers and writers in mind, and free for anyone to use.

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

Some words also have a `tip` for remembering them. A few have no `drawing`, because no picture would be clear.

## Add a word

1. Add it to `words.json`, beside the words it is mixed up with.
2. If a picture would help, draw it as `drawings/<word>.svg`.
3. Run `python3 build.py`. It checks the list and builds `index.html`. It needs nothing installed.

**Meanings:** a few plain, common words, without the word itself.

**Examples:** one short sentence where only that word fits.

**Drawings:** 52 by 52, lines 2 wide with round ends, one clear thing, no letters. The words in a group should look clearly different from each other.

If a drawing is unclear to you, please say so. That is the most useful thing you can tell us.

## Licence

[CC0 1.0](LICENSE): no rights reserved. Use the words, drawings and code for anything, also commercially. You don't have to ask or say where they came from.

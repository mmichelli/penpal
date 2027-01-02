# The Norwegian words

`no/index.html` is the word finder in Norwegian bokmål: 115 groups, 231 words. `python3 build.py` makes it from the same
`template.html` as the English page, so it looks and works the same.

**No Norwegian teacher has read the words or seen the drawings yet.** The page says so, and no other page links to it until
one has.

- `ord.json`: the words. The same form as `words.json`, with the English meaning (`en`), the nynorsk form where it is
  another (`nn`), and for each group what `kind` of mix-up it is. No `nn` does not mean that nynorsk is the same.
- `drawings/`: the drawings made for these words. The other words use a drawing in `../drawings/`.
- `page.json`: what each English text in the template is in Norwegian. A new text in the template needs a line here.
- `page.css`: the little that is only on this page.

The heading has no æ, ø or å, because its typeface (Space Grotesk, as it is cut down for this site) does not have them.

`app/norsk.py` checks the page, and `app/norsk.py break` breaks one thing at a time to see that it is noticed.
`node app/norsk.mjs` tries it in Chrome.

## Licence

70 of the 194 drawings here are, or contain, icons from [Tabler Icons](https://tabler.io/icons) by Paweł Kuna, under the
[MIT licence](../LICENSE-TABLER), which is also at the top of the page itself:

ananas-ringer, biler, blid, både, da, de, deg, dem, det, en, engang, ettersom, for, fordi, gjerne, gul, gått, hans, henne, hjem, hund, hver, hvis, hvite, i-går, i-morgen, i-stedet-for, ifølge, inn, inne, istedenfor, jeg, kjære, lenger, lette, lite, lokke, love, lære, løpende, løpene, man, mat, meg, måte, måtte, nede, når, og-så, opp, oppe, ovenfor, over-alt, på, sann, sin, skjenne, skjønn, små, syke-pleier, synes, takk, tenker, tror, tunfisk-biter, ut, ute, vår, væske, å.

The words, meanings, examples and the other drawings are [CC0](../LICENSE).

# Credits

Penpal is made from other people's work as well as our own. Thank you to all of them.

## Research on spelling

- **Roger Mitton: the Birkbeck spelling error corpus.** The collection was assembled, put into computer-readable form, and documented by Roger Mitton as part of his PhD project at Birkbeck College, University of London, 1984-86. Penpal's model learnt from it how people really misspell. The list itself is not in Penpal. [His corpora](https://titan.dcs.bbk.ac.uk/~ROGER/corpora.html)
- **Jennifer Pedler and Roger Mitton: which real words people mix up.** They counted them in texts written mostly by people with dyslexia, and that helped us choose the words. [A Large List of Confusion Sets for Spellchecking Assessed Against a Corpus of Real-word Errors](https://aclanthology.org/L10-1077/) (2010)
- **CORYL, University of Bergen.** English texts by Norwegian pupils. They showed us what Norwegian pupils mix up, and the model learnt from some of them. No pupil's text is in Penpal. [CORYL](http://www.uib.no/en/rg/test/90615/corpus-research), CC BY 4.0
- **David Holbrook's pupils.** Their writing, made readable for computers by Roger Mitton, was only used to measure how well Penpal does.

## The words and drawings

- **Tabler Icons**, by Paweł Kuna. 252 of the 453 drawings are, or contain, one of these icons. [Tabler Icons](https://tabler.io/icons), [MIT](LICENSE-TABLER)
- **England's national curriculum.** The homophones that schools teach. [English Appendix 1: Spelling](https://www.gov.uk/government/publications/national-curriculum-in-england-english-programmes-of-study)
- **NDLA**, the Norwegian school site, on sounds that are hard for Norwegians. [NDLA](https://ndla.no/r/engelsk-1/pronunciation/a01e17621e)
- **A teacher of English in Norway**, who asked for the pairs that pupils there mix up.

The other drawings, the meanings and the examples were made for Penpal. They are [CC0](LICENSE): use them for anything, without asking.

## Other words for a word

- **Open English WordNet 2026**, by the Open English WordNet team. Shortened, put in another order and spelled as in Britain. [Open English WordNet](https://github.com/globalwordnet/english-wordnet), CC BY 4.0
- **WordNet 3.1**, Princeton University, which it is derived from. [WordNet](https://wordnet.princeton.edu/), WordNet licence
- **Harper's thesaurus.** [Harper](https://github.com/Automattic/harper), Apache 2.0
- **Two language models** helped to sort them: Claude Haiku for the 1,500 most used words, and [bge-m3](https://huggingface.co/BAAI/bge-m3) (MIT) for the rest.

## Names of people, shops and things

- **Wikidata**, for which names are well known. [Wikidata](https://www.wikidata.org/), CC0

## The checker

- **Harper**, by Automattic and its contributors: the dictionary and the grammar rules. We changed it, mostly by leaving out what is not used here. [Harper](https://github.com/Automattic/harper), Apache 2.0
- **Erle**, our own writing helper, which the checker comes from. [Erle](https://github.com/mmichelli/erle), MIT
- **tract**, by Sonos: runs the model on your own device. [tract](https://github.com/sonos/tract), MIT or Apache 2.0

## The model that finds the right word

It is our own, and it runs on your own device. It started from, or learnt from:

- **Ettin**, by Johns Hopkins University: the model it started from. [Ettin](https://huggingface.co/jhu-clsp/ettin-encoder-68m), MIT
- **C4_200M**, by Google: sentences with mistakes put into them. [C4_200M](https://github.com/google-research-datasets/C4_200M-synthetic-dataset-for-grammatical-error-correction), CC BY 4.0
- **Tatoeba**, by its many contributors: everyday sentences. [Tatoeba](https://tatoeba.org), CC BY 2.0 FR
- **OpenAssistant Conversations.** [OASST1](https://huggingface.co/datasets/OpenAssistant/oasst1), Apache 2.0
- **The CMU Pronouncing Dictionary**, Carnegie Mellon University: which words sound alike. [CMUdict](https://github.com/cmusphinx/cmudict), BSD
- **A list of typos, misspellings and homophones**, shared by guychuk. It states no licence, and the list itself is not in Penpal. [The list](https://huggingface.co/datasets/guychuk/typos-misspellings-homophones-dataset)
- **Everyday messages with mistakes in them**, written for this by the language model Gemma on our own computer.

The Birkbeck corpus, CORYL and Harper's dictionary, named above, were used for it too.

## The pages and the apps

- **Blood**, the language Penpal is written in, and **blood-web**, which its pages run on. By Anomaly. [Blood](https://github.com/anomalyco/blood), [blood-web](https://github.com/anomalyco/blood-web), MIT
- **Inter**, by Rasmus Andersson, and **Space Grotesk**, by Florian Karsten: the letters. [Inter](https://github.com/rsms/inter), [Space Grotesk](https://github.com/floriankarsten/space-grotesk), [SIL Open Font License](LICENSE-FONTS)
- **wgpu**, by the gfx-rs developers: draws the window of the app for Linux. [wgpu](https://github.com/gfx-rs/wgpu), MIT or Apache 2.0

## Every library, and every licence in full

The checker is built from many small libraries. All of them are named in [write/LICENSES.txt](write/LICENSES.txt), with their licences in full. The apps carry the same file.

If your work is here and something is wrong or missing, please [tell us](https://github.com/mmichelli/penpal/issues).

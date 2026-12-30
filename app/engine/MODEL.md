# The model in this editor

The editor does not use `erle-typing-1`, which is described below, but the one after it, `erle-typing-2`
(December 2026). It is Erle's own too, and it is made from:

- **Ettin** (`jhu-clsp/ettin-encoder-68m`), the encoder it starts from. MIT License.
- **C4_200M**, Google's sentences with mistakes put into them
  (https://github.com/google-research-datasets/C4_200M-synthetic-dataset-for-grammatical-error-correction),
  CC BY 4.0, as shared at `liweili/c4_200m`.
- **Tatoeba** (https://tatoeba.org), English sentences, CC BY 2.0 FR, and **OpenAssistant Conversations**
  (`OpenAssistant/oasst1`), the English ones, Apache License 2.0. Slips were put into them by a script.
- **Everyday messages with mistakes in them**, written for this by Gemma (`gemma4:e4b`) on our own computer.
- **The Birkbeck spelling error corpus** (https://titan.dcs.bbk.ac.uk/~ROGER/corpora.html): misspellings people
  really made. The collection was assembled, put into computer-readable form, and documented by Roger Mitton as part
  of his PhD project at Birkbeck College, University of London, 1984-86. He is happy for it to be used to make
  software that helps people with their spelling. The list itself is not in the model's files.
- **A list of typos, misspellings and homophones** (`guychuk/typos-misspellings-homophones-dataset`). It
  states no licence. The list itself is not in the model's files.
- **CORYL**, English texts by Norwegian pupils, collected at the University of Bergen
  (http://www.uib.no/en/rg/test/90615/corpus-research), CC BY 4.0: which words they wrote for which, and
  the sentences of some of the pupils. Other pupils were kept apart to measure with. No pupil's text is in
  the model's files.
- **The CMU Pronouncing Dictionary** (https://github.com/cmusphinx/cmudict), to know which words sound
  alike. Its notice is below.
- **Harper's dictionary** (https://github.com/Automattic/harper), Apache License 2.0, to choose which
  words it can write.

David Holbrook's pupils' writing, as Roger Mitton made it readable for computers, was only used to
measure with.

The CMU Pronouncing Dictionary:

Copyright (C) 1993-2015 Carnegie Mellon University. All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions
are met:

1. Redistributions of source code must retain the above copyright
   notice, this list of conditions and the following disclaimer.
   The contents of this file are deemed to be source code.

2. Redistributions in binary form must reproduce the above copyright
   notice, this list of conditions and the following disclaimer in
   the documentation and/or other materials provided with the
   distribution.

This work was supported in part by funding from the Defense Advanced
Research Projects Agency, the Office of Naval Research and the National
Science Foundation of the United States of America, and by member
companies of the Carnegie Mellon Sphinx Speech Consortium. We acknowledge
the contributions of many volunteers to the expansion and improvement of
this dictionary.

THIS SOFTWARE IS PROVIDED BY CARNEGIE MELLON UNIVERSITY ``AS IS'' AND
ANY EXPRESSED OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO,
THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR
PURPOSE ARE DISCLAIMED.  IN NO EVENT SHALL CARNEGIE MELLON UNIVERSITY
NOR ITS EMPLOYEES BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.


// The checker in JavaScript. It gives the same answers as check.blood.
// One line for each mark: start, end, fix or ask, and the new word (nothing: take the word away).

const MAY_REPEAT = ['had', 'that', 'very', 'really', 'so', 'no', 'bye', 'ha'];
const VOWEL_SOUND_NOT = ['uni', 'use', 'usu', 'eu', 'one', 'once', 'uti', 'ura', 'uk'];

export function readRules(text) {
  const rules = [];
  for (const line of text.split('\n')) {
    if (line === '' || line.startsWith('#')) continue;
    const [kind, ...parts] = line.split(' ');
    const rule = { kind, items: [], target: 0, replacement: '', not: [] };
    for (const part of parts) {
      if (part.startsWith('!')) {
        rule.not = part.slice(1).split('/');
      } else if (part.startsWith('[')) {
        const [from, to] = part.slice(1, -1).split('=');
        rule.target = rule.items.length;
        rule.replacement = to;
        rule.items.push([from]);
      } else {
        rule.items.push(part.split('/'));
      }
    }
    rules.push(rule);
  }
  return rules;
}

function isLetter(c) {
  if (c < 0x80) return (c >= 48 && c <= 57) || (c >= 65 && c <= 90) || (c >= 97 && c <= 122) || c === 39 || c === 95 || c === 64;
  return c === 0x2019 || (c >= 0xc0 && c < 0x2000) || (c >= 0x3000 && c < 0x10000);
}

const asciiLower = text => text.replace(/[A-Z]/g, letter => letter.toLowerCase());

function readWords(text) {
  const words = [];
  let i = 0;
  let onlySpaces = false;
  while (i < text.length) {
    const c = text.codePointAt(i);
    if (!isLetter(c)) {
      if (c !== 32) onlySpaces = false;
      i += c > 0xffff ? 2 : 1;
      continue;
    }
    const start = i;
    while (i < text.length) {
      const c = text.codePointAt(i);
      const joins = (c === 45 || c === 46) && i + 1 < text.length && isLetter(text.codePointAt(i + 1));
      if (!isLetter(c) && !joins) break;
      i += 1;
    }
    words.push({ start, end: i, text: asciiLower(text.slice(start, i)).replaceAll('’', "'"), joined: onlySpaces });
    onlySpaces = true;
  }
  return words;
}

function matches(rule, words, at) {
  const first = at - rule.target;
  if (first < 0 || first + rule.items.length > words.length) return false;
  for (let k = 0; k < rule.items.length; k++) {
    const word = words[first + k];
    if ((k > 0 && !word.joined) || !rule.items[k].includes(word.text)) return false;
  }
  const next = words[first + rule.items.length];
  return !(next && next.joined && rule.not.includes(next.text));
}

function article(word, next) {
  if (word.text !== 'a' || !next || !next.joined || next.text.length < 2 || !'aeiou'.includes(next.text[0])) return false;
  return !VOWEL_SOUND_NOT.some(start => next.text.startsWith(start));
}

export function check(rules, text) {
  const words = readWords(text);
  let out = '';
  words.forEach((word, at) => {
    const add = (start, kind, replacement) => {
      const first = text.charCodeAt(word.start);
      if (first >= 65 && first <= 90 && replacement) replacement = replacement[0].toUpperCase() + replacement.slice(1);
      if (text.slice(word.start, word.end) !== replacement) out += `${start}\t${word.end}\t${kind}\t${replacement}\n`;
    };
    const before = words[at - 1];
    if (before && word.joined && before.text === word.text && !MAY_REPEAT.includes(word.text)) {
      add(before.end, 'fix', '');
      return;
    }
    if (article(word, words[at + 1])) {
      add(word.start, 'fix', 'an');
      return;
    }
    const rule = rules.find(rule => matches(rule, words, at));
    if (rule) add(word.start, rule.kind, rule.replacement);
  });
  return out;
}

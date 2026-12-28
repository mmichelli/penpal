// How fast the checker is, and how much memory it takes, without a browser around it: node tests/speed.mjs [folder]
// The limits are for one fast laptop, with room. A change that makes it much slower fails here.
import fs from 'node:fs'
import zlib from 'node:zlib'
const folder = process.argv[2] || new URL('../../write', import.meta.url).pathname
const names = fs.readdirSync(folder)
const part = name => zlib.gunzipSync(fs.readFileSync(`${folder}/${names.find(n => n.startsWith(`checker-${name}`))}`))
const AT_ONCE = +fs.readFileSync(new URL('../site/worker.js', import.meta.url), 'utf8').match(/AT_ONCE = (\d+)/)[1]
const module = await WebAssembly.compile(part('engine'))

async function one() {
  const none = {}
  for (const { module: from, name } of WebAssembly.Module.imports(module)) (none[from] ??= {})[name] = () => { throw Error(name) }
  const engine = (await WebAssembly.instantiate(module, none)).exports
  const give = bytes => {
    const at = engine.room(bytes.length)
    new Uint8Array(engine.memory.buffer, at, bytes.length).set(bytes)
    return [at, bytes.length]
  }
  const told = text => give(new TextEncoder().encode(text))
  const take = at => {
    const long = new DataView(engine.memory.buffer).getUint32(at, true)
    const text = new TextDecoder().decode(new Uint8Array(engine.memory.buffer, at + 4, long))
    engine.done(at, long)
    return text
  }
  return { engine, give, told, take, room: () => engine.memory.buffer.byteLength / 1e6 }
}
const rules = await one(), model = await one()
const quick = text => rules.take(rules.engine.check(...rules.told(text)))
const all = text => {
  const read = model.take(model.engine.read_all(...model.told(rules.take(rules.engine.texts(...rules.told(text))))))
  return rules.take(rules.engine.check_all(...rules.told(text), ...rules.told(read)))
}
const time = work => { const from = performance.now(); work(); return performance.now() - from }
const middle = many => many.sort((a, b) => a - b)[many.length >> 1]

const WHO = ['My freind', 'The teacher', 'A small dog', 'Her brother', 'The man next door']
const DID = ['went too the shop', 'was runing home', 'could of won the race', 'forgot there keys', 'has a new red bike']
const WHY = ['becouse it was late.', 'and then it rained.', 'with out a jacket on.', 'before the bus came.', 'and nobody new why.']
const lines = WHO.flatMap((who, i) => DID.map((did, j) => `${who} ${did} ${WHY[(i + j) % 5]}`))
const paragraph = from => lines.slice(from, from + 8).join(' ')

const opened = time(() => quick('Hi'))
const loaded = time(() => { const wrong = model.take(model.engine.open(...model.give(part('layers')), ...model.give(part('table')), ...model.give(part('words')), AT_ONCE)); if (wrong) throw Error(wrong) })
let good = true
const check = (what, ms, most, unit = 'ms') => {
  good &&= ms < most
  console.log(ms < most ? 'ok  ' : 'FAIL', what.padEnd(46), ms.toFixed(ms < 10 ? 1 : 0).padStart(6), unit, ` (at most ${most})`)
}
all(lines[24])
check('the dictionary and the rules are ready', opened, 2500)
check('the model is ready', loaded, 2500)
check('rules: a sentence', middle(lines.map(line => time(() => quick(line)))), 10)
check('model: a sentence', middle(lines.slice(0, 20).map(line => time(() => all(line)))), 220)
const long = [0, 8, 16].map(from => { const text = paragraph(from); return [time(() => all(text)), time(() => all(text)), time(() => all(`${text} It was a long day.`))] })
check('model: a paragraph of eight sentences', middle(long.map(t => t[0])), 1500)
check('model: the same paragraph again', middle(long.map(t => t[1])), 20)
check('model: that paragraph and one sentence more', middle(long.map(t => t[2])), 900)
check('memory: rules', rules.room(), 130, 'MB')
check('memory: model', model.room(), 150, 'MB')
process.exit(good ? 0 : 1)

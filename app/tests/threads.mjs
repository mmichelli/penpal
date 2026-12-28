// A new line is marked by the rules while the model still reads a long one. Phone size, in a real browser.
import {begin,sleep,check,done} from './browser.mjs'
const b=await begin();await b.fresh(412,860,true,true,2);
const marks=`[...document.querySelectorAll("[id^=line-]")].map(l=>['spelling', 'grammar', 'marks'].flatMap(k=>[...CSS.highlights.get(k)]).filter(r=>l.contains(r.startContainer)).length)`
const until=async(what,most)=>{const t=Date.now();while(Date.now()-t<most){if(await b.run(what))return Date.now()-t;await sleep(40)}return null}
// "their to" is only seen by the model, so this says that the model is here.
await b.run(`at("text").focus();document.execCommand("insertText",false,"My freind was their to.")`)
check('the model is here',await until(`(${marks})[0]>=2`,25000)!==null)
const long=[...Array(14)].map((_,i)=>`On day ${i+2} I went too the shop becouse I was hungry and my freind was their to.`).join(' ')
await b.run(`document.execCommand("insertText",false,${JSON.stringify('\n'+long)})`);await sleep(1400)
await b.run(`document.execCommand("insertText",false,"\\nHe is a verry good dog.")`)
const took=await until(`(${marks}).at(-1)>=1`,20000);check('a new line is marked while the model reads another',took!==null&&took<1500,`${took} ms`)
const before=await b.run(`(${marks})[1]`);const all=await until(`(${marks})[1]>=56`,30000);check('and the model gets there after it',all!==null,`${before} marks, then ${await b.run(`(${marks})[1]`)} after ${all} ms`)
await done(b)

// Writing, Fix all, undo, a page that closes, two tabs, and that no text leaves the device.
import {begin,U,sleep,check as ok,done} from './browser.mjs'
const b=await begin(); await b.fresh(1366,768); await b.run('at("text").focus()')
const T='Yesterday I went too the shop. I dont no were it is 🫐 blåbær.'
await b.type(T); let marks=0; for(let i=0;i<60;i++){await sleep(250);marks=await b.run('["spelling","grammar","marks"].reduce((all,name)=>all+CSS.highlights.get(name).size,0)');if(marks>=4)break}
ok('Erle finds them',marks>=4,marks)
ok('typed text is as typed',await b.text()===T)
const fix=await b.run(`(()=>{const e=[...document.querySelectorAll('button')].find(e=>/^Fix all/.test(e.textContent.trim()));if(!e)return'';e.click();return e.textContent})()`); await sleep(400)
const F=await b.text(); ok('fix all',F!==T,fix,'->',F)
await b.key('z',2); await sleep(300); ok('one Ctrl+Z takes it all back',await b.text()===T,await b.text()===T?'':await b.text())
await b.key('z',10); await sleep(300); ok('redo',await b.text()===F)
// close at once after typing: no pause
await b.run('at("text").setSelectionRange(1e6,1e6)'); await b.type(' Last words'); const L=await b.text(); await b.go(U); await sleep(500); ok('closed in the middle of writing: all there',await b.text()===L)
// two real tabs
const t=await(await fetch('http://127.0.0.1:9332/json/new?'+U,{method:'PUT'})).json(), w=new WebSocket(t.webSocketDebuggerUrl); await new Promise(r=>w.onopen=r); let n=0; const wait=new Map; w.onmessage=m=>{const d=JSON.parse(m.data);wait.get(d.id)?.(d)}
const run2=e=>new Promise(r=>{const id=++n;wait.set(id,d=>r(d.result?.result?.value));w.send(JSON.stringify({id,method:'Runtime.evaluate',params:{expression:e,returnByValue:true,userGesture:true}}))})
const add=s=>`at('text').focus();at('text').setSelectionRange(1e6,1e6);document.execCommand('insertText',false,${JSON.stringify(s)})`, val=`at('text').value`
await sleep(1500); ok('second tab opens the same text',await run2(val)===L)
await run2(add(' from two')); await sleep(2000); let x=await b.run(val),y=await run2(val); ok('the first tab follows the second',x===y&&y===L+' from two',x.slice(-22),'|',y.slice(-22))
await b.run(add(' from one')); await sleep(2000); x=await b.run(val);y=await run2(val); ok('and the other way',x===y&&x===L+' from two from one',x.slice(-30),'|',y.slice(-30))
await Promise.all([b.run(add(' AAA')),run2(add(' BBB'))]); await sleep(2500); x=await b.run(val);y=await run2(val); const all=await b.run('JSON.stringify({...localStorage})'); ok('both at the very same moment: both are kept somewhere',/AAA/.test(all)&&/BBB/.test(all),x.slice(-14),'|',y.slice(-14)); console.log(await b.run('Object.keys(localStorage).join(" ")'))
const R=[...new Set(b.ev.filter(e=>e.method=='Network.requestWillBeSent').map(e=>e.params.request.url.slice(0,60)))]; ok('only this folder is asked',R.every(u=>/^(http:\/\/127\.0\.0\.1:8932|data:|blob:)/.test(u)),R.filter(u=>!u.startsWith('data')).join(' '))
const P=b.ev.filter(e=>e.method=='Network.requestWillBeSent'&&e.params.request.method!='GET').length; ok('nothing is sent',P==0)
await done(b)

// A real Chrome, driven from here, and the site as it is in this folder. CHROME=<program> uses another one.
import {spawn} from 'node:child_process'; import {mkdtempSync,writeFileSync,rmSync} from 'node:fs'; import http from 'node:http'; import {tmpdir} from 'node:os'; import {join} from 'node:path'; import {fileURLToPath} from 'node:url'; import {readFileSync} from 'node:fs'
export const sleep=ms=>new Promise(r=>setTimeout(r,ms))
export async function browser(port){
  const dir=mkdtempSync(join(tmpdir(),'mix-'))
  const p=spawn('nice',[process.env.CHROME||'google-chrome-stable','--headless=new','--use-angle=swiftshader','--enable-unsafe-swiftshader','--no-first-run',`--user-data-dir=${dir}`,`--remote-debugging-port=${port}`,'about:blank'],{stdio:'ignore'})
  // A test that breaks off takes its Chrome and what that kept with it: a full disk makes other tests fail.
  const tidy=()=>{p.kill('SIGKILL');rmSync(dir,{recursive:true,force:true,maxRetries:5,retryDelay:100})}
  process.on('exit',tidy);for(const end of['SIGTERM','SIGINT'])process.once(end,()=>process.exit(1))
  let ws; for(let i=0;i<60;i++){await sleep(150);try{const l=await(await fetch(`http://127.0.0.1:${port}/json`)).json();ws=l.find(t=>t.type=='page').webSocketDebuggerUrl;break}catch{}}
  const s=new WebSocket(ws);await new Promise(r=>s.onopen=r);let n=0;const w=new Map,ev=[];
  s.onmessage=m=>{const d=JSON.parse(m.data);if(d.id){w.get(d.id)(d);w.delete(d.id)}else ev.push(d)}
  const send=(method,params={})=>new Promise((r,j)=>{const id=++n;w.set(id,d=>d.error?j(Error(method+': '+d.error.message)):r(d.result));s.send(JSON.stringify({id,method,params}))})
  const run=async e=>{const r=await send('Runtime.evaluate',{expression:e,awaitPromise:true,returnByValue:true,userGesture:true});if(r.exceptionDetails)throw Error(r.exceptionDetails.exception?.description||r.exceptionDetails.text);return r.result.value}
  for(const d of['Page','Runtime','Network','Log'])await send(d+'.enable')
  const size=(w,h,mobile=false,dark=false,scale=1)=>Promise.all([send('Emulation.setDeviceMetricsOverride',{width:w,height:h,deviceScaleFactor:scale,mobile}),send('Emulation.setTouchEmulationEnabled',{enabled:mobile}),send('Emulation.setEmulatedMedia',{features:[{name:'prefers-color-scheme',value:dark?'dark':'light'}]})])
  const shot=async f=>writeFileSync(f,Buffer.from((await send('Page.captureScreenshot',{format:'png'})).data,'base64'))
  const go=async u=>{await send('Page.navigate',{url:u});for(let i=0;i<100;i++){await sleep(100);if(await run('document.readyState=="complete"&&(!document.querySelector("[data-bw-island]")||document.querySelector("main").hasAttribute("data-bw-hydrated"))').catch(()=>0))return}console.log('not hydrated:',u)}
  const close=async()=>{await send('Browser.close').catch(()=>{});await sleep(500);rmSync(dir,{recursive:true,force:true,maxRetries:5,retryDelay:100})}
  return{send,run,size,shot,go,ev,close}
}
export function serve(port,dirs){const s=http.createServer((q,r)=>{q.url=q.url.split('?')[0];for(const[k,d]of Object.entries(dirs))if(q.url.startsWith(k))try{const f=(q.url.slice(k.length)+(q.url.endsWith('/')?'index.html':''));const b=readFileSync(d+'/'+f);r.setHeader('content-type',f.endsWith('html')?'text/html':f.endsWith('js')?'text/javascript':'application/octet-stream');return r.end(b)}catch{}r.statusCode=404;r.end()});return new Promise(k=>s.listen(port,'127.0.0.1',()=>k(s)))}
// Tests that run side by side each take ports of their own.
export const SIDE=+(process.env.SIDE||0)
export const U=`http://127.0.0.1:${8932+SIDE}/penpal/write/`
export async function begin(){const s=await serve(8932+SIDE,{'/penpal/':fileURLToPath(new URL('../..',import.meta.url))}),b=await browser(9332+SIDE)
 const V={Enter:13,Escape:27,F8:119,F3:114,Tab:9,Home:36,End:35,ArrowLeft:37,ArrowUp:38,ArrowRight:39,ArrowDown:40,Backspace:8,Delete:46}
 b.key=async(key,mod=0)=>{const vk=V[key]||key.toUpperCase().charCodeAt(0),code=V[key]?key:key=='.'?'Period':'Key'+key.toUpperCase();for(const type of['keyDown','keyUp'])await b.send('Input.dispatchKeyEvent',{type,key,code,windowsVirtualKeyCode:key=='.'?190:vk,modifiers:mod,...(type=='keyDown'&&key=='Enter'?{text:'\r'}:{}),...(type=='keyDown'&&mod==2&&key=='z'?{commands:['undo']}:{}),...(type=='keyDown'&&mod==3&&key=='z'?{commands:['redo']}:{}),...(type=='keyDown'&&mod==2&&key=='a'?{commands:['selectAll']}:{})})}
 b.type=async t=>{for(const c of t)c=='\n'?await b.key('Enter'):await b.send('Input.insertText',{text:c})}
 b.click=async(x,y,touch)=>{if(touch){await b.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[{x,y}]});await b.send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]})}else for(const type of['mouseMoved','mousePressed','mouseReleased'])await b.send('Input.dispatchMouseEvent',{type,x,y,button:type=='mouseMoved'?'none':'left',clickCount:1})}
 b.at=sel=>b.run(`(()=>{const e=document.querySelector(${JSON.stringify(sel)});if(!e)return null;const r=e.getBoundingClientRect();return[r.x+r.width/2,r.y+r.height/2]})()`)
 b.press=async(sel,touch)=>{const p=await b.at(sel);if(!p)throw Error('no '+sel);await b.click(...p,touch);await sleep(120)}
 b.name=async(t)=>b.run(`(()=>{const e=[...document.querySelectorAll('button,a')].find(e=>(e.ariaLabel||e.textContent).trim()==${JSON.stringify(t)});if(!e)return 0;e.click();return 1})()`)
 b.text=()=>b.run('at("text").value');b.caret=()=>b.run('at("text").selectionStart')
 b.mark=(n=0,l='spelling')=>b.run(`(()=>{const m=[...CSS.highlights.get(${JSON.stringify(l)})][${n}];if(!m)return null;const r=new Range;r.setStart(m.startContainer,m.startOffset);r.setEnd(m.endContainer,m.endOffset);const q=r.getClientRects()[0];return[q.x+q.width/2,q.y+q.height/2]})()`)
 b.errors=()=>b.ev.filter(e=>/exception|entryAdded|consoleAPI/i.test(e.method)&&e.params.entry?.level!='info').map(e=>JSON.stringify(e.params).slice(0,500)).join('\n')||'no errors'
 b.end=async()=>{await b.close();s.close()}
 b.fresh=async(w,h,m=false,d=false,sc=1)=>{await b.size(w,h,m,d,sc);await b.go(U);await b.run('localStorage.clear()');await b.go(U);await sleep(250)}
 b.server=s
 return b}
// Each check says one line, and the last one ends the test.
let good=true
export const check=(what,yes,...more)=>{good&&=!!yes;console.log(yes?'ok  ':'FAIL',what,...more)}
export const done=async b=>{const e=b.errors();check('no errors',e=='no errors',e=='no errors'?'':e);await b.end();process.exit(good?0:1)}

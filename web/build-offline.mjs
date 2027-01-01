import {readdir, readFile, writeFile} from 'node:fs/promises';
import {createHash} from 'node:crypto';
const dist=new URL('./dist/',import.meta.url);
const base=process.env.PAGES==='1'?'/clean-room-Animal-Crossing-New-Horizons-rust-OpenAI-ChatGPT-dot/':'/';
const icon='<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 192 192"><rect width="192" height="192" rx="42" fill="#f5e9c9"/><path d="M96 153V74" stroke="#906844" stroke-width="17" stroke-linecap="round"/><circle cx="96" cy="71" r="49" fill="#497f5c"/><circle cx="78" cy="52" r="27" fill="#81b66c"/><circle cx="119" cy="73" r="10" fill="#e6a566"/></svg>';
await writeFile(new URL('icon.svg',dist),icon);
await writeFile(new URL('manifest.webmanifest',dist),JSON.stringify({name:'Driftwillow',short_name:'Driftwillow',start_url:base,scope:base,display:'standalone',background_color:'#92c9b3',theme_color:'#f5e9c9',icons:[{src:'icon.svg',sizes:'any',type:'image/svg+xml'}]}));
async function files(dir,prefix='') {
  const out=[];
  for(const e of await readdir(dir,{withFileTypes:true})){
    const name=prefix+e.name;
    if(e.isDirectory())out.push(...await files(new URL(e.name+'/',dir),name+'/'));
    else if(e.isFile()&&name!=='sw.js')out.push(name);
  }
  return out.sort();
}
const names=await files(dist);
const digest=createHash('sha256');
for(const name of names){digest.update(name);digest.update(await readFile(new URL(name,dist)));}
const version=digest.digest('hex');
await writeFile(new URL('sw.js',dist),`
const BASE=${JSON.stringify(base)}, VERSION=${JSON.stringify(version)}, FILES=${JSON.stringify(names)};
const PREFIX='driftwillow:'+self.registration.scope+':', CACHE=PREFIX+VERSION;
const allowed=new Set(FILES.map(name=>new URL(BASE+name,self.location.origin).href));
self.addEventListener('install', event=>event.waitUntil((async()=>{
 const cache=await caches.open(CACHE);await cache.addAll([...allowed]);
 await self.skipWaiting();
})()));
self.addEventListener('activate',event=>event.waitUntil((async()=>{
 for(const name of await caches.keys())if(name.startsWith(PREFIX)&&name!==CACHE)await caches.delete(name);
 await self.clients.claim();
})()));
self.addEventListener('fetch',event=>{
 const request=event.request,url=new URL(request.url);
 if(request.method!=='GET'||url.origin!==self.location.origin||!url.pathname.startsWith(BASE))return;
 if(request.mode==='navigate'&&(url.pathname===BASE||url.pathname===BASE+'index.html')){
  event.respondWith((async()=>{try{return await fetch(request)}catch{return (await caches.open(CACHE)).match(BASE+'index.html')}})());return;
 }
 if(allowed.has(url.href))event.respondWith((async()=>{const cache=await caches.open(CACHE);return (await cache.match(request))||fetch(request)})());
});
`);

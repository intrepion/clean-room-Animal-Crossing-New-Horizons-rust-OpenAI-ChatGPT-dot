import http from 'node:http';
import {createReadStream, statSync} from 'node:fs';
import {resolve,extname,sep} from 'node:path';
const root=resolve('dist');
const base=process.env.PAGES==='1'?'/clean-room-Animal-Crossing-New-Horizons-rust-OpenAI-ChatGPT-dot/':'/';
const types={'.html':'text/html; charset=utf-8','.js':'text/javascript; charset=utf-8','.css':'text/css; charset=utf-8','.wasm':'application/wasm','.webmanifest':'application/manifest+json','.svg':'image/svg+xml'};
http.createServer((req,res)=>{
 try{
  const path=decodeURIComponent(new URL(req.url,'http://localhost').pathname);
  if(!path.startsWith(base))throw Error();
  let file=resolve(root,path.slice(base.length)||'index.html');
  if(!file.startsWith(root+sep)||!statSync(file).isFile())throw Error();
  res.writeHead(200,{'Content-Type':types[extname(file)]||'application/octet-stream'});
  createReadStream(file).pipe(res);
 }catch{res.writeHead(404);res.end('Not found');}
}).listen(4179,'127.0.0.1');

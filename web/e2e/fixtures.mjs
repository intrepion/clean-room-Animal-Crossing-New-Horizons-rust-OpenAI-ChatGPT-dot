import {readFile} from 'node:fs/promises';
import {encodeSnapshot} from '../src/save.js';
// Reach a shell from the default spawn using the real movement ABI and BFS.
export async function islandAtShell(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 w.reset(42);
 const pending=[[16,16,[]]],seen=new Set(['16,16']);
 let selected;
 while(pending.length){
  const [x,z,path]=pending.shift();
  if(Math.floor(w.cell(x,z)/8)===3){selected=path;break;}
  for(const [dx,dz] of [[1,0],[-1,0],[0,1],[0,-1]]){
   const nx=x+dx,nz=z+dz,key=nx+','+nz,c=w.cell(nx,nz),feature=Math.floor(c/8);
   if(c%8===0||[1,2,4].includes(feature)||seen.has(key))continue;
   seen.add(key);pending.push([nx,nz,[...path,[dx,dz]]]);
  }
 }
 if(!selected)throw Error('No reachable shell');
 for(const [dx,dz] of selected)for(let i=0;i<10;i++)w.step(dx*100,dz*100,1);
 if(Math.floor(w.cell(Math.floor(w.x()/1000),Math.floor(w.z()/1000))/8)!==3)throw Error('Shell path did not reach target');
 return encodeSnapshot(w);
}
export async function atWorkbenchWithTwigs(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 w.reset(42);
 function walkTo(gx,gz){
  const sx=Math.floor(w.x()/1000),sz=Math.floor(w.z()/1000),pending=[[sx,sz,[]]],seen=new Set([sx+','+sz]);
  while(pending.length){
   const [x,z,path]=pending.shift();
   if(x===gx&&z===gz){for(const [dx,dz] of path)for(let i=0;i<10;i++)w.step(dx*100,dz*100,1);return;}
   for(const [dx,dz]of[[1,0],[-1,0],[0,1],[0,-1]]){
    const nx=x+dx,nz=z+dz,c=w.cell(nx,nz),key=nx+','+nz;
    if(c%8===0||[1,2,4].includes(Math.floor(c/8))||seen.has(key))continue;
    seen.add(key);pending.push([nx,nz,[...path,[dx,dz]]]);
   }
  }
  throw Error('unreachable workbench fixture');
 }
 for(const [x,z] of [[14,16],[18,16],[16,14],[16,18],[15,15]]){walkTo(x,z);if(w.pickup()!==3)throw Error('twig pickup failed');}
 walkTo(13,14);w.step(0,-100,0);
 if(w.interact()!==4||w.twigs()!==5)throw Error('wrong workbench state');
 return encodeSnapshot(w);
}

import {readFile} from 'node:fs/promises';
import {encodeSnapshot,restoreSnapshot} from '../src/save.js';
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
   if(c%8===0||[1,2,4,8,9,10,11].includes(feature)||seen.has(key))continue;
   seen.add(key);pending.push([nx,nz,[...path,[dx,dz]]]);
  }
 }
 if(!selected)throw Error('No reachable shell');
 for(const [dx,dz] of selected)for(let i=0;i<10;i++)w.step(dx*100,dz*100,1);
 if(Math.floor(w.cell(Math.floor(w.x()/1000),Math.floor(w.z()/1000))/8)!==3)throw Error('Shell path did not reach target');
 return encodeSnapshot(w);
}
function walkTo(w,gx,gz,run=true){
  const sx=Math.floor(w.x()/1000),sz=Math.floor(w.z()/1000),pending=[[sx,sz,[]]],seen=new Set([sx+','+sz]);
  while(pending.length){
   const [x,z,path]=pending.shift();
   if(x===gx&&z===gz){for(const [dx,dz] of path){if(run){for(let i=0;i<10;i++)w.step(dx*100,dz*100,1);}else{for(let i=0;i<16;i++)w.step(dx*100,dz*100,0);w.step(dx*67,dz*67,0);}}return;}
   for(const [dx,dz]of[[1,0],[-1,0],[0,1],[0,-1]]){
    const nx=x+dx,nz=z+dz,c=w.cell(nx,nz),key=nx+','+nz;
    if(c%8===0||[1,2,4,8,9,10,11].includes(Math.floor(c/8))||seen.has(key))continue;
    seen.add(key);pending.push([nx,nz,[...path,[dx,dz]]]);
   }
  }
  throw Error('unreachable workbench fixture');
}
export async function atWorkbenchWithTwigs(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 w.reset(42);
 for(const [x,z] of [[14,16],[18,16],[16,14],[16,18],[15,15]]){walkTo(w,x,z);if(w.pickup()!==3)throw Error('twig pickup failed');}
 walkTo(w,13,14);w.step(0,-100,0);
 if(w.interact()!==4||w.twigs()!==5)throw Error('wrong workbench state');
 return encodeSnapshot(w);
}

export async function atShoreWithRod(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 if(!restoreSnapshot(w,await atWorkbenchWithTwigs())||w.craft_rod()!==1)throw Error('rod fixture crafting failed');
 walkTo(w,16,29);w.step(0,100,0);
 if(w.cell(Math.floor(w.x()/1000),Math.floor(w.z()/1000))%8!==1)throw Error('rod fixture not on beach');
 return encodeSnapshot(w);
}
export async function atCounterWithGoods(night=false){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 if(night)w.clock_set(2027,1,1,22,0);
 if(!restoreSnapshot(w,await atShoreWithRod())||w.toggle_rod()!==1||w.fish_action()!==2)throw Error('could not cast');
 for(let i=0;i<200&&w.fishing_status()!==2;i++)w.step(0,0,0);
 if(w.fish_action()!==(night?6:4))throw Error('fixture catch failed');w.toggle_rod();
 const shells=[];
 for(let z=0;z<32;z++)for(let x=0;x<32;x++)if(Math.floor(w.cell(x,z)/8)===3)shells.push([x,z]);
 shells.sort((a,b)=>Math.abs(a[0]-16)+Math.abs(a[1]-29)-Math.abs(b[0]-16)-Math.abs(b[1]-29));
 walkTo(w,...shells[0]);if(w.pickup()!==1)throw Error('fixture shell failed');
 walkTo(w,13,14);w.step(0,-100,0);
 if(w.interact()!==4)throw Error('fixture counter failed');
 return encodeSnapshot(w);
}
export async function atAlder(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 w.reset(42);walkTo(w,18,15);w.step(0,-100,0);if(w.interact()!==6)throw Error('resident not reachable');return encodeSnapshot(w);
}
export async function atAlderWithShell(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 if(!restoreSnapshot(w,await islandAtShell())||w.pickup()!==1)throw Error('resident gift fixture missing shell');
 walkTo(w,18,15);w.step(0,-100,0);if(w.interact()!==6)throw Error('resident gift fixture unreachable');
 return encodeSnapshot(w);
}

export async function besideBed(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 if(!restoreSnapshot(w,await atWorkbenchWithTwigs())||!w.enter_cottage())throw Error('room fixture');
 for(let i=0;i<25;i++)w.step(-100,0,1);
 for(let i=0;i<20;i++)w.step(0,-100,1);
 if(w.use_furniture()!==1)throw Error('not beside bed');
 w.use_furniture();
 return encodeSnapshot(w);
}

export async function atGarden(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 w.reset(42);walkTo(w,15,16);w.step(0,100,0);if(w.interact()!==7)throw Error('garden unreachable');
 return encodeSnapshot(w);
}

export async function atBloom(counter=false){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 if(!restoreSnapshot(w,await atGarden()))throw Error('garden fixture');
 w.clock_set(2027,1,1,5,0);w.refresh_day();w.tend_garden();w.tend_garden();
 w.clock_set(2027,1,2,5,0);w.refresh_day();if(w.garden_at(15,17)!==4)throw Error('bloom fixture');
 if(counter){if(w.pickup()!==4)throw Error('flower harvest');walkTo(w,13,14);w.step(0,-100,0);if(w.interact()!==4)throw Error('counter fixture');}
 return encodeSnapshot(w);
}

export async function atTree(fruit=false){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const candidates=[];
 for(let z=1;z<31;z++)for(let x=1;x<31;x++)if(Math.floor(w.cell(x,z)/8)===1&&(w.fruit_status(x,z)>0)===fruit)for(const [dx,dz] of [[1,0],[-1,0],[0,1],[0,-1]]){const c=w.cell(x-dx,z-dz);if(c%8&&![1,2,4,8,9,10,11].includes(Math.floor(c/8)))candidates.push([x-dx,z-dz,dx,dz]);}
 candidates.sort((a,b)=>Math.abs(a[0]-16)+Math.abs(a[1]-16)-Math.abs(b[0]-16)-Math.abs(b[1]-16));
 for(const [x,z,dx,dz] of candidates){w.reset(42);try{walkTo(w,x,z);w.step(dx*100,dz*100,0);if(w.interact()===2)return encodeSnapshot(w);}catch{}}
 throw Error('no reachable tree');
}

export async function atFullWorkbench(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 if(!restoreSnapshot(w,await atWorkbenchWithTwigs()))throw Error('workbench fixture');
 w.clock_set(2027,1,1,5,0);w.refresh_day();
 const bytes=Uint8Array.from(encodeSnapshot(w).match(/../g).map(x=>parseInt(x,16)));
 const d=new DataView(bytes.buffer);
 d.setUint32(171,190,true); // lifetime shell ledger
 d.setUint32(225,1,true); // one renewable twig, in addition to five harvested starter twigs
 let h=2166136261;for(const b of bytes.subarray(0,-4))h=Math.imul(h^b,16777619)>>>0;
 d.setUint32(bytes.length-4,h,true);
 const hex=Array.from(bytes,b=>b.toString(16).padStart(2,'0')).join('');
 if(!restoreSnapshot(w,hex)||w.shells()!==190||w.twigs()!==6||w.rod_preview()!==5)throw Error('full workbench fixture');
 return hex;
}

export async function atCanGarden(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 if(!restoreSnapshot(w,await atWorkbenchWithTwigs())||w.craft_can()!==1)throw Error('watering can fixture');
 w.clock_set(2027,6,4,12,0);w.refresh_day();
 for(const x of [14,15]){walkTo(w,x,16);w.step(0,100,0);if(w.tend_garden()!==1)throw Error('plant fixture');}
 return encodeSnapshot(w);
}

export async function atShoreCaught(night=false){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 if(!restoreSnapshot(w,await atShoreWithRod())||w.toggle_rod()!==1)throw Error('shore fixture');
 w.clock_set(2027,1,1,night?22:12,0);
 if(w.fish_action()!==2)throw Error('catch cast');
 for(let i=0;i<200&&w.fishing_status()!==2;i++)w.step(0,0,0);
 if(w.fish_action()!==(night?6:4))throw Error('catch reel');
 w.toggle_rod();return encodeSnapshot(w);
}

export async function atFruitRecipient(gift=false){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 if(!restoreSnapshot(w,await atTree(true)))throw Error('fruit fixture');
 w.clock_set(2027,1,1,5,0);w.refresh_day();if(w.shake_tree()!==5||w.pickup()!==5)throw Error('fruit harvest');
 walkTo(w,gift?18:13,gift?15:14);w.step(0,-100,0);
 if(w.interact()!==(gift?6:4))throw Error('fruit recipient');
 return encodeSnapshot(w);
}
export async function atFlowerRecipient(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 if(!restoreSnapshot(w,await atBloom())||w.pickup()!==4)throw Error('flower harvest');
 walkTo(w,18,15);w.step(0,-100,0);
 if(w.interact()!==6)throw Error('flower recipient');
 return encodeSnapshot(w);
}
export async function atDigSite(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 if(!restoreSnapshot(w,await atWorkbenchWithTwigs())||w.craft_shovel()!==1)throw Error('shovel fixture craft');
 walkTo(w,16,16);w.step(0,-100,0);
 return encodeSnapshot(w);
}
export async function atFossilSite(counter=false){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const start=await atDigSite();
 if(!restoreSnapshot(w,start))throw Error('fossil fixture');
 w.clock_set(2027,1,1,5,0);w.refresh_day();
 const candidates=[];
 for(let z=1;z<31;z++)for(let x=1;x<31;x++)if(w.buried_at(x,z))for(const [dx,dz]of[[1,0],[-1,0],[0,1],[0,-1]]){
  const c=w.cell(x-dx,z-dz);if(c%8&&![1,2,4,8,9,10,11].includes(Math.floor(c/8)))candidates.push([x-dx,z-dz,dx,dz]);
 }
 const initial=encodeSnapshot(w);
 for(const [x,z,dx,dz]of candidates){
  restoreSnapshot(w,initial);try{walkTo(w,x,z);w.step(dx*100,dz*100,0);w.toggle_shovel();if(w.context_hint()!==28)continue;
   if(counter){if(w.dig_action()!==4||w.dig_action()!==2)throw Error('dig');w.toggle_shovel();walkTo(w,13,14);w.step(0,-100,0);if(w.interact()!==4)throw Error('counter');}
   return encodeSnapshot(w);
  }catch{}
 }
 throw Error('no accessible buried find');
}
async function atInsect(counter=false,kind=1,month=1){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 if(!restoreSnapshot(w,await atWorkbenchWithTwigs())||w.craft_net()!==1)throw Error('net fixture');
 w.clock_set(2027,month,1,5,0);w.refresh_day();
 const start=encodeSnapshot(w),candidates=[];
 for(let z=1;z<31;z++)for(let x=1;x<31;x++)if(w.insect_kind(x,z)===kind)for(const [dx,dz]of[[1,0],[-1,0],[0,1],[0,-1]]){
  const c=w.cell(x-dx,z-dz);if(c%8&&![1,2,4,8,9,10,11].includes(Math.floor(c/8)))candidates.push([x-dx,z-dz,dx,dz]);
 }
 for(const [x,z,dx,dz]of candidates){
  restoreSnapshot(w,start);try{walkTo(w,x,z,false);w.step(dx*100,dz*100,0);w.toggle_net();if(w.context_hint()!==(kind===1?30:32))continue;
   if(counter){if(w.catch_insect()!==(kind===1?1:4))throw Error('catch');w.toggle_net();walkTo(w,13,14);w.step(0,-100,0);if(w.interact()!==4)throw Error('counter');}
   return encodeSnapshot(w);
  }catch{}
 }
 throw Error('no reachable beetle');
}

export const atCedarwing=(counter=false)=>atInsect(counter,1,1);
export const atAmbermoth=(counter=false)=>atInsect(counter,2,7);

export async function besideCollection(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 if(!restoreSnapshot(w,await atCounterWithGoods(false))||w.donate_fish(4)!==1||!w.enter_cottage())throw Error('cabinet fixture');
 for(let i=0;i<25;i++)w.step(100,0,1);
 for(let i=0;i<20;i++)w.step(0,-100,1);
 if(w.context_hint()!==33)throw Error('not beside collection shelf');
 return encodeSnapshot(w);
}
export async function atOrchardHole(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 if(!restoreSnapshot(w,await atWorkbenchWithTwigs())||w.craft_shovel()!==1)throw Error('orchard tool');
 w.clock_set(2027,1,1,5,0);w.refresh_day();const start=encodeSnapshot(w),candidates=[];
 for(let z=1;z<31;z++)for(let x=1;x<31;x++)if(w.fruit_status(x,z)===1)for(const [dx,dz]of[[1,0],[-1,0],[0,1],[0,-1]]){
  const c=w.cell(x-dx,z-dz);if(c%8&&![1,2,4,8,9,10,11].includes(Math.floor(c/8)))candidates.push([x-dx,z-dz,dx,dz]);
 }
 for(const [x,z,dx,dz]of candidates){
  restoreSnapshot(w,start);try{walkTo(w,x,z,false);w.step(dx*100,dz*100,0);if(w.shake_tree()!==5||w.pickup()!==5)continue;
   walkTo(w,16,16,false);w.step(0,-100,0);w.toggle_shovel();if(w.dig_action()!==1)continue;w.toggle_shovel();
   if(w.plant_preview()===1)return encodeSnapshot(w);
  }catch{}
 }
 throw Error('no orchard site');
}

export async function atCustomFlowerHole(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 if(!restoreSnapshot(w,await atWorkbenchWithTwigs())||w.craft_shovel()!==1)throw Error('garden shovel');
 w.clock_set(2027,1,1,5,0);w.refresh_day();walkTo(w,15,16,false);w.step(0,100,0);
 if(w.tend_garden()!==1||w.tend_garden()!==2)throw Error('garden prep');
 w.clock_set(2027,1,2,5,0);w.refresh_day();if(w.pickup()!==4)throw Error('flower harvest');
 walkTo(w,16,16,false);w.step(0,-100,0);w.toggle_shovel();if(w.dig_action()!==1)throw Error('garden hole');w.toggle_shovel();
 if(w.flower_plant_preview()!==1)throw Error('invalid custom garden target');return encodeSnapshot(w);
}

export async function atLandscapeCounter(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 if(!restoreSnapshot(w,await atCounterWithGoods(true))||w.sell_moonstripe()!==1||w.sell_shell()!==1)throw Error('first landscape funds');
 w.clock_set(2027,1,1,12,0);walkTo(w,16,29,false);w.step(0,100,0);w.toggle_rod();if(w.fish_action()!==2)throw Error('second cast');
 for(let i=0;i<300&&w.fishing_status()!==2;i++)w.step(0,0,0);
 if(w.fish_action()!==4)throw Error('second catch');w.toggle_rod();walkTo(w,13,14,false);w.step(0,-100,0);
 if(w.sell_fish()!==1||Number(w.balance())!==340)throw Error('landscape funds');
 return encodeSnapshot(w);
}
export async function atLandscapeSite(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 if(!restoreSnapshot(w,await atLandscapeCounter())||w.buy_path_permit()!==1)throw Error('permit');
 walkTo(w,16,16,false);w.step(0,-100,0);return encodeSnapshot(w);
}

export async function atBenchSite(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 if(!restoreSnapshot(w,await atLandscapeCounter())||w.buy_bench()!==1)throw Error('bench funds');
 walkTo(w,16,16,false);w.step(0,-100,0);return encodeSnapshot(w);
}

export async function atPlacedBench(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 if(!restoreSnapshot(w,await atBenchSite())||w.place_bench()!==1)throw Error('bench placement');
 return encodeSnapshot(w);
}

export async function atExpansionCounter(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 if(!restoreSnapshot(w,await atLandscapeCounter()))throw Error('expansion funds');
 walkTo(w,16,29,false);w.step(0,100,0);w.toggle_rod();
 for(let i=0;i<2;i++){if(w.fish_action()!==2)throw Error('expansion cast');for(let t=0;t<300&&w.fishing_status()!==2;t++)w.step(0,0,0);if(w.fish_action()!==4)throw Error('expansion catch');}
 w.toggle_rod();walkTo(w,13,14,false);w.step(0,-100,0);
 if(w.sell_fish()!==1||w.sell_fish()!==1||Number(w.balance())!==580)throw Error('expansion funds total');
 return encodeSnapshot(w);
}

export async function atStorageChest(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 if(!restoreSnapshot(w,await atExpansionCounter())||w.buy_cottage_expansion()!==1)throw Error('chest upgrade');
 const cells=[];for(let z=0;z<32;z++)for(let x=0;x<32;x++)if(Math.floor(w.cell(x,z)/8)===3)cells.push([x,z]);
 cells.sort((a,b)=>Math.hypot(a[0]-13,a[1]-14)-Math.hypot(b[0]-13,b[1]-14));
 walkTo(w,...cells[0],false);if(w.pickup()!==1)throw Error('chest shell');
 walkTo(w,13,14,false);w.step(0,-100,0);if(!w.enter_cottage())throw Error('chest entry');
 for(let i=0;i<80;i++)w.step(0,-100,0);
 if(w.context_hint()!==44)throw Error('chest access '+w.room_x()+','+w.room_z());
 return encodeSnapshot(w);
}

export async function atGardenStorageChest(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 if(!restoreSnapshot(w,await atExpansionCounter())||w.buy_cottage_expansion()!==1)throw Error('garden chest upgrade');
 w.clock_set(2027,1,1,12,0);w.refresh_day();walkTo(w,15,16,false);w.step(0,100,0);if(w.tend_garden()!==1||w.tend_garden()!==2)throw Error('garden chest planting '+w.x()+','+w.z());
 w.clock_set(2027,1,2,5,0);w.refresh_day();if(w.pickup()!==4)throw Error('garden chest flower');
 const current=encodeSnapshot(w);if(!restoreSnapshot(w,await atTree(true)))throw Error('fruit tree site');const [x,z,dx,dz]=[Math.floor(w.x()/1000),Math.floor(w.z()/1000),w.facing_x(),w.facing_z()];
 if(!restoreSnapshot(w,current))throw Error('restore garden progress');w.clock_set(2027,1,2,5,0);walkTo(w,x,z,false);w.step(dx*100,dz*100,0);if(w.shake_tree()!==5||w.pickup()!==5)throw Error('garden chest fruit');
 walkTo(w,13,14,false);w.step(0,-100,0);if(!w.enter_cottage())throw Error('garden chest entry');for(let i=0;i<80;i++)w.step(0,-100,0);if(w.context_hint()!==44)throw Error('garden chest access');
 return encodeSnapshot(w);
}

export async function atWildlifeChest(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 if(!restoreSnapshot(w,await atExpansionCounter())||w.buy_cottage_expansion()!==1)throw Error('wildlife chest upgrade');
 walkTo(w,16,29,false);w.step(0,100,0);w.toggle_rod();
 for(const [hour,reel] of [[12,4],[22,6]]){w.clock_set(2027,1,1,hour,0);if(w.fish_action()!==2)throw Error('wildlife chest cast');for(let i=0;i<300&&w.fishing_status()!==2;i++)w.step(0,0,0);if(w.fish_action()!==reel)throw Error('wildlife chest catch');}
 w.toggle_rod();walkTo(w,13,14,false);w.step(0,-100,0);if(!w.enter_cottage())throw Error('wildlife chest entry');for(let i=0;i<80;i++)w.step(0,-100,0);if(w.context_hint()!==44)throw Error('wildlife chest access');return encodeSnapshot(w);
}

export async function atMiraCounter(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 if(!restoreSnapshot(w,await atExpansionCounter())||w.buy_cottage_expansion()!==1)throw Error('neighbor expansion');
 return encodeSnapshot(w);
}
export async function atMira(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 if(!restoreSnapshot(w,await atMiraCounter())||w.invite_mira()!==1)throw Error('neighbor invitation');
 const i=w.mira_site()-1,x=i%32,z=Math.floor(i/32);walkTo(w,x,z+1,false);w.step(0,-100,0);
 if(w.facing_resident()!==2)throw Error('cannot reach Mira');return encodeSnapshot(w);
}

export async function atMiraWithShell(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 if(!restoreSnapshot(w,await atMiraCounter())||w.invite_mira()!==1)throw Error('neighbor invitation');
 const cells=[];for(let z=0;z<32;z++)for(let x=0;x<32;x++)if(Math.floor(w.cell(x,z)/8)===3)cells.push([x,z]);cells.sort((a,b)=>Math.hypot(a[0]-13,a[1]-14)-Math.hypot(b[0]-13,b[1]-14));walkTo(w,...cells[0],false);if(w.pickup()!==1)throw Error('neighbor shell');
 const i=w.mira_site()-1,x=i%32,z=Math.floor(i/32);walkTo(w,x,z+1,false);w.step(0,-100,0);if(w.facing_resident()!==2)throw Error('cannot reach Mira');return encodeSnapshot(w);
}

export async function atMiraWithTwig(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 if(!restoreSnapshot(w,await atMiraCounter())||w.invite_mira()!==1)throw Error('neighbor invitation');
 const current=encodeSnapshot(w);if(!restoreSnapshot(w,await atTree(false)))throw Error('twig tree site');const [x,z,dx,dz]=[Math.floor(w.x()/1000),Math.floor(w.z()/1000),w.facing_x(),w.facing_z()];
 if(!restoreSnapshot(w,current))throw Error('restore Mira progress');w.clock_set(2027,1,2,5,0);w.refresh_day();walkTo(w,x,z,false);w.step(dx*100,dz*100,0);if(w.shake_tree()!==1||w.pickup()!==3)throw Error('errand twig');
 const i=w.mira_site()-1;walkTo(w,i%32,Math.floor(i/32)+1,false);w.step(0,-100,0);if(w.facing_resident()!==2)throw Error('cannot reach Mira with twig');return encodeSnapshot(w);
}

export async function atRockSite(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 if(!restoreSnapshot(w,await atDigSite()))throw Error('rock shovel');w.clock_set(2027,1,1,5,0);w.refresh_day();
 const start=encodeSnapshot(w),candidates=[];
 for(let z=1;z<31;z++)for(let x=1;x<31;x++)if(Math.floor(w.cell(x,z)/8)===2)for(const [dx,dz]of[[1,0],[-1,0],[0,1],[0,-1]]){const c=w.cell(x-dx,z-dz);if(c%8&&![1,2,4,8,9,10,11].includes(Math.floor(c/8)))candidates.push([x-dx,z-dz,dx,dz]);}
 for(const [x,z,dx,dz]of candidates){restoreSnapshot(w,start);try{walkTo(w,x,z,false);w.step(dx*100,dz*100,0);w.toggle_shovel();if(w.context_hint()!==46)continue;w.toggle_shovel();return encodeSnapshot(w);}catch{}}
 throw Error('no reachable rock');
}

export async function atStoneCounter(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 if(!restoreSnapshot(w,await atRockSite()))throw Error('stone counter');w.clock_set(2027,1,1,5,0);w.refresh_day();w.toggle_shovel();
 for(let i=0;i<2;i++){if(w.dig_action()!==10||w.pickup()!==7)throw Error('stone harvest');}w.toggle_shovel();walkTo(w,13,14,false);w.step(0,-100,0);if(w.interact()!==4)throw Error('stone counter approach');return encodeSnapshot(w);
}

export async function atAxeWorkbench(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 if(!restoreSnapshot(w,await atStoneCounter()))throw Error('axe stone fixture');w.clock_set(2027,1,1,5,0);w.refresh_day();
 // Retain the fifth starter twig, then gather two renewable branches on distinct tree sites.
 const trees=[];for(let z=1;z<31;z++)for(let x=1;x<31;x++)if(Math.floor(w.cell(x,z)/8)===1&&w.fruit_status(x,z)===0)for(const [dx,dz]of[[1,0],[-1,0],[0,1],[0,-1]]){const c=w.cell(x-dx,z-dz);if(c%8&&![1,2,4,8,9,10,11].includes(Math.floor(c/8)))trees.push([x-dx,z-dz,dx,dz]);}
 for(const [x,z,dx,dz]of trees){if(w.twigs()>=3)break;const start=encodeSnapshot(w);try{walkTo(w,x,z,false);w.step(dx*100,dz*100,0);if(w.shake_tree()===1&&w.pickup()===3)continue;}catch{}restoreSnapshot(w,start);}
 if(w.twigs()<3)throw Error('axe twig materials');walkTo(w,13,14,false);w.step(0,-100,0);if(w.axe_preview()!==1)throw Error('axe recipe');return encodeSnapshot(w);
}
export async function atWoodSite(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 if(!restoreSnapshot(w,await atAxeWorkbench())||w.craft_axe()!==1)throw Error('axe craft');
 const current=encodeSnapshot(w);if(!restoreSnapshot(w,await atTree(false)))throw Error('wood tree');const [x,z,dx,dz]=[Math.floor(w.x()/1000),Math.floor(w.z()/1000),w.facing_x(),w.facing_z()];if(!restoreSnapshot(w,current))throw Error('axe restore');
 w.clock_set(2027,1,1,5,0);w.refresh_day();walkTo(w,x,z,false);w.step(dx*100,dz*100,0);w.toggle_axe();if(w.wood_action()!==1)throw Error('wood strike');w.toggle_axe();return encodeSnapshot(w);
}

export async function atWoodCounter(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 if(!restoreSnapshot(w,await atWoodSite())||w.pickup()!==8)throw Error('wood pickup');w.clock_set(2027,1,1,5,0);w.refresh_day();w.toggle_axe();if(w.wood_action()!==1||w.pickup()!==8)throw Error('wood second harvest');w.toggle_axe();walkTo(w,13,14,false);w.step(0,-100,0);if(w.interact()!==4)throw Error('wood counter');return encodeSnapshot(w);
}

export async function atLanternWorkbench(placed=false){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 if(!restoreSnapshot(w,await atWoodSite())||w.pickup()!==8)throw Error('lantern wood');
 w.clock_set(2027,1,1,5,0);w.refresh_day();w.toggle_axe();for(let i=0;i<2;i++){if(w.wood_action()!==1||w.pickup()!==8)throw Error('lantern wood harvest');}w.toggle_axe();
 const current=encodeSnapshot(w);if(!restoreSnapshot(w,await atRockSite()))throw Error('lantern rock site');const [x,z,dx,dz]=[Math.floor(w.x()/1000),Math.floor(w.z()/1000),w.facing_x(),w.facing_z()];
 if(!restoreSnapshot(w,current))throw Error('lantern progress');walkTo(w,x,z,false);w.step(dx*100,dz*100,0);w.toggle_shovel();if(w.dig_action()!==10||w.pickup()!==7)throw Error('lantern stone');w.toggle_shovel();
 walkTo(w,13,14,false);w.step(0,-100,0);if(w.lantern_preview()!==1)throw Error('lantern recipe');
 if(placed){if(w.craft_lantern()!==1)throw Error('lantern craft');walkTo(w,16,16,false);for(let i=0;i<5;i++)w.step(0,100,0);w.step(0,-100,0);if(w.context_hint()!==0)throw Error('lantern placement site');}
 return encodeSnapshot(w);
}

export async function atFurnishedExpansionCounter(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 if(!restoreSnapshot(w,await atExpansionCounter()))throw Error('expansion funds');
 const cells=[];for(let z=0;z<32;z++)for(let x=0;x<32;x++)if(Math.floor(w.cell(x,z)/8)===3)cells.push([x,z]);
 cells.sort((a,b)=>Math.hypot(a[0]-13,a[1]-14)-Math.hypot(b[0]-13,b[1]-14));
 walkTo(w,...cells[0],false);if(w.pickup()!==1)throw Error('additional shell');
 walkTo(w,13,14,false);w.step(0,-100,0);
 if(w.sell_shell()!==1||w.balance()!==620n||w.buy_side_table()!==1||!w.enter_cottage())throw Error('furnished expansion funds');
 if(w.change_side_table(1,6)!==1||!w.leave_cottage())throw Error('table overlaps future chest');
 return encodeSnapshot(w);
}

export async function atCultivarParent(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 w.reset(42);w.clock_set(2027,1,1,5,0);w.refresh_day();walkTo(w,14,16,false);w.step(0,100,0);
 if(w.plant_cultivar(0)!==1||w.tend_garden()!==2)throw Error('coral parent');
 walkTo(w,17,16,false);w.step(0,100,0);
 if(w.context_hint()!==8)throw Error('cream parent bed');
 return encodeSnapshot(w);
}

export async function atCareLastShell(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 if(!restoreSnapshot(w,await atTree(false)))throw Error('care tree fixture');
 w.clock_set(2027,1,1,5,0);w.refresh_day();
 if(w.care_word()!==1||w.shake_tree()!==1||w.pickup()!==3)throw Error('care branch');
 walkTo(w,18,15);w.step(0,-100,0);if(w.greet_alder()!==1)throw Error('care greeting');
 let visited=0;
 for(let z=0;z<32;z++)for(let x=0;x<32;x++)if(Math.floor(w.cell(x,z)/8)===3){
  const before=encodeSnapshot(w);
  try{walkTo(w,x,z);if(Math.floor(w.cell(Math.floor(w.x()/1000),Math.floor(w.z()/1000))/8)!==3)throw Error('care shell position');}
  catch{restoreSnapshot(w,before);continue;}
  if(visited===1){if(w.care_word()!==209)throw Error('care ready progress '+w.care_word());return encodeSnapshot(w);}
  if(w.pickup()!==1)throw Error('care shell pickup');visited++;
 }
 throw Error('Two reachable shells required');
}

export async function atFenceSite(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 if(!restoreSnapshot(w,await atExpansionCounter())||w.buy_fence_kit()!==1)throw Error('fence purchase');
 walkTo(w,16,16,false);w.step(0,-100,0);const target=w.fence_target();
 if(w.fence_preview(target,0,1)!==1)throw Error('fence site unavailable '+target+' '+w.x()+','+w.z());
 return encodeSnapshot(w);
}

export async function atCopperwakeCounter(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 if(!restoreSnapshot(w,await atShoreWithRod()))throw Error('copperwake rod');
 w.clock_set(2027,6,1,5,30);w.refresh_day();if(w.toggle_rod()!==1)throw Error('rod');
 for(let i=0;i<2;i++){if(w.fish_action()!==2)throw Error('copperwake cast');for(let t=0;t<300&&w.fishing_status()!==2;t++)w.step(0,0,0);if(w.fish_action()!==7)throw Error('copperwake catch');}
 w.toggle_rod();walkTo(w,13,14,false);w.step(0,-100,0);if(w.interact()!==4)throw Error('copperwake counter');
 return encodeSnapshot(w);
}

export async function atCopperwakeShore(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 if(!restoreSnapshot(w,await atCopperwakeCounter()))throw Error('copperwake shore');
 walkTo(w,16,29,false);w.step(0,100,0);return encodeSnapshot(w);
}
export async function atCopperwakeChest(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 if(!restoreSnapshot(w,await atExpansionCounter())||w.buy_cottage_expansion()!==1)throw Error('copperwake chest expansion');
 walkTo(w,16,29,false);w.step(0,100,0);w.clock_set(2027,6,1,5,30);w.refresh_day();w.toggle_rod();
 if(w.fish_action()!==2)throw Error('chest cast');for(let t=0;t<300&&w.fishing_status()!==2;t++)w.step(0,0,0);if(w.fish_action()!==7)throw Error('chest catch');
 w.toggle_rod();walkTo(w,13,14,false);w.step(0,-100,0);if(!w.enter_cottage())throw Error('chest entrance');
 for(let i=0;i<80;i++)w.step(0,-100,0);if(w.context_hint()!==44)throw Error('chest reach');return encodeSnapshot(w);
}

// A real route through the shared movement API, with three prior reviewed stamps.
export async function atFinalTrailStation(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 w.reset(42);w.clock_set(2027,1,2,12,0);w.refresh_day();
 for(let station=1;station<=4;station++){
  const tile=w.trail_station_tile(station)-1;walkTo(w,tile%32,Math.floor(tile/32));
  if(w.trail_review_word(1)!==station)throw Error('Trail station not reached');
  if(station<4&&w.trail_stamp(20270102,station)!==1)throw Error('Trail stamp failed');
 }
 return encodeSnapshot(w);
}

export async function atTrailGallery(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 if(!restoreSnapshot(w,await atFinalTrailStation()))throw Error('trail fixture');
 w.clock_set(2027,1,2,12,0);if(w.trail_stamp(20270102,4)!==2)throw Error('gallery badge not earned');
 walkTo(w,13,14);w.step(0,-100,0);
 if(!w.enter_cottage())throw Error('gallery cottage not reached');
 return encodeSnapshot(w);
}

export async function atNorthlightPier(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 if(!restoreSnapshot(w,await atExpansionCounter())||w.build_pier()!==1)throw Error('pier purchase');
 walkTo(w,15,1,false);w.step(0,-100,0);
 if(Math.floor(w.x()/1000)!==15||Math.floor(w.z()/1000)!==1)throw Error('pier approach');
 return encodeSnapshot(w);
}

export async function atFishingPennantGallery(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const ready=(await readFile(new URL('../tests/fixtures/catch-day-ready.hex',import.meta.url),'utf8')).trim();
 if(!restoreSnapshot(w,ready))throw Error('catch day fixture');
 w.clock_set(2027,1,17,12,0);if(w.catch_day_claim(20270117)!==1)throw Error('pennant not earned');
 if(w.equipped())w.toggle_rod();
 // Walk off the actual pier and onto the beach before taking the usual island path.
 for(let i=0;i<22;i++)w.step(0,100,0);
 if(Math.floor(w.z()/1000)!==1)throw Error('failed to walk off pier onto shore');
 walkTo(w,13,14);w.step(0,-100,0);
 if(!w.enter_cottage())throw Error('pennant cottage not reached');
 return encodeSnapshot(w);
}

export async function atStorageUpgradeCounter(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const old=(await readFile(new URL('../tests/fixtures/dw51-earned-milestones.hex',import.meta.url),'utf8')).trim();
 if(!restoreSnapshot(w,old))throw Error('storage upgrade fixture');
 days:for(let day=1;day<=31;day++){
  w.clock_set(2027,1,day,5,0);w.refresh_day();
  for(let z=0;z<32;z++)for(let x=0;x<32;x++){
   if(Math.floor(w.cell(x,z)/8)!==3)continue;
   walkTo(w,x,z);if(w.pickup()!==1)throw Error('storage upgrade shell pickup');
   if(w.shells()===120)break days;
  }
 }
 if(w.shells()!==120)throw Error('storage upgrade shell goal');
 walkTo(w,13,14);w.step(0,-100,0);if(w.interact()!==4)throw Error('storage upgrade counter');
 return encodeSnapshot(w);
}

export async function atMatureTransplantTree(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 if(!restoreSnapshot(w,await atOrchardHole())||w.plant_fruit()!==1)throw Error('plant mature fixture');
 w.clock_set(2027,1,4,5,0);w.refresh_day();if(w.orchard_stage(16,15)!==4||w.shake_tree()!==5||w.pickup()!==5)throw Error('grown fruit fixture');
 w.clock_set(2027,1,7,5,0);w.refresh_day();if(w.toggle_shovel()!==1||w.context_hint()!==55)throw Error('mature transplant setup');
 return encodeSnapshot(w);
}

export async function beforeMiraPortrait(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 if(!restoreSnapshot(w,await atMira()))throw Error('Mira portrait setup');
 for(let day=1;day<=11;day++){w.clock_set(2027,2,day,5,0);w.refresh_day();if(w.greet_mira()!==1||w.greet_mira()!==2)throw Error('independent daily greeting');}
 if(w.mira_friendship()!==11||w.friendship_mementos()!==0)throw Error('portrait not yet earned');
 return encodeSnapshot(w);
}

export async function atMiraPortraitGallery(){
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 if(!restoreSnapshot(w,await beforeMiraPortrait()))throw Error('portrait gallery setup');
 w.clock_set(2027,2,12,12,0);w.refresh_day();if(w.greet_mira()!==1||w.friendship_mementos()!==2)throw Error('portrait earning');
 walkTo(w,13,14,false);w.step(0,-100,0);if(!w.enter_cottage())throw Error('portrait cottage');
 return encodeSnapshot(w);
}

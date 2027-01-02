import {test} from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {project,inputVector} from '../src/world.js';
test('camera keeps explorer centered and moves ground by camera translation',()=>{
 assert.ok(Math.abs(project(16,16,0,16,16,1000,700)[1]-420)<1e-9);
 assert.ok(project(17,16,0,16,16,1000,700)[0]>500);
 assert.ok(project(16,15,0,16,16,1000,700)[1]<420);
 assert.ok(project(16,16,1,16,16,1000,700)[1]<420);
 assert.ok(project(16,16,0,17,16,1000,700)[0]<500);
});
test('keyboard, touch, controller and release',()=>{
 assert.deepEqual(inputVector(new Set(['d','w','shift']),[0,0]),[100,-100,true]);
 assert.deepEqual(inputVector(new Set(['d','a']),[0,0]),[0,0,false]);
 assert.deepEqual(inputVector(new Set(),[-100,0]),[-100,0,false]);
 assert.deepEqual(inputVector(new Set(),[0,0],{axes:[.08,-.8],buttons:[{}, {pressed:true}]}),[0,-80,true]);
 assert.deepEqual(inputVector(new Set(),[0,0]),[0,0,false]);
});
test('compiled shared Rust engine deterministic reset and movement',async()=>{
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const replay=()=>{w.reset(42);for(let i=0;i<500;i++)w.step(i<250?100:-100,i%2?100:0,0);return [w.x(),w.z(),w.shells()];};
 assert.deepEqual(replay(),replay());
 w.reset(42);assert.equal(w.x(),16500);w.step(100,0,0);assert.equal(w.x(),16560);
 assert.equal(w.cell(-1,0),0);
});
test('local save is exact and damaged snapshots cannot replace state',async()=>{
 const {encodeSnapshot,restoreSnapshot}=await import('../src/save.js');
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 w.reset(42);w.step(100,0,1);const saved=encodeSnapshot(w),old=w.x();
 w.reset(7);
 assert.equal(restoreSnapshot(w,saved),true);assert.equal(w.x(),old);
 for(const bad of [null,'',saved.slice(0,-4),saved.replace(/^../,'zz'),saved.replace(/^../,'00')]){
  assert.equal(restoreSnapshot(w,bad),false);assert.equal(w.x(),old);
 }
});

test('camera modes, portrait geometry, and time-correct follow',async()=>{
 const {VIEWS,nextView,viewUnit,follow,project}=await import('../src/camera.js');
 assert.equal(nextView(2),0);assert.equal(nextView(0),1);
 for(const view of VIEWS){
  assert.deepEqual(project(5,5,0,5,5,390,844,view).slice(0,2),[195,506.4]);
  const rows=Array.from({length:view.far+15},(_,i)=>project(5,5+i-view.far,0,5,5,1000,700,view)[1]);
  for(let i=1;i<rows.length;i++)assert.ok(rows[i]>rows[i-1],view.id+' '+i);
 }
 assert.ok(viewUnit(390,844)>390/19);
 const a=follow(0,10,100);let b=0;for(let i=0;i<5;i++)b=follow(b,10,20);
 assert.ok(Math.abs(a-b)<1e-9);
 assert.equal(follow(9.999999,10,5),10);
 assert.equal(follow(0,10,-10),0);
 assert.notDeepEqual(project(7,8,0,5,5,1000,700,VIEWS[0]),project(7,8,0,5,5,1000,700,VIEWS[1]));
});
test('input source arbitration and controller reconnect require neutral',async()=>{
 const {InputGate,inputVector}=await import('../src/input.js');
 const held={id:'test',index:0,axes:[.9,0],buttons:[{pressed:true}]};
 const released={...held,axes:[0,0],buttons:[{pressed:false}]};
 const gate=new InputGate();assert.equal(gate.read(held),null);
 assert.equal(gate.read(released),null);assert.equal(gate.read(held),held);
 gate.reset();assert.equal(gate.read(held),null);gate.read(released);
 assert.equal(gate.read({...held,index:1}),null);assert.equal(gate.read(null),null);
 assert.deepEqual(inputVector(new Set(['a','d']),[100,0],held),[0,0,false]);
 assert.deepEqual(inputVector(new Set(['w']),[100,0],held),[0,-100,false]);
 assert.deepEqual(inputVector(new Set(),[200,-200],held),[100,-100,false]);
 assert.deepEqual(inputVector(new Set(),[0,0],{axes:[Infinity,NaN]}),[0,0,false]);
});
test('map sectors clamp safely and terrain colors follow encoded Rust cells',async()=>{
 const {sector,terrainColor}=await import('../src/map.js');
 assert.equal(sector(16500,16500),'C3');
 assert.equal(sector(0,0),'A1');assert.equal(sector(7999,8000),'A2');
 assert.equal(sector(-1,90000),'A4');
 assert.equal(terrainColor(0),'#9bcace');
 assert.equal(terrainColor(1+3*8),'#efd39a');
 assert.equal(terrainColor(2+4*8),'#7fad6c');
});
test('WASM exposes the actual facing direction after input release and snapshot restoration',async()=>{
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const {encodeSnapshot,restoreSnapshot}=await import('../src/save.js');
 w.reset(42);w.step(0,-100,0);
 assert.deepEqual([w.facing_x(),w.facing_z()],[0,-1]);
 w.step(0,0,0);const save=encodeSnapshot(w);w.reset(42);
 assert.equal(restoreSnapshot(w,save),true);
 assert.deepEqual([w.facing_x(),w.facing_z()],[0,-1]);
});
test('render gate skips unchanged frames and reacts to each visual state field',async()=>{
 const {FrameGate}=await import('../src/frame-gate.js');
 const gate=new FrameGate(),state=[1,2,3,4,5,6,7,8,9,10,11];
 assert.equal(gate.dirty(...state),true);
 assert.equal(gate.dirty(...state),false);
 for(let i=0;i<state.length;i++){state[i]++;assert.equal(gate.dirty(...state),true);assert.equal(gate.dirty(...state),false);}
});
test('real v0.10 snapshot loads into mixed-item inventory and migrates without changing position',async()=>{
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const {restoreSnapshot,encodeSnapshot}=await import('../src/save.js');
 const old=(await readFile(new URL('./fixtures/v0.10-save.hex',import.meta.url),'utf8')).trim();
 assert.equal(old.slice(0,8),'44573031');assert.equal(restoreSnapshot(w,old),true);
 const upgraded=encodeSnapshot(w);assert.equal(upgraded.slice(0,8),'44573733');assert.equal(upgraded.slice(8,52),old.slice(8,52));
 assert.equal(w.collected_count(),0);
});
test('original terrain coloring is deterministic, and foam only follows sea edges',async()=>{
 const {tileHash,groundColor,shoreEdges,groundCache}=await import('../src/terrain-art.js');
 assert.equal(tileHash(-9,4),tileHash(-9,4));assert.notEqual(tileHash(-9,4),tileHash(-8,4));
 assert.match(groundColor(1,4,8),/^#[0-9a-f]{6}$/);assert.notEqual(groundColor(1,4,8),groundColor(2,4,8));
 const got=[];shoreEdges(5,5,(x,z)=>x===4||z===6?0:1,(...edge)=>got.push(edge));
 assert.deepEqual(got,[[6,6,5,6,0,1],[5,6,5,5,-1,0]]);
 let calls=0;const cached=groundCache({cell(x,z){calls++;return (x+z)%3;}},3);assert.equal(calls,9);assert.equal(cached(1,1),2);assert.equal(cached(-1,0),0);assert.equal(cached(3,0),0);assert.equal(calls,9);
});
test('device-local civil time is validated and supplied to Rust without UTC conversion',async()=>{
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const {updateClock,civilParts,clockLabel}=await import('../src/calendar.js');
 const d=new Date(2027,5,3,19,7),el={textContent:''};
 assert.deepEqual(civilParts(d),[2027,6,3,19,7]);assert.equal(updateClock(w,el,d),true);
 assert.equal(el.textContent,'Jun 3, 2027 · 19:07 · Summer · Dusk');
 assert.equal(updateClock(w,el,new Date(NaN)),false);assert.equal(clockLabel(20270101,0),'Jan 1, 2027 · 00:00');
});

test('lighting variants have distinct palettes, readable day, and evening cottage warmth',async()=>{
 const {lightPalette}=await import('../src/light.js');
 assert.equal(lightPalette(2).tint,null);assert.equal(lightPalette(0).lamp,true);assert.equal(lightPalette(3).lamp,true);assert.equal(lightPalette(1).lamp,false);
 assert.equal(new Set([0,1,2,3].map(n=>lightPalette(n).sky[0])).size,4);
 assert.equal(lightPalette(99),lightPalette(2));
});

test('each northern season has distinct grass and canopy colors while sand stays stable',async()=>{
 const {groundColor,seasonalTree}=await import('../src/terrain-art.js');
 assert.equal(new Set([0,1,2,3].map(season=>groundColor(2,8,8,season))).size,4);
 assert.equal(new Set([0,1,2,3].map(season=>groundColor(1,8,8,season))).size,1);
 assert.equal(new Set([0,1,2,3].map(season=>seasonalTree(season).accent)).size,4);
 assert.equal(seasonalTree(99),seasonalTree(2));
});
test('seeded weather is stable within its interval, and winter alone can snow',async()=>{
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const {WEATHER,weatherTint}=await import('../src/weather.js');
 w.reset(42);const found=new Set();
 for(const m of [1,7])for(let d=1;d<=28;d++)for(let h=0;h<24;h+=3){
  w.clock_set(2027,m,d,h,0);const kind=w.clock_weather();found.add(kind);
  w.clock_set(2027,m,d,h+2,59);assert.equal(w.clock_weather(),kind);
  assert.notEqual(WEATHER[kind],m===1?'Rain':'Snow');
 }
 assert.equal(found.size,4);assert.equal(weatherTint(0),null);assert.ok(weatherTint(2));
});

test('authentic DW06 sold and retained shell fixture survives daily refresh and legacy migration',async()=>{
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const {restoreSnapshot,encodeSnapshot}=await import('../src/save.js');
 const old=(await readFile(new URL('./fixtures/v0.22-sold-retained.hex',import.meta.url),'utf8')).trim();
 assert.equal(old.slice(0,8),'44573036');assert.equal(restoreSnapshot(w,old),true);assert.equal(w.shells(),1);assert.equal(w.balance(),40n);assert.equal(w.fish_caught(),1);
 w.clock_set(2027,1,1,4,59);assert.equal(w.refresh_day(),1);assert.equal(w.gameplay_day(),20261231);assert.equal(w.pickup(),0);
 w.clock_set(2027,1,1,5,0);assert.equal(w.refresh_day(),1);assert.equal(w.shells(),1);assert.equal(w.balance(),40n);
 assert.equal(w.pickup(),1);assert.equal(w.shells(),2);const saved=encodeSnapshot(w);assert.equal(restoreSnapshot(w,saved),true);
 assert.equal(w.refresh_day(),0);assert.equal(w.pickup(),0);assert.equal(w.shells(),2);assert.equal(w.balance(),40n);
 w.clock_set(2027,1,1,4,0);assert.equal(w.refresh_day(),0);assert.equal(w.gameplay_day(),20270101);
});
test('staged backup validation never changes live state and invalid imports remain rejected',async()=>{
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const {validateSnapshot,restoreSnapshot,encodeSnapshot}=await import('../src/save.js');
 w.reset(42);const old=encodeSnapshot(w);w.step(100,0,1);const moved=w.x();
 assert.equal(validateSnapshot(w,old),true);assert.equal(w.x(),moved);
 assert.equal(validateSnapshot(w,'00'),false);assert.equal(w.x(),moved);
 assert.equal(restoreSnapshot(w,old),true);assert.equal(w.x(),16500);
});

test('controller tool cycling is edge triggered, accepts either direction, and ignores both buttons',async()=>{
 const {ToolCycleGate}=await import('../src/input.js');
 const gate=new ToolCycleGate(),pad=(left,right)=>({buttons:Array.from({length:16},(_,i)=>({pressed:i===14?left:i===15?right:false}))});
 assert.equal(gate.read(pad(false,true)),1);assert.equal(gate.read(pad(false,true)),0);
 assert.equal(gate.read(pad(true,true)),0);assert.equal(gate.read(pad(true,false)),0);
 assert.equal(gate.read(null),0);assert.equal(gate.read(pad(true,false)),-1);
 gate.reset();assert.equal(gate.read(pad(false,true)),1);
});

test('original 3D geometry is deterministic, finite, and contains world features',async()=>{
 const {buildIslandMesh,buildExplorerMesh}=await import('../src/scene-3d.js');
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const a=buildIslandMesh(w,1),b=buildIslandMesh(w,1),avatar=buildExplorerMesh();
 assert.deepEqual(a,b);assert.equal(a.length%18,0);assert.ok(a.length>42*42*36);assert.ok(a.every(Number.isFinite));
 assert.ok(avatar.length>0&&avatar.length%18===0);assert.notDeepEqual(a,buildIslandMesh(w,3));
});

test('3D held tool and fishing-line meshes are original finite geometry',async()=>{
 const {buildExplorerMesh,buildFishingMesh}=await import('../src/scene-3d.js');
 const hands=buildExplorerMesh(),rod=buildExplorerMesh(1),can=buildExplorerMesh(2);
 assert.ok(rod.length>hands.length&&can.length>hands.length);assert.notDeepEqual(rod,can);
 const w={fishing_status:()=>0};assert.equal(buildFishingMesh(w).length,0);
 Object.assign(w,{fishing_status:()=>1,facing_x:()=>0,facing_z:()=>1,x:()=>16500,z:()=>29500,fishing_x:()=>16500,fishing_z:()=>32500});
 const cast=buildFishingMesh(w);assert.ok(cast.length>0&&cast.every(Number.isFinite));w.fishing_status=()=>2;assert.notDeepEqual(cast,buildFishingMesh(w));
});

test('rounded canopy and explorer geometry stay bounded across seasons',async()=>{
 const {buildIslandMesh,buildExplorerMesh}=await import('../src/scene-3d.js');
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 for(let season=0;season<4;season++){
  const mesh=buildIslandMesh(w,season);assert.ok(mesh.length/6<120000);
  assert.ok(mesh.every(Number.isFinite));
  let shadowVertices=0;
  for(let i=1;i<mesh.length;i+=6)if(Math.abs(mesh[i]-.022)<.000001)shadowVertices++;
  assert.ok(shadowVertices>=36);
 }
 const actor=buildExplorerMesh();
 assert.ok(actor.length/6<2000);
 assert.ok(actor.every(Number.isFinite));
});

test('3D forecast light and haze are deterministic, bounded and phase-sensitive',async()=>{
 const {islandAtmosphere}=await import('../src/atmosphere-3d.js');
 for(let phase=0;phase<4;phase++)for(let weather=0;weather<4;weather++){
  const a=islandAtmosphere(phase,weather);assert.deepEqual(a,islandAtmosphere(phase,weather));
  assert.ok([a.ambient,a.haze,a.skyBlend,...a.fog].every(v=>v>=0&&v<=1));
 }
 assert.ok(islandAtmosphere(2,2).haze>islandAtmosphere(2,0).haze);
 assert.ok(islandAtmosphere(0,0).ambient<islandAtmosphere(2,0).ambient);
 assert.deepEqual(islandAtmosphere(-1,-1),islandAtmosphere(2,0));
});

test('genuine DW18 fruit gift migrates into the current schema without granting another gift',async()=>{
 const {restoreSnapshot,encodeSnapshot}=await import('../src/save.js');
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const old=(await readFile(new URL('./fixtures/dw18-fruit-gift.hex',import.meta.url),'utf8')).trim();
 assert.equal(old.slice(0,8),'44573138');assert.equal(old.length,2028);
 assert.ok(restoreSnapshot(w,old));w.clock_set(2027,1,1,5,0);w.refresh_day();
 assert.equal(w.alder_friendship(),4);assert.equal(w.fruit_count(),0);assert.equal(w.gift_alder_flower(),2);
 const migrated=encodeSnapshot(w);assert.equal(migrated.slice(0,8),'44573733');assert.equal(migrated.length,5974);assert.ok(restoreSnapshot(w,migrated));
});

test('real DW19 flower gift migrates into the current schema with no shovel or holes',async()=>{
 const {restoreSnapshot,encodeSnapshot}=await import('../src/save.js');
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const old=(await readFile(new URL('./fixtures/dw19-flower-gift.hex',import.meta.url),'utf8')).trim();
 assert.equal(old.slice(0,8),'44573139');assert.equal(old.length,2036);assert.ok(restoreSnapshot(w,old));
 assert.equal(w.alder_friendship(),5);assert.equal(w.flower_count(),0);assert.equal(w.has_shovel(),0);assert.equal(w.hole_at(16,15),0);
 assert.equal(encodeSnapshot(w).length,5974);
});

test('genuine DW20 hole and shovel migrate into the current schema without adding fossils',async()=>{
 const {restoreSnapshot,encodeSnapshot}=await import('../src/save.js');
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const old=(await readFile(new URL('./fixtures/dw20-shovel-hole.hex',import.meta.url),'utf8')).trim();
 assert.equal(old.slice(0,8),'44573230');assert.equal(old.length,2294);assert.ok(restoreSnapshot(w,old));
 assert.equal(w.has_shovel(),1);assert.equal(w.hole_at(16,15),1);assert.equal(w.fossil_count(),0);assert.equal(encodeSnapshot(w).length,5974);
});

test('real DW21 fossil counter save migrates into the current schema then donates exactly once',async()=>{
 const {restoreSnapshot,encodeSnapshot}=await import('../src/save.js');
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const old=(await readFile(new URL('./fixtures/dw21-fossil-counter.hex',import.meta.url),'utf8')).trim();
 assert.equal(old.slice(0,8),'44573231');assert.equal(old.length,2566);assert.ok(restoreSnapshot(w,old));
 assert.equal(w.fossils_gathered(),1);assert.equal(w.fossil_count(),1);assert.equal(w.fossil_donated(),0);
 assert.equal(w.donate_fossil(),1);assert.equal(w.donate_fossil(),4);
 assert.ok(restoreSnapshot(w,encodeSnapshot(w)));assert.equal(w.fossil_count(),0);assert.equal(w.fossil_donated(),1);
});

test('genuine DW22 fossil donation migrates without inventing insect captures',async()=>{
 const {restoreSnapshot,encodeSnapshot}=await import('../src/save.js');
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const old=(await readFile(new URL('./fixtures/dw22-donation.hex',import.meta.url),'utf8')).trim();
 assert.equal(old.slice(0,8),'44573232');assert.equal(old.length,2568);assert.ok(restoreSnapshot(w,old));
 assert.equal(w.fossil_donated(),1);assert.equal(w.has_net(),0);assert.equal(w.insect_count(),0);assert.equal(encodeSnapshot(w).length,5974);
});

test('genuine DW23 captured beetle migrates, then donates without granting coins',async()=>{
 const {restoreSnapshot,encodeSnapshot}=await import('../src/save.js');
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const old=(await readFile(new URL('./fixtures/dw23-beetle-counter.hex',import.meta.url),'utf8')).trim();
 assert.equal(old.slice(0,8),'44573233');assert.equal(old.length,2842);assert.ok(restoreSnapshot(w,old));
 assert.equal(w.insect_count(),1);assert.equal(w.insect_donated(),0);assert.equal(w.donate_insect(),1);assert.equal(w.donate_insect(),4);
 assert.ok(restoreSnapshot(w,encodeSnapshot(w)));assert.equal(w.insect_count(),0);assert.equal(w.insects_caught(),1);assert.equal(w.insect_donated(),1);
});

test('genuine DW24 beetle donation migrates without inventing frightened wildlife',async()=>{
 const {restoreSnapshot,encodeSnapshot}=await import('../src/save.js');
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const old=(await readFile(new URL('./fixtures/dw24-insect-donation.hex',import.meta.url),'utf8')).trim();
 assert.equal(old.slice(0,8),'44573234');assert.equal(old.length,2852);assert.ok(restoreSnapshot(w,old));
 assert.equal(w.insect_donated(),1);assert.equal(w.insects_caught(),1);assert.equal(w.insect_fled_count(),0);assert.equal(encodeSnapshot(w).length,5974);
});

test('genuine DW25 cedarwing capture migrates to separate seasonal insect ledgers',async()=>{
 const {restoreSnapshot,encodeSnapshot}=await import('../src/save.js');
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const old=(await readFile(new URL('./fixtures/dw25-cedarwing.hex',import.meta.url),'utf8')).trim();
 assert.equal(old.slice(0,8),'44573235');assert.equal(old.length,3108);assert.ok(restoreSnapshot(w,old));
 assert.equal(w.insects_caught(),1);assert.equal(w.insect_count(),1);assert.equal(w.moths_caught(),0);assert.equal(w.moth_count(),0);assert.equal(encodeSnapshot(w).length,5974);
});

test('genuine DW26 moth save migrates and retains one unique collection donation',async()=>{
 const {restoreSnapshot,encodeSnapshot}=await import('../src/save.js');
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const old=(await readFile(new URL('./fixtures/dw26-moth-counter.hex',import.meta.url),'utf8')).trim();
 assert.equal(old.slice(0,8),'44573236');assert.equal(old.length,3124);assert.ok(restoreSnapshot(w,old));assert.equal(w.moth_count(),1);
 assert.equal(w.donate_moth(),1);assert.equal(w.donate_moth(),4);assert.ok(restoreSnapshot(w,encodeSnapshot(w)));assert.equal(w.moth_donated(),1);assert.equal(w.insects_caught(),0);
});

test('genuine DW27 moth donation migrates without inventing aquarium specimens',async()=>{
 const {restoreSnapshot,encodeSnapshot}=await import('../src/save.js');
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const old=(await readFile(new URL('./fixtures/dw27-moth-donation.hex',import.meta.url),'utf8')).trim();
 assert.equal(old.slice(0,8),'44573237');assert.equal(old.length,3134);assert.ok(restoreSnapshot(w,old));
 assert.equal(w.moth_donated(),1);assert.equal(w.fish_donated(4),0);assert.equal(w.fish_donated(5),0);assert.equal(encodeSnapshot(w).length,5974);
});

test('genuine DW28 fish collection snapshot migrates without inventing planted trees',async()=>{
 const {restoreSnapshot,encodeSnapshot}=await import('../src/save.js');
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const old=(await readFile(new URL('./fixtures/dw28-fish-donation.hex',import.meta.url),'utf8')).trim();
 assert.equal(old.slice(0,8),'44573238');assert.equal(old.length,3136);assert.ok(restoreSnapshot(w,old));assert.equal(w.fish_donated(4),1);assert.equal(w.fruit_planted(),0);assert.equal(encodeSnapshot(w).length,5974);
});

test('genuine DW29 growing orchard migrates with no potted sapling',async()=>{
 const {restoreSnapshot,encodeSnapshot}=await import('../src/save.js');
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const old=(await readFile(new URL('./fixtures/dw29-sapling.hex',import.meta.url),'utf8')).trim();
 assert.equal(old.slice(0,8),'44573239');assert.equal(old.length,3272);assert.ok(restoreSnapshot(w,old));
 assert.equal(w.orchard_stage(16,15),1);assert.equal(w.potted_stage(),0);assert.equal(w.fruit_planted(),1);assert.equal(encodeSnapshot(w).length,5974);
});

test('genuine DW30 carried sapling migrates without creating a garden bed',async()=>{
 const {restoreSnapshot,encodeSnapshot}=await import('../src/save.js');
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const old=(await readFile(new URL('./fixtures/dw30-potted.hex',import.meta.url),'utf8')).trim();
 assert.equal(old.slice(0,8),'44573330');assert.equal(old.length,3274);assert.ok(restoreSnapshot(w,old));
 assert.equal(w.fruit_planted(),1);assert.equal(w.potted_stage(),1);assert.equal(w.flowers_planted(),0);assert.equal(encodeSnapshot(w).length,5974);
});

test('genuine DW31 custom bed migrates with the active bed count intact',async()=>{
 const {restoreSnapshot,encodeSnapshot}=await import('../src/save.js');
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const old=(await readFile(new URL('./fixtures/dw31-custom-bed.hex',import.meta.url),'utf8')).trim();
 assert.equal(old.slice(0,8),'44573331');assert.equal(old.length,3346);assert.ok(restoreSnapshot(w,old));assert.equal(w.custom_bed_count(),1);assert.equal(w.flowers_planted(),1);assert.equal(encodeSnapshot(w).length,5974);
});

test('genuine DW32 cleared bed migrates without granting a landscape permit',async()=>{
 const {restoreSnapshot,encodeSnapshot}=await import('../src/save.js');
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const old=(await readFile(new URL('./fixtures/dw32-removed-bed.hex',import.meta.url),'utf8')).trim();
 assert.equal(old.slice(0,8),'44573332');assert.equal(old.length,3354);assert.ok(restoreSnapshot(w,old));
 assert.equal(w.flowers_planted(),1);assert.equal(w.custom_bed_count(),0);assert.equal(w.path_permit(),0);assert.equal(encodeSnapshot(w).length,5974);
});

test('genuine DW33 packed-earth path migrates to two-plane material map unchanged',async()=>{
 const {restoreSnapshot,encodeSnapshot}=await import('../src/save.js');
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const old=(await readFile(new URL('./fixtures/dw33-earth.hex',import.meta.url),'utf8')).trim();
 assert.equal(old.slice(0,8),'44573333');assert.equal(old.length,3612);assert.ok(restoreSnapshot(w,old));
 assert.equal(w.path_style(16,15),1);assert.equal(w.path_permit(),1);assert.equal(w.path_mode(),0);assert.equal(encodeSnapshot(w).length,5974);
});
test('island atlas describes real world tiles and clamps pointer selection',async()=>{
 const {describeMapTile,mapTile}=await import('../src/map.js');
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));w.reset(42);
 assert.equal(describeMapTile(w,0,0),'A1 · Open sea');
 assert.equal(describeMapTile(w,13,13),'B2 · Your cottage');
 assert.equal(mapTile(100,100,320),0);assert.equal(mapTile(419,100,320),31);assert.equal(mapTile(500,100,320),31);assert.equal(mapTile(50,100,320),0);
});

test('genuine DW34 boardwalk migrates to furniture snapshot with its path intact',async()=>{
 const {encodeSnapshot,restoreSnapshot}=await import('../src/save.js');
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const old=(await readFile(new URL('./fixtures/dw34-boardwalk.hex',import.meta.url),'utf8')).trim();
 assert.equal(old.slice(0,8),'44573334');assert.equal(old.length,3868);assert.ok(restoreSnapshot(w,old));assert.equal(w.path_style(16,15),3);assert.equal(w.bench_location(),0);assert.equal(encodeSnapshot(w).length,5974);
});

test('DW35 placed bench migrates with default rotation, and geometry turns in place',async()=>{
 const {encodeSnapshot,restoreSnapshot}=await import('../src/save.js');const {benchParts,benchFacing}=await import('../src/bench-art.js');
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const old=(await readFile(new URL('./fixtures/dw35-placed-bench.hex',import.meta.url),'utf8')).trim();assert.equal(old.slice(0,8),'44573335');assert.equal(old.length,3872);assert.ok(restoreSnapshot(w,old));
 const {buildIslandMesh}=await import('../src/scene-3d.js');const before=buildIslandMesh(w,1);assert.equal(w.bench_orientation(),0);assert.equal(w.rotate_bench(),1);assert.notDeepEqual(before,buildIslandMesh(w,1));assert.equal(w.bench_orientation(),1);assert.equal(encodeSnapshot(w).length,5974);
 assert.equal(benchFacing(1),'west');assert.notDeepEqual(benchParts(0),benchParts(1));assert.equal(benchParts(0).length,benchParts(1).length);
});

test('genuine DW36 indoor snapshot migrates without changing room size or position',async()=>{
 const {encodeSnapshot,restoreSnapshot}=await import('../src/save.js');
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const old=(await readFile(new URL('./fixtures/dw36-cottage.hex',import.meta.url),'utf8')).trim();assert.equal(old.slice(0,8),'44573336');assert.equal(old.length,3874);assert.ok(restoreSnapshot(w,old));
 assert.equal(w.inside(),1);assert.equal(w.room_width(),6);assert.equal(w.room_depth(),5);assert.equal(w.room_x(),3060);assert.equal(w.room_z(),4250);assert.equal(w.cottage_layout(),1);assert.equal(encodeSnapshot(w).length,5974);
});

test('genuine DW37 expanded cottage migrates with its dimensions and empty chest',async()=>{
 const {encodeSnapshot,restoreSnapshot}=await import('../src/save.js');const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const old=(await readFile(new URL('./fixtures/dw37-expanded-cottage.hex',import.meta.url),'utf8')).trim();assert.equal(old.slice(0,8),'44573337');assert.equal(old.length,3876);assert.ok(restoreSnapshot(w,old));assert.equal(w.room_width(),8);assert.equal(w.room_depth(),7);assert.equal(w.stored_material(1),0);assert.equal(w.stored_material(2),0);assert.equal(encodeSnapshot(w).length,5974);
});

test('genuine DW38 chest migrates with stored shell and empty garden materials',async()=>{
 const {encodeSnapshot,restoreSnapshot}=await import('../src/save.js');const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const old=(await readFile(new URL('./fixtures/dw38-stored-shell.hex',import.meta.url),'utf8')).trim();assert.equal(old.slice(0,8),'44573338');assert.equal(old.length,3884);assert.ok(restoreSnapshot(w,old));assert.equal(w.stored_material(1),1);assert.equal(w.shells(),0);assert.equal(w.stored_material(6),0);assert.equal(w.stored_material(8),0);assert.equal(encodeSnapshot(w).length,5974);
});

test('genuine DW39 garden chest migrates without losing plants',async()=>{
 const {encodeSnapshot,restoreSnapshot}=await import('../src/save.js');const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const old=(await readFile(new URL('./fixtures/dw39-stored-garden.hex',import.meta.url),'utf8')).trim();assert.equal(old.slice(0,8),'44573339');assert.equal(old.length,3892);assert.ok(restoreSnapshot(w,old));assert.equal(w.stored_material(6),1);assert.equal(w.stored_material(8),1);assert.equal(w.stored_material(4),0);assert.equal(w.stored_material(13),0);assert.equal(encodeSnapshot(w).length,5974);
});

test('DW40 wildlife storage migrates with original unowned decor',async()=>{
 const {encodeSnapshot,restoreSnapshot}=await import('../src/save.js');const {roomPalette}=await import('../src/room-art.js');
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const old=(await readFile(new URL('./fixtures/dw40-wildlife.hex',import.meta.url),'utf8')).trim();assert.equal(old.slice(0,8),'44573430');assert.equal(old.length,3912);assert.ok(restoreSnapshot(w,old));assert.equal(w.stored_material(4),1);assert.equal(w.room_decor(),0);assert.equal(encodeSnapshot(w).length,5974);
 assert.deepEqual(roomPalette(0),roomPalette(1));assert.notDeepEqual(roomPalette(1),roomPalette(2));assert.notDeepEqual(roomPalette(2),roomPalette(3));
});

test('DW41 decorated cottage migrates with no uninvited second resident',async()=>{
 const {encodeSnapshot,restoreSnapshot}=await import('../src/save.js');const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const old=(await readFile(new URL('./fixtures/dw41-decor.hex',import.meta.url),'utf8')).trim();assert.equal(old.slice(0,8),'44573431');assert.equal(old.length,3914);assert.ok(restoreSnapshot(w,old));assert.equal(w.room_decor(),2);assert.equal(w.mira_site(),0);assert.equal(w.mira_friendship(),0);assert.equal(encodeSnapshot(w).length,5974);
});

test('DW42 invited Mira greeting migrates with the new daily gift still available',async()=>{
 const {encodeSnapshot,restoreSnapshot}=await import('../src/save.js');const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const old=(await readFile(new URL('./fixtures/dw42-mira-greeting.hex',import.meta.url),'utf8')).trim();assert.equal(old.slice(0,8),'44573432');assert.equal(old.length,3930);assert.ok(restoreSnapshot(w,old));assert.equal(w.mira_friendship(),1);assert.equal(w.greet_mira(),2);assert.equal(w.gift_mira(1),3);assert.equal(encodeSnapshot(w).length,5974);
});

test('DW43 Mira gift receipt survives errand ledger migration',async()=>{
 const {encodeSnapshot,restoreSnapshot}=await import('../src/save.js');const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const old=(await readFile(new URL('./fixtures/dw43-mira-gift.hex',import.meta.url),'utf8')).trim();assert.equal(old.slice(0,8),'44573433');assert.equal(old.length,3938);assert.ok(restoreSnapshot(w,old));assert.equal(w.mira_friendship(),3);assert.equal(w.gift_mira(1),2);assert.equal(w.mira_errands(),0);assert.equal(w.mira_errand_status(),1);assert.equal(encodeSnapshot(w).length,5974);
});

test('DW44 accepted shell errand on an even day retains its agreed item and reward',async()=>{
 const {encodeSnapshot,restoreSnapshot}=await import('../src/save.js');const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const old=(await readFile(new URL('./fixtures/dw44-accepted-shell.hex',import.meta.url),'utf8')).trim();assert.equal(old.slice(0,8),'44573434');assert.equal(old.length,3962);assert.ok(restoreSnapshot(w,old));assert.equal(w.mira_errand_status(),2);assert.equal(w.mira_errand_kind(),1);assert.equal(w.mira_errand_reward(),100);assert.equal(encodeSnapshot(w).length,5974);
});

test('DW45 completed twig request migrates with empty rock state and bounded larger backups',async()=>{
 const {encodeSnapshot,restoreSnapshot,validateSnapshot}=await import('../src/save.js');const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const old=(await readFile(new URL('./fixtures/dw45-completed-twig.hex',import.meta.url),'utf8')).trim();assert.equal(old.slice(0,8),'44573435');assert.equal(old.length,3972);assert.ok(restoreSnapshot(w,old));assert.equal(w.mira_errands(),1);assert.equal(w.balance(),160n);assert.equal(w.stone_count(),0);assert.equal(encodeSnapshot(w).length,5974);assert.ok(validateSnapshot(w,encodeSnapshot(w)));assert.ok(!validateSnapshot(w,'a'.repeat(8194)));
});

test('DW46 rock harvest migrates with real stone and no sale or storage debit',async()=>{
 const {encodeSnapshot,restoreSnapshot}=await import('../src/save.js');const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const old=(await readFile(new URL('./fixtures/dw46-stone.hex',import.meta.url),'utf8')).trim();assert.equal(old.slice(0,8),'44573436');assert.equal(old.length,4748);assert.ok(restoreSnapshot(w,old));assert.equal(w.stone_count(),1);assert.equal(w.stored_material(16),0);assert.equal(encodeSnapshot(w).length,5974);
});

test('DW47 stone sale migrates with no axe or wood, preserving its balance',async()=>{
 const {encodeSnapshot,restoreSnapshot}=await import('../src/save.js');const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const old=(await readFile(new URL('./fixtures/dw47-stone-sale.hex',import.meta.url),'utf8')).trim();assert.equal(old.slice(0,8),'44573437');assert.equal(old.length,4760);assert.ok(restoreSnapshot(w,old));assert.equal(w.balance(),25n);assert.equal(w.stone_count(),1);assert.equal(w.has_axe(),0);assert.equal(w.wood_count(),0);assert.equal(encodeSnapshot(w).length,5974);
});

test('DW48 harvested wood migrates with its original axe and no sale debit',async()=>{
 const {encodeSnapshot,restoreSnapshot}=await import('../src/save.js');const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const old=(await readFile(new URL('./fixtures/dw48-wood.hex',import.meta.url),'utf8')).trim();assert.equal(old.slice(0,8),'44573438');assert.equal(old.length,5538);assert.ok(restoreSnapshot(w,old));assert.equal(w.wood_count(),1);assert.equal(w.has_axe(),1);assert.equal(w.stored_material(18),0);assert.equal(encodeSnapshot(w).length,5974);
});

test('genuine DW49 timber sale migrates without granting free lantern',async()=>{
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const {restoreSnapshot,encodeSnapshot}=await import('../src/save.js');
 const old=(await readFile(new URL('./fixtures/dw49-wood-sale.hex',import.meta.url),'utf8')).trim();assert.equal(old.slice(0,8),'44573439');assert.equal(old.length,5550);assert.ok(restoreSnapshot(w,old));assert.equal(w.wood_count(),1);assert.equal(w.balance(),30n);assert.equal(w.lantern_location(),0);assert.equal(encodeSnapshot(w).length,5974);
});

test('genuine DW50 placed lantern migrates unlit, light location and intensity are bounded',async()=>{
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const {restoreSnapshot,encodeSnapshot}=await import('../src/save.js');const {lanternLight}=await import('../src/lantern-art.js');
 const old=(await readFile(new URL('./fixtures/dw50-lantern.hex',import.meta.url),'utf8')).trim();assert.equal(old.slice(0,8),'44573530');assert.equal(old.length,5554);assert.ok(restoreSnapshot(w,old));assert.equal(w.lantern_lit(),0);assert.deepEqual(lanternLight(w,0),[0,0,0]);assert.equal(w.toggle_lantern(),1);const night=lanternLight(w,0);assert.equal(night[2],.85);assert.deepEqual(lanternLight(w,2),[night[0],night[1],.12]);assert.deepEqual(lanternLight(w,99),[night[0],night[1],.12]);assert.ok(restoreSnapshot(w,encodeSnapshot(w)));assert.equal(w.lantern_lit(),1);
});

test('landmark directory uses actual resident and furniture inventory without teleporting',async()=>{
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const {islandLandmarks}=await import('../src/map.js');const {restoreSnapshot}=await import('../src/save.js');const {atLanternWorkbench,atMiraCounter}=await import('../e2e/fixtures.mjs');
 assert.ok(restoreSnapshot(w,await atLanternWorkbench(true)));let items=islandLandmarks(w);assert.ok(items.some(i=>i.id==='cottage'));assert.ok(items.some(i=>i.id==='alder'));assert.equal(items.find(i=>i.id==='lantern').state,'In pockets');assert.equal(items.find(i=>i.id==='lantern').x,null);
 assert.equal(w.place_lantern(),1);assert.equal(w.toggle_lantern(),1);items=islandLandmarks(w);const lamp=items.find(i=>i.id==='lantern');assert.equal(lamp.state,'Lit');assert.equal(Math.floor(w.cell(lamp.x,lamp.z)/8),10);
 assert.ok(restoreSnapshot(w,await atMiraCounter()));assert.equal(w.invite_mira(),1);const mira=islandLandmarks(w).find(i=>i.id==='mira');assert.equal(w.resident_at(mira.x,mira.z),2);
});

test('shared lifetime milestone progress survives genuine sold timber save',async()=>{
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const {restoreSnapshot}=await import('../src/save.js');const old=(await readFile(new URL('./fixtures/dw49-wood-sale.hex',import.meta.url),'utf8')).trim();assert.ok(restoreSnapshot(w,old));assert.equal(w.wood_count(),1);assert.equal(w.milestone_progress(8),2);assert.equal(w.milestone_target(8),5);assert.equal(w.milestone_target(15),0);assert.equal(w.milestone_mask()&(1<<8),0);
});

test('genuine DW51 earned progress migrates without granting a claimed stamp',async()=>{
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const {restoreSnapshot,encodeSnapshot}=await import('../src/save.js');
 const old=(await readFile(new URL('./fixtures/dw51-earned-milestones.hex',import.meta.url),'utf8')).trim();assert.equal(old.slice(0,8),'44573531');assert.equal(old.length,5556);assert.ok(restoreSnapshot(w,old));assert.ok(w.milestone_mask()&(1<<5));assert.equal(w.milestone_claims(),0);assert.equal(w.island_stamps(),0);assert.equal(w.claim_milestone(5),1);assert.equal(w.claim_milestone(5),2);assert.ok(restoreSnapshot(w,encodeSnapshot(w)));assert.equal(w.island_stamps(),1);
});

test('original outfits change shared avatar colors without adding geometry',async()=>{
 const {buildExplorerMesh}=await import('../src/scene-3d.js');const {outfitPalette}=await import('../src/outfit-art.js');
 const base=buildExplorerMesh();assert.deepEqual(base,buildExplorerMesh(0,false,false,false,1));assert.deepEqual(outfitPalette(99),outfitPalette(0));
 for(const outfit of [2,3,4]){const mesh=buildExplorerMesh(0,false,false,false,outfit);assert.equal(mesh.length,base.length);assert.notDeepEqual(mesh,base);}
});

test('genuine DW52 claimed stamp remains available for wardrobe on upgrade',async()=>{
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const {restoreSnapshot,encodeSnapshot}=await import('../src/save.js');
 const old=(await readFile(new URL('./fixtures/dw52-claimed-stamp.hex',import.meta.url),'utf8')).trim();assert.equal(old.slice(0,8),'44573532');assert.equal(old.length,5560);assert.ok(restoreSnapshot(w,old));assert.equal(w.island_stamps(),1);assert.equal(w.wardrobe(),0);assert.equal(w.redeem_wardrobe(),1);assert.equal(w.island_stamps(),0);assert.ok(restoreSnapshot(w,encodeSnapshot(w)));assert.equal(w.wardrobe(),1);
});

test('genuine DW53 wardrobe migration preserves its spent stamp and twenty slots',async()=>{
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const {restoreSnapshot}=await import('../src/save.js');
 const old=(await readFile(new URL('./fixtures/dw53-wardrobe.hex',import.meta.url),'utf8')).trim();assert.equal(old.slice(0,8),'44573533');assert.equal(old.length,5562);assert.ok(restoreSnapshot(w,old));assert.equal(w.wardrobe(),1);assert.equal(w.island_stamps(),1);assert.equal(w.pocket_slots(),20);assert.equal(w.pocket_upgrade_owned(),0);assert.equal(w.redeem_pocket_upgrade(),4);
});

test('photo download name and nonempty game canvas PNG contract',async()=>{
 const {photoFilename,photoData}=await import('../src/photo.js');
 assert.equal(photoFilename(new Date(2027,0,2,5,3,9)),'driftwillow-20270102-050309.png');
 const canvas={width:32,height:32,toDataURL:type=>{assert.equal(type,'image/png');return 'data:image/png;base64,AAAA';}};assert.equal(photoData(canvas),'data:image/png;base64,AAAA');assert.throws(()=>photoData({...canvas,width:0}));assert.throws(()=>photoData({...canvas,toDataURL:()=> 'data:,'}));
});

test('native replay executable produces exact shared WASM save bytes',async()=>{
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const {encodeSnapshot}=await import('../src/save.js');const {spawnSync}=await import('node:child_process');
 const input='seed 42\nday 2027 1 1 5 0\nstep 100 0 1 10\nstep 0 -100 0 20\npickup\n';
 w.reset(42);w.clock_set(2027,1,1,5,0);w.refresh_day();for(let i=0;i<10;i++)w.step(100,0,1);for(let i=0;i<20;i++)w.step(0,-100,0);w.pickup();
 const result=spawnSync('cargo',['run','--locked','--offline','--quiet','-p','driftwillow-replay'],{cwd:new URL('../..',import.meta.url),input,encoding:'utf8',timeout:30000});assert.equal(result.status,0,result.stderr);assert.equal(result.stdout.trim(),encodeSnapshot(w));
});

test('save lease admits one writer and rejects stale or unavailable writes',async()=>{
 const {createSaveLease,saveIssue}=await import('../src/save-lease.js');
 let held=false,value='initial';const locks={async request(name,options,callback){assert.ok(name.endsWith(':writer'));assert.equal(options.ifAvailable,true);if(held)return callback(null);held=true;try{return await callback({name});}finally{held=false;}}};
 const make=(initial=value,lock=locks)=>createSaveLease({get:()=>value,set:next=>{value=next;},locks:lock,key:'test',initial});
 const a=make(),b=make();assert.equal(await a.acquire(),true);assert.equal(await b.acquire(),false);assert.equal(b.write('other'),'busy');assert.equal(a.write('new'),'saved');assert.equal(value,'new');b.observe();assert.equal(b.status(),'conflict');assert.equal(b.write('other'),'conflict');
 a.release();await Promise.resolve();assert.equal(await b.acquire(),false);
 const c=make();assert.equal(await c.acquire(),true);value='legacy';assert.equal(c.write('overwrite'),'conflict');assert.equal(value,'legacy');assert.equal(c.status(),'conflict');
 const d=make(value,{});assert.equal(await d.acquire(),false);assert.equal(d.write('test'),'unavailable');assert.ok(saveIssue('unavailable'));
});
test('save lease checks exact baseline at acquisition and permits retry on quota failure',async()=>{
 const {createSaveLease}=await import('../src/save-lease.js');let current='new',fail=true;
 const locks={request:async(_name,_opts,fn)=>fn({})};
 const stale=createSaveLease({get:()=>current,set:()=>{},locks,key:'save',initial:'old'});assert.equal(await stale.acquire(),false);assert.equal(stale.status(),'conflict');
 const lease=createSaveLease({get:()=>current,set:value=>{if(fail)throw Error('quota');current=value;},locks,key:'save',initial:current});assert.equal(await lease.acquire(),true);assert.equal(lease.write('next'),'failed');assert.equal(current,'new');fail=false;assert.equal(lease.write('next'),'saved');assert.equal(current,'next');lease.release();
 const failing=createSaveLease({get:()=>{throw Error('denied');},set:()=>{},locks,key:'save',initial:null});assert.equal(await failing.acquire(),false);assert.equal(failing.status(),'unavailable');
});

test('controller profile roles follow physical positions and nonstandard pads are ignored',async()=>{
 const {rolePressed,standardPad,inputVector,controllerProfile}=await import('../src/input.js');
 const press=i=>({mapping:'standard',axes:[.5,0],buttons:Array.from({length:16},(_,j)=>({pressed:i===j}))});
 for(const [profile,indices] of [['standard',[0,1,2,3]],['switch',[1,0,3,2]]]){
  for(const [i,role] of ['interact','run','pockets','pickup'].entries()){
   assert.equal(rolePressed(press(indices[i]),role,profile),true);
   assert.equal(rolePressed(press(indices[(i+1)%4]),role,profile),false);
  }
  assert.deepEqual(inputVector(new Set(),[0,0],press(indices[1]),profile),[50,0,true]);
 }
 assert.equal(controllerProfile('invalid'),'standard');
 assert.equal(standardPad([{mapping:'custom'},null]),undefined);
 const p=press(0);assert.equal(standardPad([null,{mapping:''},p]),p);
});


test('controller panel gate maps physical profiles, action priority, and neutral fresh presses',async()=>{
 const {PanelGate}=await import('../src/input.js');
 const gate=new PanelGate(),pad=(...indices)=>({buttons:Array.from({length:16},(_,i)=>({pressed:indices.includes(i)}))});
 assert.equal(gate.read(pad(13),'switch',false),'tool-ring');
 assert.equal(gate.read(pad(13),'switch',false),null);
 gate.read(pad(),'switch',false);
 for(const [profile,pockets,run,confirm] of [['switch',3,0,1],['standard',2,1,0]]){
   gate.reset();
   for(const [buttons,modal,expected] of [[[9],false,'pause'],[[8],false,'journal'],[[12],false,'atlas'],[[pockets],false,'pockets'],[[run,confirm],true,'close'],[[pockets],true,'close'],[[9],true,'close'],[[confirm],true,'confirm'],[[12],true,'up'],[[13],true,'down'],[[14],true,'left'],[[15],true,'right'],[[12,13],true,null],[[14,15],true,null]]){
     assert.equal(gate.read(pad(...buttons),profile,modal),expected);
     assert.equal(gate.read(pad(...buttons),profile,modal),null);
     assert.equal(gate.read(pad(),profile,modal),null);
   }
 }
 assert.equal(gate.read(null,'switch',true),null);
});


test('portable interchange canonical developed island',async()=>{
 const {encodeSnapshot,restoreSnapshot,validateSnapshot,portablePayload,PORTABLE_DOCUMENT_LIMIT}=await import('../src/save.js');
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const fixture=await readFile(new URL('./fixtures/dw54-developed-interchange.hex',import.meta.url),'utf8'),expected=(await readFile(new URL('./fixtures/dw73-developed-interchange.hex',import.meta.url),'utf8')).trim();
 w.reset(42);const initial=encodeSnapshot(w);
 assert.ok(validateSnapshot(w,portablePayload(fixture)));assert.equal(encodeSnapshot(w),initial);
 assert.equal(portablePayload(expected+'\r\n'),expected);
 assert.ok(restoreSnapshot(w,portablePayload(fixture)));
 assert.equal(w.stored_material(1),1);assert.equal(w.shells(),1);assert.equal(w.island_stamps(),1);
 assert.equal(encodeSnapshot(w),expected);
 const ceiling='a'.repeat(8192);
 assert.equal(PORTABLE_DOCUMENT_LIMIT,8194);
 assert.equal(portablePayload(ceiling+'\r\n'),ceiling);
 assert.equal(portablePayload(ceiling+'abc'),null);
 assert.equal(restoreSnapshot(w,portablePayload(ceiling+'\r\n')),false);
 assert.equal(encodeSnapshot(w),expected);
 const dir=process.env.DRIFTWILLOW_INTERCHANGE;
 if(dir){
  const {writeFile}=await import('node:fs/promises');
  const {join}=await import('node:path');
  if(process.env.DRIFTWILLOW_INTERCHANGE_PHASE==='web-export')await writeFile(join(dir,'web.driftwillow'),encodeSnapshot(w)+'\n');
  else if(process.env.DRIFTWILLOW_INTERCHANGE_PHASE==='web-verify'){
   for(const name of ['android.driftwillow','ios.driftwillow']){
    const payload=await readFile(join(dir,name),'utf8');assert.equal(payload,expected);
    w.reset(7);assert.ok(restoreSnapshot(w,portablePayload(payload)));assert.equal(encodeSnapshot(w),expected);
   }
  }else assert.fail('Unknown interchange phase');
 }
});


test('woven rug purchase and reviewed design preserve earned ledger and DW54 migration',async()=>{
 const {restoreSnapshot,encodeSnapshot}=await import('../src/save.js');
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const old=(await readFile(new URL('./fixtures/dw54-developed-interchange.hex',import.meta.url),'utf8')).trim();
 const expected=(await readFile(new URL('./fixtures/dw73-developed-interchange.hex',import.meta.url),'utf8')).trim();
 assert.ok(restoreSnapshot(w,old));assert.equal(encodeSnapshot(w),expected);
 assert.equal(w.woven_rug(),0);assert.equal(w.balance(),80n);
 // Leave the developed island's actual storage chest via the cottage door.
 assert.equal(w.inside(),1);
 for(let i=0;i<5;i++)w.step(-100,0,1);
 for(let i=0;i<80;i++)w.step(0,100,1);
 assert.equal(w.leave_cottage(),1);
 assert.equal(w.buy_woven_rug(),1);assert.equal(w.balance(),0n);
 assert.equal(w.buy_woven_rug(),3);assert.equal(w.change_woven_rug(1,2),0);
 assert.equal(w.enter_cottage(),1);
 const x=w.room_x(),z=w.room_z();
 assert.equal(w.change_woven_rug(2,3),3);assert.equal(w.change_woven_rug(1,4),2);
 assert.equal(w.change_woven_rug(1,3),1);assert.equal(w.woven_rug(),3);
 assert.equal(w.room_x(),x);assert.equal(w.room_z(),z);
 const saved=encodeSnapshot(w);assert.ok(restoreSnapshot(w,saved));assert.equal(w.woven_rug(),3);assert.equal(w.balance(),0n);
});

test('original woven rug palettes are independent from wall palettes',async()=>{
 const {wovenRugPalette,roomPalette,rugNames}=await import('../src/room-art.js');
 assert.equal(wovenRugPalette(0),null);assert.equal(wovenRugPalette(99),null);
 assert.deepEqual(rugNames,['Not owned','Tidegrass','Sunset','Storm']);
 const patterns=[1,2,3].map(wovenRugPalette);
 assert.equal(new Set(patterns.map(p=>p.join(','))).size,3);
 for(const colors of patterns){assert.equal(colors.length,3);assert.ok(colors.every(c=>/^#[0-9a-f]{6}$/.test(c)));assert.notDeepEqual(colors,roomPalette(1).slice(-3));}
});

test('reviewed floor rug relocation, rotation, and stowing preserve balance and migrate DW55',async()=>{
 const {restoreSnapshot,encodeSnapshot}=await import('../src/save.js');
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const prior=(await readFile(new URL('./fixtures/dw55-developed-interchange.hex',import.meta.url),'utf8')).trim();
 const current=(await readFile(new URL('./fixtures/dw73-developed-interchange.hex',import.meta.url),'utf8')).trim();
 assert.ok(restoreSnapshot(w,prior));assert.equal(encodeSnapshot(w),current);
 for(let i=0;i<5;i++)w.step(-100,0,1);for(let i=0;i<80;i++)w.step(0,100,1);
 assert.equal(w.leave_cottage(),1);assert.equal(w.buy_woven_rug(),1);assert.equal(w.enter_cottage(),1);
 assert.equal(w.rug_pose(),0);assert.equal(w.rug_visible_pose(),12);
 const original=encodeSnapshot(w),x=w.room_x(),z=w.room_z();
 assert.equal(w.rug_pose_preview(0,85),1);assert.equal(encodeSnapshot(w),original);
 assert.equal(w.change_rug_pose(0,85),1);assert.equal(w.rug_visible_pose(),85);
 assert.equal(w.change_rug_pose(0,1),3);assert.equal(w.change_rug_pose(85,129),2);
 assert.equal(w.change_rug_pose(85,1),1);assert.equal(w.rug_visible_pose(),0);
 assert.equal(w.change_rug_pose(1,0),1);assert.equal(w.rug_visible_pose(),12);
 assert.equal(w.room_x(),x);assert.equal(w.room_z(),z);assert.equal(w.balance(),0n);
 const saved=encodeSnapshot(w);assert.ok(restoreSnapshot(w,saved));assert.equal(w.rug_visible_pose(),12);
});

test('rug arrangement preview packs exact coordinates, rotates footprint, and clamps to spare door row',async()=>{
 const {decodeRugPose,encodeRugPose,centeredRugPose,rugFootprint,adjustedRugPose}=await import('../src/room-art.js');
 assert.equal(decodeRugPose(0),null);assert.equal(decodeRugPose(130),null);assert.equal(encodeRugPose(8,0,false),null);
 for(let z=0;z<8;z++)for(let x=0;x<8;x++)for(const turned of [false,true]){
  assert.deepEqual(decodeRugPose(encodeRugPose(x,z,turned)),{x,z,turned});
 }
 assert.deepEqual(centeredRugPose(6),{x:1,z:1,turned:false});
 assert.deepEqual(rugFootprint({turned:true}),[3,4]);
 assert.deepEqual(adjustedRugPose({x:3,z:2,turned:false},6,5,0,0,true),{x:3,z:0,turned:true});
 assert.deepEqual(adjustedRugPose({x:4,z:3,turned:false},8,7,1,1),{x:4,z:3,turned:false});
});

test('solid original side table uses earned coins without blocking doorway and stops movement',async()=>{
 const {restoreSnapshot,encodeSnapshot}=await import('../src/save.js');
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const prior=(await readFile(new URL('./fixtures/dw56-developed-interchange.hex',import.meta.url),'utf8')).trim();
 const current=(await readFile(new URL('./fixtures/dw73-developed-interchange.hex',import.meta.url),'utf8')).trim();
 assert.ok(restoreSnapshot(w,prior));assert.equal(encodeSnapshot(w),current);assert.equal(w.side_table(),0);
 const {atExpansionCounter}=await import('../e2e/fixtures.mjs');
 assert.ok(restoreSnapshot(w,await atExpansionCounter()));const coins=w.balance();
 assert.equal(w.buy_side_table(),1);assert.equal(w.buy_side_table(),3);assert.equal(w.balance(),coins-120n);
 assert.equal(w.enter_cottage(),1);const before=encodeSnapshot(w),target=2+3+8*2;
 assert.equal(w.side_table_preview(1,2+8*4),2);assert.equal(w.side_table_preview(1,target),1);assert.equal(encodeSnapshot(w),before);
 assert.equal(w.change_side_table(1,target),1);assert.equal(w.room_furniture(3,2),4);
 for(let i=0;i<65;i++)w.step(0,-100,1);assert.ok(w.room_z()>=3180);
 assert.equal(w.change_side_table(target,1),1);for(let i=0;i<65;i++)w.step(0,-100,1);assert.ok(w.room_z()<2000);
 assert.ok(restoreSnapshot(w,encodeSnapshot(w)));assert.equal(w.side_table(),1);assert.equal(w.balance(),coins-120n);
});

test('expansion safely stows an owned table in the future chest footprint',async()=>{
 const {restoreSnapshot,encodeSnapshot}=await import('../src/save.js');
 const {atFurnishedExpansionCounter}=await import('../e2e/fixtures.mjs');
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 assert.ok(restoreSnapshot(w,await atFurnishedExpansionCounter()));
 assert.equal(w.balance(),500n);assert.equal(w.side_table(),6);
 assert.equal(w.buy_cottage_expansion(),1);assert.equal(w.side_table(),1);assert.equal(w.balance(),0n);
 const saved=encodeSnapshot(w);assert.ok(restoreSnapshot(w,saved));assert.equal(encodeSnapshot(w),saved);
 assert.equal(w.enter_cottage(),1);assert.equal(w.room_furniture(4,0),3);assert.equal(w.side_table_preview(1,2+3+8*2),1);
});

test('original two-tile window seat can rotate, coexist with side table, and migrate older islands',async()=>{
 const {restoreSnapshot,encodeSnapshot}=await import('../src/save.js');
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const prior=(await readFile(new URL('./fixtures/dw57-developed-interchange.hex',import.meta.url),'utf8')).trim();
 const current=(await readFile(new URL('./fixtures/dw73-developed-interchange.hex',import.meta.url),'utf8')).trim();
 assert.ok(restoreSnapshot(w,prior));assert.equal(encodeSnapshot(w),current);assert.equal(w.window_seat(),0);
 const {atExpansionCounter}=await import('../e2e/fixtures.mjs');assert.ok(restoreSnapshot(w,await atExpansionCounter()));
 assert.equal(w.buy_window_seat(),1);assert.equal(w.buy_side_table(),1);assert.equal(w.balance(),300n);
 assert.equal(w.enter_cottage(),1);const pose=2+2+8*2;
 assert.equal(w.window_seat_preview(1,pose),1);assert.equal(w.change_window_seat(1,pose),1);
 assert.equal(w.room_furniture(2,2),5);assert.equal(w.room_furniture(3,2),5);
 assert.equal(w.change_side_table(1,pose),2);assert.equal(w.change_side_table(1,2+4+8*2),1);
 for(let i=0;i<65;i++)w.step(0,-100,1);assert.ok(w.room_z()>=3180);assert.equal(w.use_furniture(),1);assert.equal(w.use_furniture(),2);
 const turned=2+2+8+64;assert.equal(w.change_window_seat(pose,turned),1);assert.equal(w.room_furniture(2,1),5);assert.equal(w.room_furniture(3,2),0);
 const saved=encodeSnapshot(w);assert.ok(restoreSnapshot(w,saved));assert.equal(encodeSnapshot(w),saved);assert.equal(w.window_seat(),turned);
});

test('saltroot Sunday quote, twice-daily weekday quote, and backward day rejection',async()=>{
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const {encodeSnapshot}=await import('../src/save.js');
 w.reset(42);w.clock_set(2027,1,3,5,0);assert.equal(w.market_quote(),0);assert.equal(w.refresh_day(),1);
 const baseline=encodeSnapshot(w);const buy=w.market_quote();assert.equal(buy&3,1);assert.ok(buy>>>8>=85&&buy>>>8<=115);
 w.clock_set(2027,1,3,11,59);assert.equal(w.market_quote(),buy);assert.equal(encodeSnapshot(w),baseline);
 w.clock_set(2027,1,3,12,0);assert.equal(w.market_quote(),0);
 w.clock_set(2027,1,4,8,0);w.refresh_day();assert.equal(w.market_quote()&3,2);
 w.clock_set(2027,1,4,12,0);assert.equal(w.market_quote()&3,2);
 w.clock_set(2027,1,3,5,0);assert.equal(w.market_quote(),0);
});

test('saltroot market exact earned purchases, reviewed resale, expiry and DW58 migration',async()=>{
 const {restoreSnapshot,encodeSnapshot}=await import('../src/save.js');
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const old=(await readFile(new URL('./fixtures/dw58-developed-interchange.hex',import.meta.url),'utf8')).trim();
 const expected=(await readFile(new URL('./fixtures/dw73-developed-interchange.hex',import.meta.url),'utf8')).trim();
 assert.ok(restoreSnapshot(w,old));assert.equal(encodeSnapshot(w),expected);assert.equal(w.market_held(),0);
 const {atExpansionCounter}=await import('../e2e/fixtures.mjs');assert.ok(restoreSnapshot(w,await atExpansionCounter()));
 w.clock_set(2027,1,3,5,0);w.refresh_day();const buy=w.market_quote()>>>8,slot=w.market_review_slot(),before=w.balance();
 assert.ok(slot>0);assert.ok(w.market_review_limit()>=3);
 const baseline=encodeSnapshot(w);assert.equal(w.market_trade(slot,buy+1,0,before,3),3);assert.equal(encodeSnapshot(w),baseline);
 assert.equal(w.market_trade(slot,buy,0,before,3),1);assert.equal(w.balance(),before-BigInt(3*buy));assert.equal(w.market_held(),3);
 assert.equal(w.market_trade(slot,buy,0,before,3),3);
 const saved=encodeSnapshot(w);assert.ok(restoreSnapshot(w,saved));assert.equal(encodeSnapshot(w),saved);
 w.clock_set(2027,1,4,8,0);w.refresh_day();const price=w.market_quote()>>>8,balance=w.balance(),review=w.market_review_slot();
 assert.equal(w.market_review_limit(),3);assert.equal(w.market_trade(review,price,3,balance,1),1);assert.equal(w.balance(),balance+BigInt(price));
 w.clock_set(2027,1,10,5,0);w.refresh_day();assert.equal(w.market_held(),0);assert.equal(w.market_spoiled(),2);
 const expired=encodeSnapshot(w);assert.ok(restoreSnapshot(w,expired));assert.equal(encodeSnapshot(w),expired);
 w.clock_set(2027,1,4,8,0);assert.equal(w.market_quote(),0);
});

test('dawnbell primary strains propagate, discover hybrid, and preserve DW59 gardens',async()=>{
 const {restoreSnapshot,encodeSnapshot}=await import('../src/save.js');
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const old=(await readFile(new URL('./fixtures/dw59-developed-interchange.hex',import.meta.url),'utf8')).trim();
 const expected=(await readFile(new URL('./fixtures/dw73-developed-interchange.hex',import.meta.url),'utf8')).trim();
 assert.ok(restoreSnapshot(w,old));assert.equal(encodeSnapshot(w),expected);assert.equal(w.cultivar_mask(),3);
 const {atCultivarParent}=await import('../e2e/fixtures.mjs');assert.ok(restoreSnapshot(w,await atCultivarParent()));
 w.clock_set(2027,1,1,12,0);w.refresh_day();assert.equal(w.plant_cultivar(2),4);
 assert.equal(w.plant_cultivar(1),1);assert.equal(w.tend_garden(),2);assert.equal(w.cultivar_at(17,17),1);
 w.clock_set(2027,1,2,5,0);assert.equal(w.refresh_day(),1);assert.equal(w.garden_at(15,17),2);
 const hybrid=w.cultivar_at(15,17);assert.ok(hybrid===2||hybrid===3);assert.equal(w.cultivar_mask(),3);
 const saved=encodeSnapshot(w);assert.ok(restoreSnapshot(w,saved));assert.equal(encodeSnapshot(w),saved);assert.equal(w.cultivar_at(15,17),hybrid);
});

test('reviewed browser seed planting targets only the displayed garden bed',async()=>{
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const {encodeSnapshot,restoreSnapshot}=await import('../src/save.js');
 w.reset(42);assert.equal(w.cultivar_target(),0);
 assert.equal(w.plant_cultivar_reviewed(0,0,0),5);
 const fixture=await readFile(new URL('./fixtures/cultivar-parent.hex',import.meta.url),'utf8');
 assert.equal(restoreSnapshot(w,fixture.trim()),true);
 w.clock_set(2027,1,1,12,0);w.refresh_day();
 assert.equal(w.cultivar_target(),1+17+32*17);
 const before=encodeSnapshot(w);
 assert.equal(w.plant_cultivar_reviewed(16,17,1),5);
 assert.equal(w.plant_cultivar_reviewed(17,17,3),4);
 assert.equal(encodeSnapshot(w),before);
 assert.equal(w.plant_cultivar_reviewed(17,17,1),1);
 assert.equal(w.cultivar_target(),0);
 assert.equal(w.cultivar_at(17,17),1);
});

test('garden collection status distinguishes available primary seeds and discovered hybrids',async()=>{
 const {cultivarCollection}=await import('../src/garden-art.js');
 for(const mask of [3,7,11,15]){
   const entries=cultivarCollection(mask);
   assert.deepEqual(entries.map(e=>e.primary),[true,true,false,false]);
   assert.deepEqual(entries.map(e=>e.unlocked),[true,true,!!(mask&4),!!(mask&8)]);
   assert.equal(new Set(entries.map(e=>e.color)).size,4);
 }
});

test('cottage roof remains original on DW60 migration and paid expansion permits independent finishes',async()=>{
 const {restoreSnapshot,encodeSnapshot}=await import('../src/save.js');
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const old=(await readFile(new URL('./fixtures/dw60-developed-interchange.hex',import.meta.url),'utf8')).trim();
 const expected=(await readFile(new URL('./fixtures/dw73-developed-interchange.hex',import.meta.url),'utf8')).trim();
 assert.ok(restoreSnapshot(w,old));assert.equal(encodeSnapshot(w),expected);assert.equal(w.roof_finish(),0);
 const {atExpansionCounter}=await import('../e2e/fixtures.mjs');assert.ok(restoreSnapshot(w,await atExpansionCounter()));
 assert.equal(w.change_roof_finish(0,3),0);assert.equal(w.buy_cottage_expansion(),1);
 const coins=w.balance(),before=encodeSnapshot(w);
 assert.equal(w.change_roof_finish(0,4),2);assert.equal(w.change_roof_finish(1,3),3);
 assert.equal(encodeSnapshot(w),before);assert.equal(w.change_roof_finish(0,3),1);assert.equal(w.roof_finish(),3);
 assert.equal(w.balance(),coins);const saved=encodeSnapshot(w);assert.ok(restoreSnapshot(w,saved));assert.equal(encodeSnapshot(w),saved);
});

test('original roof finish mesh keeps all positions and changes only the palette',async()=>{
 const {roofPalette,ROOF_NAMES}=await import('../src/roof-art.js');const {buildIslandMesh}=await import('../src/scene-3d.js');
 assert.equal(ROOF_NAMES.length,4);assert.deepEqual(roofPalette(99),roofPalette(0));
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const {restoreSnapshot}=await import('../src/save.js');const {atExpansionCounter}=await import('../e2e/fixtures.mjs');
 assert.ok(restoreSnapshot(w,await atExpansionCounter()));assert.equal(w.buy_cottage_expansion(),1);
 const original=buildIslandMesh(w,1);for(let n=1;n<4;n++){
   assert.equal(w.change_roof_finish(n-1,n),1);const painted=buildIslandMesh(w,1);
   assert.equal(painted.length,original.length);assert.notDeepEqual(painted,original);
   for(let i=0;i<painted.length;i+=6)assert.deepEqual(painted.slice(i,i+3),original.slice(i,i+3));
 }
});

test('daily island care uses actual island actions and exact single-reward persistence',async()=>{
 const {decodeCareWord}=await import('../src/care-board.js');const {restoreSnapshot,encodeSnapshot}=await import('../src/save.js');
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const old=(await readFile(new URL('./fixtures/dw61-developed-interchange.hex',import.meta.url),'utf8')).trim();
 const expected=(await readFile(new URL('./fixtures/dw73-developed-interchange.hex',import.meta.url),'utf8')).trim();
 assert.ok(restoreSnapshot(w,old));assert.equal(encodeSnapshot(w),expected);assert.equal(decodeCareWord(w.care_word()),null);
 const {atCareLastShell}=await import('../e2e/fixtures.mjs');assert.ok(restoreSnapshot(w,await atCareLastShell()));
 assert.deepEqual(decodeCareWord(w.care_word()),{kind:1,shells:1,greeted:1,activity:1,claimed:0,complete:false});
 assert.equal(w.claim_care_reward(20270101),2);assert.equal(w.pickup(),1);assert.equal(decodeCareWord(w.care_word()).complete,true);
 const coins=w.balance();assert.equal(w.claim_care_reward(20270101),1);assert.equal(w.balance(),coins+40n);assert.equal(w.claim_care_reward(20270101),3);
 const saved=encodeSnapshot(w);assert.ok(restoreSnapshot(w,saved));assert.equal(encodeSnapshot(w),saved);
 w.clock_set(2027,1,2,5,0);w.refresh_day();assert.equal(w.claim_care_reward(20270101),4);assert.equal(w.care_rewards(),1);assert.equal(w.balance(),coins+40n);
});

test('daily care HUD text is derived from bounded progress and distinguishes earned and claimed',async()=>{
 const {careBadge}=await import('../src/care-board.js');
 assert.equal(careBadge(0),'Daily care · next at 5 AM');
 assert.equal(careBadge(1),'Daily care · 0/3 goals');
 assert.equal(careBadge(209),'Daily care · 2/3 goals');
 assert.equal(careBadge(225),'Daily care · claim ready');
 assert.equal(careBadge(481),'Daily care · reward claimed');
});

test('original fence art rotates rails and shared reviewed fence shop preserves stock and collision',async()=>{
 const {fenceParts}=await import('../src/fence-art.js');assert.equal(fenceParts(1).length,4);assert.notDeepEqual(fenceParts(1),fenceParts(2));
 const {restoreSnapshot,encodeSnapshot}=await import('../src/save.js');
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const old=(await readFile(new URL('./fixtures/dw62-developed-interchange.hex',import.meta.url),'utf8')).trim();
 const expected=(await readFile(new URL('./fixtures/dw73-developed-interchange.hex',import.meta.url),'utf8')).trim();
 assert.ok(restoreSnapshot(w,old));assert.equal(encodeSnapshot(w),expected);assert.equal(w.fence_owned(),0);
 const {atFenceSite}=await import('../e2e/fixtures.mjs');assert.ok(restoreSnapshot(w,await atFenceSite()));
 const t=w.fence_target(),x=(t-1)%32,z=Math.floor((t-1)/32),before=encodeSnapshot(w);
 assert.equal(w.fence_preview(t,0,1),1);assert.equal(encodeSnapshot(w),before);assert.equal(w.change_fence(t+1,0,1),5);
 assert.equal(w.change_fence(t,0,1),1);assert.equal(w.fence_stock(),7);assert.equal(w.fence_style_at(x,z),1);
 const saved=encodeSnapshot(w);assert.ok(restoreSnapshot(w,saved));assert.equal(encodeSnapshot(w),saved);assert.equal(w.change_fence(t,1,2),1);assert.equal(w.change_fence(t,2,0),2);assert.equal(w.fence_stock(),8);
});

test('atlas and original WebGL mesh follow checked fence rotation and lift',async()=>{
 const {buildIslandMesh}=await import('../src/scene-3d.js');const {describeMapTile}=await import('../src/map.js');const {restoreSnapshot}=await import('../src/save.js');
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const {atFenceSite}=await import('../e2e/fixtures.mjs');assert.ok(restoreSnapshot(w,await atFenceSite()));
 const t=w.fence_target(),x=(t-1)%32,z=Math.floor((t-1)/32),empty=buildIslandMesh(w,1);
 assert.equal(w.change_fence(t,0,1),1);assert.match(describeMapTile(w,x,z),/Cedar fence · east–west/);
 const horiz=buildIslandMesh(w,1);assert.ok(horiz.length>empty.length);
 assert.equal(w.change_fence(t,1,2),1);assert.match(describeMapTile(w,x,z),/Cedar fence · north–south/);
 const vert=buildIslandMesh(w,1);assert.equal(vert.length,horiz.length);assert.notDeepEqual(vert,horiz);
 assert.equal(w.change_fence(t,2,0),2);assert.deepEqual(buildIslandMesh(w,1),empty);
});

test('original copperwake migrates separately and uses real seasonal catch, donation and sale',async()=>{
 const {restoreSnapshot,encodeSnapshot}=await import('../src/save.js');const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const old=(await readFile(new URL('./fixtures/dw63-developed-interchange.hex',import.meta.url),'utf8')).trim(),expected=(await readFile(new URL('./fixtures/dw73-developed-interchange.hex',import.meta.url),'utf8')).trim();
 assert.ok(restoreSnapshot(w,old));assert.equal(encodeSnapshot(w),expected);assert.equal(w.copperwake_caught(),0);
 const {atCopperwakeCounter}=await import('../e2e/fixtures.mjs');assert.ok(restoreSnapshot(w,await atCopperwakeCounter()));
 assert.equal(w.copperwake_caught(),2);assert.equal(w.copperwake_count(),2);assert.equal(w.fish_count()+w.moonstripe_count(),0);
 assert.equal(w.donate_fish(20),1);assert.equal(w.collection_mask(),32);assert.equal(w.donate_fish(20),4);assert.equal(w.sale_quote(1024),260);
 assert.equal(w.sell_bundle(1024),1);assert.equal(w.copperwake_count(),0);assert.equal(w.balance(),260n);
 const saved=encodeSnapshot(w);assert.ok(restoreSnapshot(w,saved));assert.equal(encodeSnapshot(w),saved);assert.equal(w.copperwake_caught(),2);
});

test('original postcards decode shared Rust text and exact unread state',async()=>{
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const {postcardRows,mailBadge}=await import('../src/mail.js');
 const {encodeSnapshot,restoreSnapshot}=await import('../src/save.js');
 w.reset(42);assert.deepEqual(postcardRows(w),[]);assert.equal(mailBadge(0),'Island mail · 0 unread');
 w.clock_set(2027,1,1,5,0);w.refresh_day();
 const rows=postcardRows(w);assert.equal(rows.length,1);assert.equal(rows[0].label,'2027-01-01');assert.equal(rows[0].sender,'Alder Finch');assert.ok(rows[0].text.length>40);assert.equal(rows[0].read,false);
 const snapshot=encodeSnapshot(w);assert.ok(restoreSnapshot(w,snapshot));assert.deepEqual(postcardRows(w),rows);
});

test('original cottage mail mount is visible in WebGL geometry without read-time mesh changes',async()=>{
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const {restoreSnapshot}=await import('../src/save.js');const {buildIslandMesh,rgb}=await import('../src/scene-3d.js');
 const {mailboxParts,MAILBOX_BODY,MAILBOX_CAP,MAILBOX_SLOT,MAILBOX_BRASS}=await import('../src/mailbox-art.js');
 assert.equal(mailboxParts.length,4);assert.deepEqual(mailboxParts.map(p=>p[6]),[MAILBOX_BODY,MAILBOX_CAP,MAILBOX_SLOT,MAILBOX_BRASS]);
 const fixture=(await readFile(new URL('./fixtures/mail-counter.hex',import.meta.url),'utf8')).trim();assert.ok(restoreSnapshot(w,fixture));
 const before=buildIslandMesh(w,1);
 for(let i=0;i<4;i++){
   const [dx,y,dz,ww,h,dd,color]=mailboxParts[i],c=rgb(color);
   let found=false;
   for(let j=0;j<before.length;j+=6){
      if(Math.abs(before[j]-(13.5+dx))<=ww/2+.001&&Math.abs(before[j+1]-(y+h))<.001&&Math.abs(before[j+2]-(13.5+dz))<=dd/2+.001&&c.every((v,k)=>Math.abs(before[j+3+k]-v)<.001)){found=true;break;}
   }
   assert.ok(found,'missing original mailbox part '+i);
 }
 assert.equal(w.mail_read(w.mail_day(0),w.mail_code(0)&127),1);
 assert.deepEqual(buildIslandMesh(w,1),before);
});

test('wildlife guide uses actual Rust hour and season rules and protects undiscovered names',async()=>{
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const {guideRows}=await import('../src/wildlife-guide.js');
 w.reset(42);w.clock_set(2027,7,1,7,59);w.refresh_day();
 const before=guideRows(w);assert.deepEqual(before.map(row=>row.active),[false,false,true,true,true,true]);
 assert.equal(before[5].name,'Summer dawn fish');assert.ok(before[5].window.includes('June-August'));
 w.clock_set(2027,7,1,8,0);w.refresh_day();assert.deepEqual(guideRows(w).map(row=>row.active),[true,false,true,true,true,false]);
 w.clock_set(2027,11,1,18,0);w.refresh_day();assert.deepEqual(guideRows(w).map(row=>row.active),[false,true,true,true,false,false]);
});

test('weather outlook is the exact next civil intervals from real Rust and truncates at the final date',async()=>{
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const {outlookRows,WEATHER}=await import('../src/weather.js');w.reset(42);w.clock_set(2027,11,30,23,59);
 const rows=outlookRows(w);assert.deepEqual(rows.map(r=>[r.day,r.minute]),[[20271201,0],[20271201,180]]);
 w.clock_set(2027,12,1,0,0);assert.equal(rows[0].kind,w.clock_weather());assert.ok(rows[0].label.endsWith(WEATHER[w.clock_weather()]));
 w.clock_set(9999,12,31,23,59);assert.deepEqual(outlookRows(w),[]);
});

test('original shared neighbor banter includes eighteen unique bounded lines per resident',async()=>{
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const {conversationText}=await import('../src/resident.js');
 const lines=new Set();for(const who of [1,2])for(let code=1;code<=18;code++){const text=conversationText(w,who,code);assert.ok(text.length>=20&&text.length<=128);lines.add(text);}
 assert.equal(lines.size,36);assert.equal(conversationText(w,1,0),'');assert.equal(conversationText(w,2,19),'');
});

test('Tideglass Trail catalog and reviewed stamps follow actual shared Rust state',async()=>{
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const {trailStations,trailReview,trailStatus}=await import('../src/trail.js');
 const {restoreSnapshot,encodeSnapshot}=await import('../src/save.js');
 const {atFinalTrailStation}=await import('../e2e/fixtures.mjs');
 assert.deepEqual(trailStations(w).map(r=>[r.x,r.z]),[[15,2],[29,15],[16,29],[2,16]]);
 assert.ok(restoreSnapshot(w,await atFinalTrailStation()));w.clock_set(2027,1,2,12,0);
 const r=trailReview(w);assert.equal(trailStatus(r),'Tideglass Trail · 3/4');assert.deepEqual(r,{day:20270102,station:4,visits:7,badges:0,completed:0});
 assert.equal(w.trail_stamp(r.day,r.station),2);assert.equal(trailStatus(trailReview(w)),'Tideglass Trail · Complete');
 const snapshot=encodeSnapshot(w);assert.ok(restoreSnapshot(w,snapshot));assert.equal(trailReview(w).badges,1);
 w.clock_set(2027,1,3,12,0);w.refresh_day();assert.equal(trailStatus(trailReview(w)),'Tideglass Trail · Saturday');
});

test('Tideglass trail original inlays occupy all four shores without a mesh rebuild on stamping',async()=>{
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const {restoreSnapshot}=await import('../src/save.js');const {buildIslandMesh,rgb}=await import('../src/scene-3d.js');const {trailStations}=await import('../src/trail.js');const {trailMarkerParts}=await import('../src/trail-art.js');
 const {atFinalTrailStation}=await import('../e2e/fixtures.mjs');assert.ok(restoreSnapshot(w,await atFinalTrailStation()));w.clock_set(2027,1,2,12,0);
 const mesh=buildIslandMesh(w,0);for(const station of trailStations(w))for(const [dx,dz,ww,dd,color]of trailMarkerParts){
  const x=station.x+.5+dx-ww/2,z=station.z+.5+dz-dd/2,c=rgb(color);
  let found=false;for(let i=0;i<mesh.length;i+=6)if(Math.abs(mesh[i]-x)<.001&&Math.abs(mesh[i+1]-.03)<.001&&Math.abs(mesh[i+2]-z)<.001&&c.every((v,j)=>Math.abs(mesh[i+3+j]-v)<.001)){found=true;break;}
  assert.ok(found);
 }
 assert.equal(w.trail_stamp(20270102,4),2);assert.deepEqual(buildIslandMesh(w,0),mesh);
});

test('original seasonal keepsake gallery displays only earned shared colors and remains portable',async()=>{
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const {restoreSnapshot,encodeSnapshot}=await import('../src/save.js');
 const {atFinalTrailStation}=await import('../e2e/fixtures.mjs');
 const {keepsakeGallery}=await import('../src/trail-art.js');
 assert.ok(restoreSnapshot(w,await atFinalTrailStation()));w.clock_set(2027,1,2,12,0);
 assert.deepEqual(keepsakeGallery(w,6),[]);
 assert.equal(w.trail_stamp(20270102,4),2);const slots=keepsakeGallery(w,6);
 assert.equal(slots.length,4);assert.deepEqual(slots.map(s=>s.earned),[true,false,false,false]);assert.equal(slots[0].color,'#a4d6e5');
 const snapshot=encodeSnapshot(w);assert.ok(restoreSnapshot(w,snapshot));assert.deepEqual(keepsakeGallery(w,6),slots);
 assert.equal(keepsakeGallery(w,8)[0].x-slots[0].x,1);
});

test('original avatar appearance palette and silhouette change only the actor mesh',async()=>{
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const {appearanceVisual,appearanceFields,appearanceWord,appearanceOptions}=await import('../src/appearance.js');
 const {buildExplorerMesh,buildIslandMesh}=await import('../src/scene-3d.js');
 const {restoreSnapshot,encodeSnapshot}=await import('../src/save.js');const {atCounterWithGoods}=await import('../e2e/fixtures.mjs');
 assert.ok(restoreSnapshot(w,await atCounterWithGoods()));
 const before=buildIslandMesh(w,0),actor=buildExplorerMesh(0,false,false,false,0,appearanceVisual(w,0));
 const code=appearanceWord([4,2,1,3]);assert.deepEqual(appearanceFields(code),[4,2,1,3]);
 assert.deepEqual(appearanceVisual(w,code),{skin:'#634135',hair:'#c2874d',eyes:'#456f70',style:3});
 assert.equal(appearanceOptions(w,0).length,5);assert.equal(appearanceOptions(w,3).length,4);
 assert.equal(w.appearance_change(0,code),1);
 const changed=buildExplorerMesh(0,false,false,false,0,appearanceVisual(w,code));
 assert.notDeepEqual(changed,actor);assert.deepEqual(buildIslandMesh(w,0),before);
 const save=encodeSnapshot(w);assert.ok(restoreSnapshot(w,save));assert.deepEqual(buildExplorerMesh(0,false,false,false,0,appearanceVisual(w,w.appearance_code())),changed);
});

test('island review uses shared bounded scores and updates only after a genuine contribution',async()=>{
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const {restoreSnapshot,encodeSnapshot}=await import('../src/save.js');
 const {readIslandReview}=await import('../src/island-review.js');
 w.reset(42);const fresh=readIslandReview(w);assert.equal(fresh.total,0);assert.equal(fresh.rating,1);assert.equal(fresh.measures.length,5);
 const file=(await readFile(new URL('./fixtures/dw21-fossil-counter.hex',import.meta.url),'utf8')).trim();
 assert.ok(restoreSnapshot(w,file));const saved=encodeSnapshot(w),before=readIslandReview(w);
 assert.equal(encodeSnapshot(w),saved);assert.equal(w.donate_fossil(),1);
 assert.equal(w.island_review_word(2),before.total);
 const updated=readIslandReview(w);assert.equal(updated.total,before.total+3);assert.equal(updated.measures[3].score,before.measures[3].score+3);
 assert.ok(restoreSnapshot(w,encodeSnapshot(w)));assert.deepEqual(readIslandReview(w),updated);
});

test('reviewed material requests conserve distinct resources and reject stale or duplicate commits',async()=>{
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const {restoreSnapshot,encodeSnapshot}=await import('../src/save.js');
 for(const [item,day,kind,reward] of [['stone',20270107,3,90],['wood',20270114,4,110]]){
  const fixture=(await readFile(new URL('./fixtures/mira-'+item+'-request.hex',import.meta.url),'utf8')).trim();
  assert.ok(restoreSnapshot(w,fixture));const cash=w.balance(),before=encodeSnapshot(w);
  assert.equal(w.mira_errand_kind(),kind);assert.equal(w.mira_errand_reward(),reward);
  assert.equal(w.reviewed_mira_errand(day-1,1,kind),2);assert.equal(w.reviewed_mira_errand(day,1,1),2);assert.equal(encodeSnapshot(w),before);
  assert.equal(w.reviewed_mira_errand(day,1,kind),1);assert.ok(restoreSnapshot(w,encodeSnapshot(w)));
  assert.equal(w.reviewed_mira_errand(day,1,kind),2);assert.equal(w.reviewed_mira_errand(day,2,kind),1);assert.equal(w.balance(),cash+BigInt(reward));
  assert.equal(w.reviewed_mira_errand(day,2,kind),2);assert.equal(w.mira_errands(),1);
  assert.ok(restoreSnapshot(w,encodeSnapshot(w)));assert.equal(w.mira_errand_status(),3);
 }
});

test('Northlight pier uses real earned coins, original planks, reachable ocean fishing, and exact portable restore',async()=>{
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const {restoreSnapshot,encodeSnapshot}=await import('../src/save.js');
 const {atExpansionCounter,atNorthlightPier}=await import('../e2e/fixtures.mjs');
 const {buildIslandMesh}=await import('../src/scene-3d.js');const {describeMapTile}=await import('../src/map.js');
 assert.ok(restoreSnapshot(w,await atExpansionCounter()));const before=buildIslandMesh(w,0),cash=w.balance();
 assert.equal(w.build_pier(),1);assert.equal(w.balance(),cash-240n);assert.equal(w.build_pier(),3);
 assert.equal(w.cell(15,0),3);assert.equal(w.cell(16,0),3);assert.equal(w.cell(14,0),0);
 assert.equal(describeMapTile(w,15,0),'B1 · Northlight pier');
 assert.notDeepEqual(buildIslandMesh(w,0),before);
 assert.ok(restoreSnapshot(w,await atNorthlightPier()));for(let i=0;i<15;i++)w.step(0,-100,1);
 assert.equal(Math.floor(w.z()/1000),0);assert.equal(w.toggle_rod(),1);assert.equal(w.fish_action(),2);
 assert.ok(restoreSnapshot(w,encodeSnapshot(w)));assert.equal(w.north_pier(),1);assert.equal(Math.floor(w.z()/1000),0);
});

test('monthly Northlight Catch Day counts real retained pier fish, preserves distinct reward, and rejects replay',async()=>{
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const {atNorthlightPier}=await import('../e2e/fixtures.mjs');const {restoreSnapshot,encodeSnapshot}=await import('../src/save.js');
 assert.ok(restoreSnapshot(w,await atNorthlightPier()));w.clock_set(2027,1,17,8,0);w.refresh_day();
 for(let i=0;i<15;i++)w.step(0,-100,1);assert.equal(w.catch_day_review_word(1),1);
 assert.equal(w.toggle_rod(),1);const cash=w.balance();assert.equal(w.catch_day_claim(20270117),2);
 for(let i=0;i<3;i++){assert.equal(w.fish_action(),2);for(let n=0;n<300&&w.fishing_status()!==2;n++)w.step(0,0,0);assert.equal(w.fish_action(),4);assert.equal(w.catch_day_review_word(2),i+1);}
 w.toggle_rod();assert.ok(restoreSnapshot(w,encodeSnapshot(w)));
 assert.equal(w.catch_day_claim(20270116),4);assert.equal(w.catch_day_claim(20270117),1);assert.equal(w.balance(),cash+120n);
 assert.equal(w.catch_day_claim(20270117),3);assert.equal(w.catch_day_review_word(4),1);assert.ok(restoreSnapshot(w,encodeSnapshot(w)));
 assert.equal(w.catch_day_review_word(3),1);assert.equal(w.fish_count(),3);
 w.clock_set(2027,2,21,8,0);w.refresh_day();assert.equal(w.catch_day_review_word(2),0);assert.equal(w.catch_day_review_word(5),1);
});

test('earned Northlight pennant uses shared original art and survives portable restore',async()=>{
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const {restoreSnapshot,encodeSnapshot}=await import('../src/save.js');const {fishingPennants}=await import('../src/catch-day-art.js');
 const data=(await readFile(new URL('./fixtures/catch-day-ready.hex',import.meta.url),'utf8')).trim();
 assert.ok(restoreSnapshot(w,data));w.clock_set(2027,1,17,12,0);
 assert.deepEqual(fishingPennants(w,6),[]);assert.equal(w.catch_day_claim(20270117),1);
 const flags=fishingPennants(w,6);assert.equal(flags.length,1);assert.equal(flags[0].color,'#365e80');assert.equal(flags[0].index,0);
 assert.ok(restoreSnapshot(w,encodeSnapshot(w)));assert.deepEqual(fishingPennants(w,6),flags);
 assert.equal(fishingPennants(w,8)[0].x-flags[0].x,1);
});

test('event calendar uses authoritative local dates, open windows and pier prerequisite',async()=>{
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const {eventCalendarRows}=await import('../src/events.js');const {encodeSnapshot}=await import('../src/save.js');
 w.reset(42);w.clock_set(2027,1,2,4,59);w.refresh_day();const before=encodeSnapshot(w);
 assert.deepEqual(eventCalendarRows(w).map(r=>r.label),['Tideglass Trail · Jan 2, 2027 · 05:00–22:00','Northlight Catch Day · Jan 17, 2027 · 08:00–17:00 · Build Northlight pier first']);assert.equal(encodeSnapshot(w),before);
 w.clock_set(2027,1,2,5,0);w.refresh_day();assert.match(eventCalendarRows(w)[0].label,/Open now$/);
 w.clock_set(2027,1,2,22,0);assert.equal(eventCalendarRows(w)[0].date,20270109);
 w.clock_set(9999,12,31,23,59);assert.deepEqual(eventCalendarRows(w),[]);
});

test('DW71 additional lifetime stamps migrate genuine DW70 saves without changing their layout',async()=>{
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const {restoreSnapshot,encodeSnapshot}=await import('../src/save.js');
 const old=(await readFile(new URL('./fixtures/dw70-developed-interchange.hex',import.meta.url),'utf8')).trim();
 const now=(await readFile(new URL('./fixtures/dw73-developed-interchange.hex',import.meta.url),'utf8')).trim();
 assert.ok(restoreSnapshot(w,old));assert.equal(encodeSnapshot(w),now);
 const ready=(await readFile(new URL('./fixtures/catch-day-ready.hex',import.meta.url),'utf8')).trim();
 assert.ok(restoreSnapshot(w,ready));w.clock_set(2027,1,17,12,0);assert.equal(w.milestone_target(15),0);
 assert.equal(w.claim_milestone(12),0);assert.equal(w.claim_milestone(13),1);assert.equal(w.catch_day_claim(20270117),1);
 assert.equal(w.claim_milestone(12),1);assert.equal(w.claim_milestone(12),2);assert.equal(w.claim_milestone(13),2);
 const saved=encodeSnapshot(w);assert.equal(saved.length,5974);assert.ok(restoreSnapshot(w,saved));assert.equal(encodeSnapshot(w),saved);
 assert.equal(w.island_stamps(),2);assert.equal(w.balance(),460n);
});

test('earned fishing pennants contribute to flourishing care without duplicate rewards',async()=>{
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const {restoreSnapshot,encodeSnapshot}=await import('../src/save.js');const data=(await readFile(new URL('./fixtures/catch-day-ready.hex',import.meta.url),'utf8')).trim();
 assert.ok(restoreSnapshot(w,data));w.clock_set(2027,1,17,12,0);
 const fields=()=>{w.island_review_prepare();return Array.from({length:8},(_,i)=>w.island_review_word(i));};const before=fields();
 assert.equal(w.catch_day_claim(20270117),1);const after=fields();assert.deepEqual(after.slice(3,7),before.slice(3,7));assert.equal(after[7],before[7]+2);assert.equal(after[2],before[2]+2);
 const saved=encodeSnapshot(w);assert.ok(restoreSnapshot(w,saved));assert.deepEqual(fields(),after);assert.equal(w.catch_day_claim(20270117),3);assert.deepEqual(fields(),after);
});

test('maximum chest transfer follows real capacity and partial occupied pocket slots without mutation',async()=>{
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const {restoreSnapshot,encodeSnapshot}=await import('../src/save.js');const data=(await readFile(new URL('./fixtures/dw72-expanded-chest.hex',import.meta.url),'utf8')).trim();
 assert.ok(restoreSnapshot(w,data));const saved=encodeSnapshot(w);
 assert.equal(w.storage_max_transfer(1,0),120);assert.equal(w.storage_max_transfer(1,1),0);assert.equal(w.storage_max_transfer(999,0),0);assert.equal(w.storage_max_transfer(1,9),0);
 assert.equal(encodeSnapshot(w),saved);assert.equal(w.storage_transfer(1,120,0),1);assert.equal(w.storage_max_transfer(1,1),120);
 assert.equal(w.storage_transfer(1,120,1),1);assert.equal(encodeSnapshot(w),saved);
});

test('original friendship portrait geometry appears only for earned resident bits',async()=>{
 const {friendshipPortraits}=await import('../src/room-art.js');
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 w.reset(42);assert.deepEqual(friendshipPortraits(w),[]);
 for(const bits of [1,2,3]){
  const parts=friendshipPortraits({friendship_mementos:()=>bits,memento_color:w.memento_color});
  assert.equal(parts.length,(bits&1?8:0)+(bits&2?10:0));
  assert.ok(parts.every(p=>p.x>=0.2&&p.x+p.w<2&&p.y>=.57&&p.y+p.h<1.5));
  for(let id=0;id<2;id++)if(bits&(1<<id))assert.equal(parts.find(p=>p.id===id).color,'#'+w.memento_color(id,0).toString(16).padStart(6,'0'));
 }
});

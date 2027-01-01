import {test} from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {project,inputVector} from '../src/world.js';
test('camera keeps explorer centered and moves ground by camera translation',()=>{
 assert.ok(Math.abs(project(16,16,0,16,16,1000,700)[1]-385)<1e-9);
 assert.ok(project(17,16,0,16,16,1000,700)[0]>500);
 assert.ok(project(16,15,0,16,16,1000,700)[1]<385);
 assert.ok(project(16,16,1,16,16,1000,700)[1]<385);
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
 for(const bad of [null,'',saved.slice(0,-2),saved.replace(/^../,'zz'),saved.replace(/^../,'00')]){
  assert.equal(restoreSnapshot(w,bad),false);assert.equal(w.x(),old);
 }
});

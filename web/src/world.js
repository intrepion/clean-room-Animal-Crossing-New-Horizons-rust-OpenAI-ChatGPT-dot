import {SAVE_KEY,encodeSnapshot,restoreSnapshot} from './save.js';
import {VIEWS,nextView,viewUnit,project,follow} from './camera.js';
export {project} from './camera.js';
// Original procedural art; all world rules are in Rust.
import {InputGate,inputVector} from './input.js';
import {makeMap} from './map.js';
export {inputVector} from './input.js';
export async function start(root) {
  const canvas=root.querySelector('canvas'),ctx=canvas.getContext('2d',{alpha:false});
  const response=await fetch(root.dataset.base+root.dataset.wasm);
  if(!response.ok) throw Error('WASM request failed');
  const {instance}=await WebAssembly.instantiate(await response.arrayBuffer());
  const world=instance.exports;
  world.reset(42);
  const ready=root.querySelector('#ready'),shells=root.querySelector('#shells'),message=root.querySelector('#message');
  const saveButton=root.querySelector('#save');
  let saveAllowed=true,lastX=world.x(),lastZ=world.z(),lastShells=world.shells();
  try {
    const stored=localStorage.getItem(SAVE_KEY);
    if(stored!==null&&!restoreSnapshot(world,stored)){
      saveAllowed=false;saveButton.textContent='Replace damaged save';
      message.textContent='Your old island save is damaged. It has not been overwritten.';
    }else if(stored!==null){message.textContent='Welcome back to your island.';}
  }catch{saveAllowed=false;message.textContent='Local storage is unavailable. You can still explore.';}
  shells.textContent=String(world.shells());
  lastX=world.x();lastZ=world.z();lastShells=world.shells();
  function persist(explicit=false){
    if(!explicit&&!saveAllowed)return;
    try{
      const value=encodeSnapshot(world);
      localStorage.setItem(SAVE_KEY,value);
      saveAllowed=true;saveButton.textContent='Save island';
      lastX=world.x();lastZ=world.z();lastShells=world.shells();
      if(explicit)message.textContent='Island saved on this device.';
    }catch{message.textContent='Island could not be saved. Local storage may be full or disabled.';}
  }
  const flush=()=>{if(world.x()!==lastX||world.z()!==lastZ||world.shells()!==lastShells)persist();};
  saveButton.addEventListener('click',()=>persist(true));
  setInterval(flush,1000);
  addEventListener('pagehide',flush);
  ready.textContent='Island ready';
  const keys=new Set(); const pointers=new Map(); let cx=world.x()/1000,cz=world.z()/1000,previous=performance.now(),acc=0,lastAction=false,face=1,phase=0;
  let width=1,height=1,viewIndex=0,lastCamera=false,lastPickup=false,lastPocket=false,paused=false;
  const gate=new InputGate();
  const pauseButton=root.querySelector('#pause'),pauseScreen=root.querySelector('#pause-screen');
  const minimap=root.querySelector('#minimap'),mapButton=root.querySelector('#map-toggle');
  const mapUpdate=makeMap(world,minimap.querySelector('canvas'),minimap.querySelector('figcaption'));
  function toggleMap(){minimap.hidden=!minimap.hidden;mapButton.setAttribute('aria-pressed',String(!minimap.hidden));if(!minimap.hidden)mapUpdate();}
  mapButton.addEventListener('click',toggleMap);mapUpdate();

  const pockets=root.querySelector('#pockets'),pocketsButton=root.querySelector('#open-pockets'),pocketsGrid=root.querySelector('#pocket-grid');
  function drawPockets(){
    pocketsGrid.replaceChildren();
    let used=0;
    for(let i=0;i<world.pocket_slots();i++){
      const count=world.pocket_stack(i),slot=document.createElement('li');
      slot.className='pocket-slot';
      slot.textContent=count?'◒ '+count:'·';
      slot.setAttribute('aria-label',count?('Slot '+(i+1)+': '+count+(count===1?' shell':' shells')):'Slot '+(i+1)+': empty');
      if(count){slot.classList.add('occupied');used++;}
      pocketsGrid.append(slot);
    }
    root.querySelector('#pocket-total').textContent=used+' / '+world.pocket_slots()+' slots · '+world.shells()+(world.shells()===1?' shell':' shells');
  }
  function togglePockets(){
    if(paused)return;
    if(pockets.open){pockets.close();return;}
    clearInput();drawPockets();pockets.showModal();flush();
  }
  pocketsButton.addEventListener('click',togglePockets);
  pockets.addEventListener('close',()=>{clearInput();previous=performance.now();if(!paused)pocketsButton.focus();});
  pockets.querySelector('button').addEventListener('click',()=>pockets.close());
  const clearInput=()=>{keys.clear();pointers.clear();gate.reset();lastAction=false;lastCamera=false;lastPickup=false;lastPocket=false;acc=0;};
  function setPaused(value){
    if(paused===value)return;
    paused=value;if(value&&pockets.open)pockets.close();clearInput();previous=performance.now();
    pauseScreen.hidden=!paused;pauseButton.textContent=paused?'Resume':'Pause';
    pauseButton.setAttribute('aria-pressed',String(paused));
    if(paused){pauseScreen.querySelector('button').focus();flush();}
    else{pauseButton.focus();root.querySelector('#ready').textContent='Island ready';}
  }
  pauseButton.addEventListener('click',()=>setPaused(!paused));
  pauseScreen.querySelector('button').addEventListener('click',()=>setPaused(false));
  const cameraButton=root.querySelector('#camera');
  function cycleCamera(){viewIndex=nextView(viewIndex);cameraButton.textContent='View: '+VIEWS[viewIndex].label;cameraButton.setAttribute('aria-label','Change camera view, current '+VIEWS[viewIndex].label);}
  cameraButton.addEventListener('click',cycleCamera);
  function resize(){const box=canvas.getBoundingClientRect(),ratio=Math.min(devicePixelRatio||1,2);width=box.width;height=box.height;canvas.width=Math.round(width*ratio);canvas.height=Math.round(height*ratio);ctx.setTransform(ratio,0,0,ratio,0,0);}
  new ResizeObserver(resize).observe(canvas);resize();
  function interact(){if(paused||pockets.open)return;const result=world.interact();message.textContent=['Nothing close enough yet.','A shell! Use Pick up to collect it.','A sturdy coastal tree.','A smooth weathered stone.','Your little cottage awaits.'][result];}
  function pickup(){if(paused||pockets.open)return;const result=world.pickup();message.textContent=result===1?'A pretty shell! You tucked it safely away.':result===2?'Your pockets are full.':'There is nothing loose within reach.';shells.textContent=String(world.shells());if(result===1)persist();}
  addEventListener('keydown',e=>{
    const key=e.key.toLowerCase();
    if(key==='escape'&&!e.repeat){e.preventDefault();if(pockets.open)pockets.close();else setPaused(!paused);return;}
    if(key==='i'&&!e.repeat){e.preventDefault();togglePockets();return;}
    if(key==='m'&&!e.repeat){e.preventDefault();if(!paused&&!pockets.open)toggleMap();return;}
    if(!['w','a','s','d','arrowup','arrowleft','arrowdown','arrowright','shift','e','c','f'].includes(key))return;
    e.preventDefault();if(paused||pockets.open||e.repeat&&!keys.has(key))return;
    keys.add(key);if(key==='e'&&!e.repeat)interact();if(key==='c'&&!e.repeat)cycleCamera();if(key==='f'&&!e.repeat)pickup();
  });
  addEventListener('keyup',e=>keys.delete(e.key.toLowerCase()));
  addEventListener('blur',()=>setPaused(true));
  document.addEventListener('visibilitychange',()=>{if(document.hidden)setPaused(true);});
  root.querySelectorAll('[data-dir]').forEach(button=>{
    button.addEventListener('pointerdown',e=>{if(paused||pockets.open)return;button.setPointerCapture(e.pointerId);pointers.set(e.pointerId,button.dataset.dir.split(',').map(Number));});
    for(const name of ['pointerup','pointercancel','lostpointercapture'])button.addEventListener(name,e=>pointers.delete(e.pointerId));
  });
  root.querySelector('#action').addEventListener('click',interact);
  root.querySelector('#pickup').addEventListener('click',pickup);
  const p=(x,z,y=0)=>project(x,z,y,cx,cz,width,height,VIEWS[viewIndex]);
  const ellipse=(x,y,rx,ry,color)=>{ctx.fillStyle=color;ctx.beginPath();ctx.ellipse(x,y,Math.max(.1,rx),Math.max(.1,ry),0,0,Math.PI*2);ctx.fill();};
  const poly=(points,color)=>{ctx.fillStyle=color;ctx.beginPath();points.forEach(([x,y],i)=>i?ctx.lineTo(x,y):ctx.moveTo(x,y));ctx.closePath();ctx.fill();};
  function feature(n,x,z) {
    const [px,py,s]=p(x+.5,z+.5),u=viewUnit(width,height)*s;
    ellipse(px+u*.09,py+u*.07,u*.51,u*.18,'#315d4230');
    if(n===1){
      poly([[px-u*.12,py],[px+u*.13,py],[px+u*.1,py-u*1.42],[px-u*.1,py-u*1.42]],'#906844');
      ellipse(px,py-u*1.45,u*.66,u*.67,'#377b54');
      ellipse(px-u*.27,py-u*1.62,u*.43,u*.51,'#54965a');
      ellipse(px+u*.23,py-u*1.66,u*.43,u*.5,'#4f945e');
      ellipse(px-u*.12,py-u*1.85,u*.42,u*.36,'#78ab61');
      ellipse(px+u*.24,py-u*1.43,u*.08,u*.08,'#f2aa65');
    } else if(n===2){
      poly([[px-u*.37,py],[px-u*.44,py-u*.22],[px-u*.14,py-u*.46],[px+u*.22,py-u*.37],[px+u*.39,py-u*.16],[px+u*.27,py]],'#93a59c');
      poly([[px-u*.44,py-u*.22],[px-u*.14,py-u*.46],[px+u*.22,py-u*.37],[px,py-u*.22]],'#c0cfc2');
    } else if(n===3){
      ellipse(px,py-u*.09,u*.18,u*.11,'#f8d9bd');ellipse(px-u*.02,py-u*.1,u*.105,u*.08,'#e6b2a0');
    } else if(n===4){
      poly([[px-u*.68,py],[px+u*.68,py],[px+u*.68,py-u*.94],[px-u*.68,py-u*.94]],'#f7dfb0');
      poly([[px-u*.86,py-u*.85],[px,py-u*1.55],[px+u*.86,py-u*.85]],'#c77755');
      poly([[px-u*.16,py],[px+u*.19,py],[px+u*.19,py-u*.58],[px-u*.16,py-u*.58]],'#678c7c');
      ellipse(px+u*.37,py-u*.56,u*.14,u*.15,'#8dc5c7');
    }
  }
  function player(moving) {
    const [px,py,s]=p(world.x()/1000,world.z()/1000),u=viewUnit(width,height)*s, bob=moving?Math.sin(phase)*u*.035:0;
    ellipse(px,py+u*.05,u*.31,u*.12,'#315d4250');
    const stride=moving?Math.sin(phase)*u*.10:0;
    ellipse(px-u*.11+stride,py-u*.09,u*.10,u*.13,'#554c57');
    ellipse(px+u*.11-stride,py-u*.09,u*.10,u*.13,'#554c57');
    ellipse(px,py-u*.34+bob,u*.27,u*.31,'#dd9b59');
    ellipse(px-u*.27,py-u*.38+bob,u*.09,u*.18,'#e5b495');
    ellipse(px+u*.27,py-u*.38+bob,u*.09,u*.18,'#e5b495');
    ellipse(px,py-u*.76+bob,u*.30,u*.30,'#e6b997');
    ellipse(px,py-u*.91+bob,u*.32,u*.23,'#664a41');
    ellipse(px,py-u*.64+bob,u*.13,u*.065,'#f4c9a8');
    ellipse(px+face*u*.09,py-u*.75+bob,u*.025,u*.035,'#423e36');
    ellipse(px+face*u*.22,py-u*.75+bob,u*.025,u*.035,'#423e36');
    ellipse(px-u*.18,py-u*.35+bob,u*.17,u*.24,'#548e9f');
  }
  function draw(moving) {
    const grad=ctx.createLinearGradient(0,0,0,height);grad.addColorStop(0,'#b8dedb');grad.addColorStop(.26,'#7bc5c0');grad.addColorStop(1,'#70b5c3');ctx.fillStyle=grad;ctx.fillRect(0,0,width,height);
    const x0=Math.floor(cx)-12,x1=Math.floor(cx)+13,z0=Math.ceil(cz-VIEWS[viewIndex].far),z1=Math.floor(cz)+14;
    for(let z=z0;z<z1;z++)for(let x=x0;x<x1;x++){
      const n=world.cell(x,z)%8;
      if(n===0)continue;
      const parity=(x*13+z*7)&3;
      const color=n===1?['#e9ce96','#ecd39c','#ead098','#e9d19a'][parity]:['#81b66c','#84b970','#82b76d','#83b86f'][parity];
      poly([p(x,z),p(x+1.015,z),p(x+1.015,z+1.015),p(x,z+1.015)],color);
      if(n===2&&((x*17+z*13)%5===0)){const [a,b,s]=p(x+.3,z+.48);ellipse(a,b,width*.004*s,width*.002*s,'#72a65f');}
    }
    const wz=world.z()/1000;
    for(let z=z0;z<z1;z++){
      for(let x=x0;x<x1;x++){const n=Math.floor(world.cell(x,z)/8);if(n!==0&&z+.5<=wz)feature(n,x,z);}
      if(Math.floor(wz)===z)player(moving);
      for(let x=x0;x<x1;x++){const n=Math.floor(world.cell(x,z)/8);if(n!==0&&z+.5>wz)feature(n,x,z);}
    }
  }
  function frame(now){
    const elapsed=Math.max(0,Math.min(100,now-previous));previous=now;
    if(paused){draw(false);requestAnimationFrame(frame);return;}
    const gamepad=gate.read(Array.from(navigator.getGamepads?.()||[]).find(Boolean));
    if(gamepad?.buttons[2]?.pressed&&!lastPocket){togglePockets();lastPocket=true;draw(false);requestAnimationFrame(frame);return;}
    lastPocket=!!gamepad?.buttons[2]?.pressed;
    if(pockets.open){acc=0;draw(false);requestAnimationFrame(frame);return;}
    acc+=elapsed;
    const touch=[...pointers.values()].reduce((a,b)=>[a[0]+b[0],a[1]+b[1]],[0,0]);
    const [dx,dz,run]=inputVector(keys,touch,gamepad);
    if(dx)face=Math.sign(dx);
    if(gamepad?.buttons[0]?.pressed&&!lastAction)interact();
    lastAction=!!gamepad?.buttons[0]?.pressed;
    if(gamepad?.buttons[3]?.pressed&&!lastPickup)pickup();
    lastPickup=!!gamepad?.buttons[3]?.pressed;
    const cameraTilt=Math.abs(gamepad?.axes?.[3]??0)>.65;
    if(cameraTilt&&!lastCamera)cycleCamera();
    lastCamera=cameraTilt;
    while(acc>=1000/60){world.step(dx,dz,run?1:0);acc-=1000/60;if(dx||dz)phase+=run?.26:.18;}
    cx=follow(cx,world.x()/1000,elapsed);cz=follow(cz,world.z()/1000,elapsed);if(!minimap.hidden)mapUpdate();draw(!!(dx||dz));requestAnimationFrame(frame);
  }
  requestAnimationFrame(frame);
  if('serviceWorker' in navigator){
    navigator.serviceWorker.register(root.dataset.base+'sw.js').catch(()=>{});
  }
}

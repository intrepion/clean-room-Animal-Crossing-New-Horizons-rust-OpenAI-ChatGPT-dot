// Input policy: intentional input source precedence, a bounded analog dead zone,
// and a fresh neutral observation after focus loss or controller changes.
const directions=['w','a','s','d','arrowup','arrowdown','arrowleft','arrowright'];
const axis=n=>Number.isFinite(n)&&Math.abs(n)>.15?Math.round(Math.max(-1,Math.min(1,n))*100):0;
// Standard Gamepad indices are physical bottom/right/left/top. Printed face
// labels differ between Xbox-style and Switch-style controllers.
export const CONTROLLER_PROFILES=Object.freeze({
 standard:Object.freeze({interact:0,run:1,pockets:2,pickup:3,label:'Xbox-style'}),
 switch:Object.freeze({interact:1,run:0,pockets:3,pickup:2,label:'Switch-style'})
});
export function controllerProfile(value){return value==='switch'?'switch':'standard';}
export function rolePressed(gamepad,role,profile='standard'){
 const index=CONTROLLER_PROFILES[controllerProfile(profile)][role];
 return typeof index==='number'&&!!gamepad?.buttons?.[index]?.pressed;
}
export function standardPad(pads){return Array.from(pads||[]).find(p=>p?.mapping==='standard');}
export function inputVector(keys,touch,gamepad,profile='standard'){
 const keyboard=directions.some(k=>keys.has(k));
 const dx=(keys.has('d')||keys.has('arrowright')?100:0)-(keys.has('a')||keys.has('arrowleft')?100:0);
 const dz=(keys.has('s')||keys.has('arrowdown')?100:0)-(keys.has('w')||keys.has('arrowup')?100:0);
 const activeTouch=touch.some(v=>v!==0);
 const source=keyboard?[dx,dz]:activeTouch?touch:[axis(gamepad?.axes?.[0]),axis(gamepad?.axes?.[1])];
 return [...source.map(n=>Math.max(-100,Math.min(100,n))),keys.has('shift')||rolePressed(gamepad,'run',profile)];
}
export function neutral(gamepad){
 return !gamepad || (!(gamepad.axes||[]).some(n=>axis(n)!==0)&&!(gamepad.buttons||[]).some(b=>b.pressed));
}
export class InputGate {
 #id=null; #armed=false;
 reset(){this.#armed=false;}
 read(gamepad){
  if(!gamepad){this.#id=null;this.reset();return null;}
  const identity=String(gamepad.index)+':'+gamepad.id;
  if(identity!==this.#id){this.#id=identity;this.reset();}
  if(!this.#armed){if(neutral(gamepad))this.#armed=true;return null;}
  return gamepad;
 }
}

// Standard gamepad d-pad left/right, one action per fresh press.
export class ToolCycleGate {
 #previous=0;
 reset(){this.#previous=0;}
 read(gamepad){
  const mask=(gamepad?.buttons?.[14]?.pressed?1:0)|(gamepad?.buttons?.[15]?.pressed?2:0);
  const fresh=mask&~this.#previous;this.#previous=mask;
  return mask===3?0:fresh===1?-1:fresh===2?1:0;
 }
}


// One fresh semantic menu command per snapshot. The enclosing InputGate requires
// neutral after focus, profile, device, or modal changes before any command.
export class PanelGate {
 #previous=0;
 reset(){this.#previous=0;}
 read(gamepad,profile,modal){
   const buttons=CONTROLLER_PROFILES[controllerProfile(profile)];
   if(!gamepad){this.reset();return null;}
   let mask=0;
   for(let i=0;i<Math.min(16,gamepad.buttons?.length||0);i++)if(gamepad.buttons[i]?.pressed)mask|=1<<i;
   const fresh=mask&~this.#previous;this.#previous=mask;
   const has=i=>!!(fresh&(1<<i));
   if(modal){
     if(has(9)||has(buttons.run)||has(buttons.pockets))return 'close';
     if(has(buttons.interact))return 'confirm';
     const vertical=(mask&((1<<12)|(1<<13)))!==((1<<12)|(1<<13));
     const horizontal=(mask&((1<<14)|(1<<15)))!==((1<<14)|(1<<15));
     if(vertical&&has(12))return 'up';
     if(vertical&&has(13))return 'down';
     if(horizontal&&has(14))return 'left';
     if(horizontal&&has(15))return 'right';
   }else{
     if(has(9))return 'pause';
     if(has(buttons.pockets))return 'pockets';
     if(has(8))return 'journal';
     if(has(12))return 'atlas';
     if(has(13))return 'tool-ring';
   }
   return null;
 }
}

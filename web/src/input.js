// Input policy: intentional input source precedence, a bounded analog dead zone,
// and a fresh neutral observation after focus loss or controller changes.
const directions=['w','a','s','d','arrowup','arrowdown','arrowleft','arrowright'];
const axis=n=>Number.isFinite(n)&&Math.abs(n)>.15?Math.round(Math.max(-1,Math.min(1,n))*100):0;
export function inputVector(keys,touch,gamepad){
 const keyboard=directions.some(k=>keys.has(k));
 const dx=(keys.has('d')||keys.has('arrowright')?100:0)-(keys.has('a')||keys.has('arrowleft')?100:0);
 const dz=(keys.has('s')||keys.has('arrowdown')?100:0)-(keys.has('w')||keys.has('arrowup')?100:0);
 const activeTouch=touch.some(v=>v!==0);
 const source=keyboard?[dx,dz]:activeTouch?touch:[axis(gamepad?.axes?.[0]),axis(gamepad?.axes?.[1])];
 return [...source.map(n=>Math.max(-100,Math.min(100,n))),keys.has('shift')||!!gamepad?.buttons?.[1]?.pressed];
}
export function neutral(gamepad){
 return !gamepad || (!axis(gamepad.axes?.[0])&&!axis(gamepad.axes?.[1])&&!(gamepad.buttons||[]).some(b=>b.pressed));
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

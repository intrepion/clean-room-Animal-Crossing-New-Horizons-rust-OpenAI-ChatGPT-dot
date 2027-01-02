import {tileHash} from './terrain-art.js';
import {clockLabel} from './calendar.js';
export const WEATHER=['Clear','Cloudy','Rain','Snow'];
// Shared Rust weather slots; the browser never invents a separate prediction.
export function outlookRows(world){
 const rows=[];
 for(let i=0;i<2;i++){
  const day=world.weather_outlook_word(i,0),minute=world.weather_outlook_word(i,1),kind=world.weather_outlook_word(i,2);
  if(day<0||minute<0||!WEATHER[kind])continue;
  rows.push({day,minute,kind,label:clockLabel(day,minute)+' · '+WEATHER[kind]});
 }
 return rows;
}
const tints=[null,'rgba(126,145,157,.16)','rgba(66,90,124,.18)','rgba(184,208,229,.14)'];
export function weatherTint(kind){return tints[kind]??null;}
export function drawWeather(ctx,kind,width,height){
 const tint=weatherTint(kind);
 if(tint){ctx.fillStyle=tint;ctx.fillRect(0,0,width,height);}
 if(kind!==2&&kind!==3)return;
 const snow=kind===3;
 // Static sparse marks: weather remains visible with the idle-paint gate active.
 const count=Math.min(120,Math.max(18,Math.floor(width*height/11000)));
 ctx.fillStyle=snow?'#ffffffb0':'#b9dfed88';
 ctx.strokeStyle='#c6e4ee80';ctx.lineWidth=1.25;
 ctx.beginPath();
 for(let i=0;i<count;i++){
  const n=tileHash(i,71),x=(n%1009)/1009*width,y=((n>>>10)%1013)/1013*height;
  if(snow){ctx.moveTo(x+2,y);ctx.arc(x,y,1.2+(n%3)*.5,0,Math.PI*2);}
  else{ctx.moveTo(x,y);ctx.lineTo(x-4,y+13);}
 }
 if(snow)ctx.fill();else ctx.stroke();
}

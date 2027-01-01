// Map coordinates are north-up and independent of the follow camera.
export const MAP_SIZE=32;
export function sector(x,z){
 const col=Math.max(0,Math.min(3,Math.floor(x/8000))),row=Math.max(0,Math.min(3,Math.floor(z/8000)));
 return String.fromCharCode(65+col)+(row+1);
}
export function terrainColor(code){
 return ['#9bcace','#efd39a','#7fad6c'][code%8]||'#9bcace';
}
export function makeMap(world,canvas,caption){
 const ctx=canvas.getContext('2d'),base=document.createElement('canvas');
 base.width=canvas.width=128;base.height=canvas.height=128;
 const background=base.getContext('2d'),scale=canvas.width/MAP_SIZE;
 for(let z=0;z<MAP_SIZE;z++)for(let x=0;x<MAP_SIZE;x++){
  const code=world.cell(x,z);
  background.fillStyle=terrainColor(code);background.fillRect(x*scale,z*scale,scale,scale);
  if(Math.floor(code/8)===4){
   background.fillStyle='#845442';background.fillRect(x*scale,z*scale,scale,scale);
   background.fillStyle='#fff1c7';background.fillRect(x*scale+1,z*scale+1,scale-2,scale-2);
  }else if(Math.floor(code/8)===7){background.fillStyle='#96704e';background.fillRect(x*scale,z*scale,scale,scale);
  }else if(Math.floor(code/8)===6){background.fillStyle='#597f83';background.fillRect(x*scale,z*scale,scale,scale);}
 }
 // Faint acre grid and outline provide usable navigation without revealing collectibles.
 background.strokeStyle='#3155472d';background.lineWidth=.5;
 for(let i=8;i<MAP_SIZE;i+=8){background.beginPath();background.moveTo(i*scale,0);background.lineTo(i*scale,128);background.moveTo(0,i*scale);background.lineTo(128,i*scale);background.stroke();}
 let priorX=-1,priorZ=-1;
 return function update(){
  const x=world.x(),z=world.z();
  if(x===priorX&&z===priorZ)return;
  priorX=x;priorZ=z;
  ctx.drawImage(base,0,0);ctx.beginPath();ctx.arc(x/1000*scale,z/1000*scale,3.2,0,Math.PI*2);
  ctx.fillStyle='#b86542';ctx.fill();ctx.lineWidth=1.5;ctx.strokeStyle='#fff5d9';ctx.stroke();
  const text='You are in '+sector(x,z);if(caption.textContent!==text)caption.textContent=text;
 };
}

// Original north-up minimap with a cached editable terrain layer.
import {benchFacing} from './bench-art.js';
import {PATH_COLORS} from './path-art.js';
export const MAP_SIZE=32;
export function sector(x,z){
 const col=Math.max(0,Math.min(3,Math.floor(x/8000))),row=Math.max(0,Math.min(3,Math.floor(z/8000)));
 return String.fromCharCode(65+col)+(row+1);
}
export function terrainColor(code){
 return ['#9bcace','#efd39a','#7fad6c','#a8734a'][code%8]||'#9bcace';
}
export function describeMapTile(world,x,z){
 const code=world.cell(x,z),stage=world.orchard_stage(x,z),style=world.path_style(x,z);
 const land=['Open sea','Sandy shore','Grass','Northlight pier'][code%8]||'Unknown terrain';
 const feature=['','Coastal tree','Weathered stone','Shell','Your cottage','Fallen twig','Alder Finch','Dawnbell garden','Young sunpear tree','Cedar bench','Coastal lantern','Cedar fence'][Math.floor(code/8)]||'';
 return sector(x*1000,z*1000)+' · '+(style?['','Packed-earth path','Flagstone path','Boardwalk'][style]:stage===4?'Planted sunpear tree':Math.floor(code/8)===6&&world.resident_at(x,z)===2?'Mira Sedge':Math.floor(code/8)===9?'Cedar bench facing '+benchFacing(world.bench_orientation()):Math.floor(code/8)===10?'Coastal lantern · '+(world.lantern_lit()?'lit':'unlit'):Math.floor(code/8)===11?'Cedar fence · '+(world.fence_style_at(x,z)===2?'north–south':'east–west'):feature||land);
}
export function mapTile(value,start,extent){return Math.max(0,Math.min(MAP_SIZE-1,Math.floor((value-start)/extent*MAP_SIZE)));}
export function makeMap(world,canvas,caption,revision=()=>0,summary=null,selection=()=>null,resolution=128){
 const ctx=canvas.getContext('2d'),base=document.createElement('canvas');
 base.width=canvas.width=resolution;base.height=canvas.height=resolution;
 const background=base.getContext('2d'),scale=canvas.width/MAP_SIZE;
 let priorX=-1,priorZ=-1,priorRevision=-1,priorSelection=-1,builds=0;
 function rebuild(){
  let paths=0,trees=0;
  for(let z=0;z<MAP_SIZE;z++)for(let x=0;x<MAP_SIZE;x++){
   const code=world.cell(x,z),style=world.path_style(x,z),stage=world.orchard_stage(x,z);
   background.fillStyle=style?PATH_COLORS[style]:terrainColor(code);
   background.fillRect(x*scale,z*scale,scale,scale);if(style)paths++;
   if(Math.floor(code/8)===4){
    background.fillStyle='#845442';background.fillRect(x*scale,z*scale,scale,scale);
    background.fillStyle='#fff1c7';background.fillRect(x*scale+1,z*scale+1,scale-2,scale-2);
   }else if(Math.floor(code/8)===7){background.fillStyle='#96704e';background.fillRect(x*scale,z*scale,scale,scale);}
   else if(Math.floor(code/8)===11){background.fillStyle='#a36b42';background.fillRect(x*scale,z*scale,scale,scale);}
   else if(Math.floor(code/8)===10){background.fillStyle='#e4b05e';background.fillRect(x*scale,z*scale,scale,scale);}
   else if(Math.floor(code/8)===9){background.fillStyle='#b98b61';background.fillRect(x*scale,z*scale,scale,scale);}
   else if(Math.floor(code/8)===6){background.fillStyle=world.resident_at(x,z)===2?'#9879a3':'#597f83';background.fillRect(x*scale,z*scale,scale,scale);}
   else if(stage){trees++;background.fillStyle=stage===4?'#355d4a':'#a8cb83';background.fillRect(x*scale+1,z*scale+1,scale-2,scale-2);}
  }
  background.strokeStyle='#3155472d';background.lineWidth=.5;
  for(let i=8;i<MAP_SIZE;i+=8){background.beginPath();background.moveTo(i*scale,0);background.lineTo(i*scale,resolution);background.moveTo(0,i*scale);background.lineTo(resolution,i*scale);background.stroke();}
  canvas.dataset.terrainBuilds=String(++builds);canvas.dataset.pathTiles=String(paths);
  if(summary)summary.textContent=paths+' path tile'+(paths===1?'':'s')+' · '+trees+' planted tree'+(trees===1?'':'s')+' · '+world.custom_bed_count()+' custom bed'+(world.custom_bed_count()===1?'':'s');
 }
 return function update(){
  const x=world.x(),z=world.z(),v=revision(),changed=v!==priorRevision,selected=selection(),index=selected?selected[0]+selected[1]*MAP_SIZE:-1;
  if(changed){rebuild();priorRevision=v;}
  if(!changed&&x===priorX&&z===priorZ&&index===priorSelection)return;
  priorX=x;priorZ=z;priorSelection=index;
  ctx.drawImage(base,0,0);ctx.beginPath();ctx.arc(x/1000*scale,z/1000*scale,3.2,0,Math.PI*2);
  ctx.fillStyle='#b86542';ctx.fill();ctx.lineWidth=1.5;ctx.strokeStyle='#fff5d9';ctx.stroke();
  if(selected){ctx.strokeStyle='#273f34';ctx.lineWidth=2;ctx.strokeRect(selected[0]*scale+1,selected[1]*scale+1,scale-2,scale-2);}
  const text='You are in '+sector(x,z);if(caption.textContent!==text)caption.textContent=text;
 };
}

// A searchable directory is derived from the same tiles and ownership as the map.
export function islandLandmarks(world){
 const places=[];
 for(let z=0;z<MAP_SIZE;z++)for(let x=0;x<MAP_SIZE;x++){
  const feature=Math.floor(world.cell(x,z)/8);
  if(feature===4)places.push({id:'cottage',name:'Your cottage',x,z,state:'Workbench and home'});
  else if(feature===6){const mira=world.resident_at(x,z)===2;places.push({id:mira?'mira':'alder',name:mira?'Mira Sedge':'Alder Finch',x,z,state:'Resident'});}
 }
 for(const [id,name,location,state] of [['bench','Cedar bench',world.bench_location(),'Facing '+benchFacing(world.bench_orientation())],['lantern','Coastal lantern',world.lantern_location(),world.lantern_lit()?'Lit':'Unlit']]){
  if(location>=2&&location<=1025){const i=location-2;places.push({id,name,x:i%32,z:Math.floor(i/32),state});}
  else if(location===1)places.push({id,name,x:null,z:null,state:'In pockets'});
 }
 return places.sort((a,b)=>a.name.localeCompare(b.name,'en'));
}

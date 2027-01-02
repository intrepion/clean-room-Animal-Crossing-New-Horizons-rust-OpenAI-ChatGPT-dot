import {fishingPennants} from './catch-day-art.js';
import {keepsakeGallery} from './trail-art.js';
import {appearanceVisual} from './appearance.js';
// Original starter-cottage cutaway art. All coordinates descend from the Rust room grid.
const palettes=[
 ['#f4e1b9','#83a39a','#527b72','#d0986c','#d2a677','#e1bb86','#b88b63','#df9c83','#9bada1','#d8dfbb','#afbfaa'],
 ['#d9ebe3','#78a9aa','#427e86','#8db8b0','#a9b8ae','#c1d0c1','#879e94','#9ec4b9','#728f9f','#b8dde3','#86b5c0'],
 ['#ecd7bb','#b57d6e','#83565c','#d6a177','#bc876d','#d4a387','#a66f58','#d2a06e','#aa8f88','#e1c5a7','#c4a597']
];
// Original woven patterns use independent colors, so changing the walls does not change the owned rug.
const rugs=[
 null,
 ['#375a4d','#a5bf91','#f2db9e'],
 ['#954c3b','#f4c58d','#c66c52'],
 ['#3c5068','#a0b8ca','#e0dfda'],
];
export function decodeRugPose(code){
 if(!Number.isInteger(code)||code<2||code>129)return null;
 const n=code-2;return {x:n%8,z:Math.floor(n/8)%8,turned:n>=64};
}
export function encodeRugPose(x,z,turned){
 if(!Number.isInteger(x)||!Number.isInteger(z)||x<0||z<0||x>=8||z>=8)return null;
 return 2+x+z*8+(turned?64:0);
}
export function centeredRugPose(width){return {x:(width-4)/2,z:1,turned:false};}
export function rugFootprint(pose){return pose.turned?[3,4]:[4,3];}
export function adjustedRugPose(pose,width,depth,dx=0,dz=0,rotate=false){
 const turned=rotate?!pose.turned:pose.turned;
 const [w,d]=rugFootprint({turned});
 return {x:Math.max(0,Math.min(width-w,pose.x+dx)),z:Math.max(0,Math.min(depth-1-d,pose.z+dz)),turned};
}
export const rugNames=['Not owned','Tidegrass','Sunset','Storm'];
export function wovenRugPalette(design){return rugs[design]??null;}
export const decorNames=['Original','Original','Sea glass','Evening ochre'];
export function roomPalette(decor){return palettes[Math.max(0,decor-1)]??palettes[0];}
// Original geometric portraits, using the shared earned mask and Rust palettes.
// Wall coordinates match the native scene and never affect inventory/collision.
export function friendshipPortraits(world){
 const bits=world.friendship_mementos(),parts=[];
 for(let id=0;id<2;id++){
  if(!(bits&(1<<id)))continue;
  const x=.20+id*.84,colors=Array.from({length:5},(_,part)=>'#'+world.memento_color(id,part).toString(16).padStart(6,'0'));
  const face=(dx,y,w,h,color)=>parts.push({id,x:x+dx,y,w,h,color});
  face(0,.57,.74,.86,colors[0]);face(.045,.615,.65,.77,colors[1]);face(.18,.67,.38,.23,colors[3]);
  if(id===1){face(.22,1.08,.09,.22,colors[2]);face(.43,1.08,.09,.22,colors[2]);}
  face(.17,.87,.40,.26,colors[2]);face(.26,1.02,.035,.045,'#332e2e');face(.445,1.02,.035,.045,'#332e2e');
  face(.32,.94,.10,.05,colors[4]);face(.23,.79,.28,.045,colors[4]);
 }
 return parts;
}
export function drawRoom(ctx,width,height,world,drawPlayer){
 const [wallColor,panel,trim,crown,boardA,boardB,seam,drape,baseEdge,baseFill,baseStripe]=roomPalette(world.room_decor());
 const design=world.woven_rug(),[rugEdge,rugFill,rugStripe]=wovenRugPalette(design)??[baseEdge,baseFill,baseStripe];
 const rw=world.room_width(),rd=world.room_depth(),cx=rw/2,wx=cx-3,dz=rd-5;
 // Fit the entire back wall above the floor even on short and narrow screens.
 const depth=.64,u=Math.min(width/(rw+2.2),height*.75/(rd*depth+1.58));
 const left=width/2-cx*u,top=height*.79-rd*u*depth;
 const pt=(x,z,y=0)=>[left+x*u,top+z*u*depth-y*u];
 const rect=(x,z,w,d,color)=>{const [a,b]=pt(x,z);ctx.fillStyle=color;ctx.fillRect(a,b,w*u,d*u*depth);};
 const poly=(coords,color)=>{ctx.fillStyle=color;ctx.beginPath();coords.forEach(([x,z,y],i)=>{const [a,b]=pt(x,z,y);if(i===0)ctx.moveTo(a,b);else ctx.lineTo(a,b);});ctx.closePath();ctx.fill();};
 const wall=(x,y,w,h,color)=>{const [a,b]=pt(x,0,y+h);ctx.fillStyle=color;ctx.fillRect(a,b,w*u,h*u);};
 ctx.fillStyle='#354b43';ctx.fillRect(0,0,width,height);
 // Floorboards, wallpaper, wainscot, and warm painted trim.
 wall(0,0,rw,1.58,wallColor);wall(0,0,rw,.45,panel);wall(0,.45,rw,.055,trim);wall(0,1.5,rw,.08,crown);
 for(let z=0;z<rd;z++)for(let x=0;x<rw;x++){rect(x,z,1,1,((x+z)%2?boardA:boardB));rect(x,z+.96,1,.035,seam);rect(x+.98,z,.015,1,seam);}
 poly([[0,0,0],[0,rd,0],[0,rd,.35],[0,0,1.58]],'#78968c');
 poly([[rw,0,0],[rw,rd,0],[rw,rd,.35],[rw,0,1.58]],'#78968c');
 // A window to the coastal horizon, framed by linen drapes.
 wall(wx+2.15,.58,1.7,.76,'#997657');wall(wx+2.22,.65,1.56,.62,'#91c8cc');
 wall(wx+2.95,.65,.1,.62,'#e7d7a6');wall(wx+2.22,.92,1.56,.07,'#e7d7a6');
 wall(wx+2.12,.59,.21,.8,drape);wall(wx+3.67,.59,.21,.8,drape);
 wall(wx+2.08,.55,1.84,.055,'#795e4d');
 for(const {x,y,w,h,color} of friendshipPortraits(world))wall(x,y,w,h,color);
 // Once earned, original tideglass keepsakes appear in a little wall-mounted frame.
 const keepsakes=keepsakeGallery(world,rw);
 if(keepsakes.length){
  const x=rw/2+1.06;wall(x,.56,1.06,.78,'#866344');wall(x+.05,.61,.96,.68,'#eadbb5');
  for(const {x,y,color,earned} of keepsakes){
   poly([[x,0,y+.105],[x+.105,0,y],[x,0,y-.105],[x-.105,0,y]],color);
   if(earned)poly([[x,0,y+.06],[x+.04,0,y+.10],[x+.065,0,y+.045]],'#fff4cb');
  }
 }
 // Earned Northlight fishing pennants hang above the window, not on floor cells.
 const pennants=fishingPennants(world,rw);
 if(pennants.length){
  wall(rw/2-1.14,1.53,2.23,.02,'#735038');
  for(const {x,color} of pennants){
   poly([[x,0,1.53],[x+.40,0,1.53],[x+.20,0,1.35]],color);
   poly([[x+.09,0,1.48],[x+.31,0,1.48],[x+.28,0,1.46],[x+.12,0,1.46]],'#fadb9f');
  }
 }
 // The rug preview and actual drawing use the same authoritative tile anchor.
 const pose=design?decodeRugPose(world.rug_visible_pose()):centeredRugPose(rw);
 if(pose){
  const cloth=(x,z,w,d,color)=>{
   if(pose.turned)rect(pose.x+3-z-d,pose.z+x,d,w,color);
   else rect(pose.x+x,pose.z+z,w,d,color);
  };
  cloth(.4,.6,3.2,2.15,rugEdge);cloth(.52,.72,2.96,1.91,rugFill);
  if(!design){for(let n=0;n<6;n++)cloth(.68+n*.45,.9,.13,1.55,rugStripe);}
  else{
   for(let n=0;n<6;n++){cloth(.68+n*.45,.86,.12,1.67,rugStripe);cloth(.7+n*.45,.48,.06,.12,rugEdge);cloth(.7+n*.45,2.75,.06,.12,rugEdge);}
   for(let n=0;n<3;n++)cloth(.62,1.1+n*.51,2.72,.09,rugEdge);
  }
 }
 rect(wx+2.5,dz+4.45,1,.55,'#b77d56');rect(wx+2.6,dz+4.54,.8,.35,'#f2dcaa');
 ctx.fillStyle='#715b41';ctx.font='bold '+Math.max(10,u*.16)+'px system-ui';ctx.textAlign='center';ctx.fillText('EXIT',...pt(cx,dz+4.83));ctx.textAlign='start';
 // Draw only the furniture anchors described by the shared collision grid.
 const donated=world.collection_mask();
 for(let x=0;x<rw;x++){
  const kind=world.room_furniture(x,0);
  if(kind===1){
   poly([[x+.06,.04,0],[x+.96,.04,0],[x+.96,1.96,0],[x+.06,1.96,0]],'#725842');
   poly([[x+.1,.08,.29],[x+.92,.08,.29],[x+.92,1.88,.29],[x+.1,1.88,.29]],'#eee3bf');
   poly([[x+.1,.68,.31],[x+.92,.68,.31],[x+.92,1.88,.31],[x+.1,1.88,.31]],'#63958e');
   poly([[x+.19,.17,.34],[x+.82,.17,.34],[x+.82,.58,.34],[x+.19,.58,.34]],'#fff4d4');
   poly([[x+.1,1.88,0],[x+.92,1.88,0],[x+.92,1.88,.29],[x+.1,1.88,.29]],'#567b75');
  }else if(kind===3){
   const colors=world.storage_capacity()===200?Array.from({length:3},(_,i)=>'#'+world.upgraded_chest_color(i).toString(16).padStart(6,'0')):['#b98b61','#d3a779','#e8d3a1'];
   poly([[x+.06,.08,0],[x+.94,.08,0],[x+.94,.9,0],[x+.06,.9,0]],'#795b42');
   poly([[x+.06,.9,0],[x+.94,.9,0],[x+.94,.9,.6],[x+.06,.9,.6]],colors[0]);
   poly([[x+.06,.08,.6],[x+.94,.08,.6],[x+.94,.9,.6],[x+.06,.9,.6]],colors[1]);
   poly([[x+.43,.92,.26],[x+.57,.92,.26],[x+.57,.92,.39],[x+.43,.92,.39]],colors[2]);
  }else if(kind===2){
   poly([[x+.08,.1,0],[x+.92,.1,0],[x+.92,.1,1.3],[x+.08,.1,1.3]],'#8b6550');
   for(let n=0;n<3;n++){
    const y=.12+n*.38;
    poly([[x+.13,.85,y],[x+.87,.85,y],[x+.87,.85,y+.34],[x+.13,.85,y+.34]],'#d7ad79');
    if(!donated){for(let j=0;j<4;j++){const a=x+.18+j*.15;poly([[a,.87,y+.03],[a+.12,.87,y+.03],[a+.12,.87,y+.27],[a,.87,y+.27]],['#6a8f94','#d99e79','#b1ae76','#806b86'][j]);}}
    else for(let j=0;j<2;j++){const specimen=n*2+j;if(specimen>=5||!(donated&(1<<specimen)))continue;const a=x+.20+j*.36;
      poly([[a,.87,y+.02],[a+.23,.87,y+.02],[a+.23,.87,y+.29],[a,.87,y+.29]],'#f4e6bf');
      const [px,py]=pt(a+.115,.90,y+.16);ctx.fillStyle=['#619eae','#65618d','#947f66','#39766b','#d0a051'][specimen];ctx.beginPath();ctx.ellipse(px,py,u*.076,u*.09,0,0,Math.PI*2);ctx.fill();
    }
   }
  }
 }
 // Original cedar side table. Draw in depth order relative to the explorer.
 const tableCode=world.side_table();
 const table=tableCode>=2?{x:(tableCode-2)%8,z:Math.floor((tableCode-2)/8)}:null;
 function drawSideTable(){
  if(!table)return;
  const {x,z}=table;
  rect(x+.07,z+.1,.86,.83,'#947d5f');
  for(const dx of [.12,.76]){
   poly([[x+dx,z+.17,0],[x+dx+.10,z+.17,0],[x+dx+.10,z+.17,.62],[x+dx,z+.17,.62]],'#765440');
   poly([[x+dx,z+.8,0],[x+dx+.10,z+.8,0],[x+dx+.10,z+.8,.62],[x+dx,z+.8,.62]],'#765440');
  }
  poly([[x+.07,z+.88,.56],[x+.93,z+.88,.56],[x+.93,z+.88,.7],[x+.07,z+.88,.7]],'#9c7251');
  poly([[x+.07,z+.08,.7],[x+.93,z+.08,.7],[x+.93,z+.88,.7],[x+.07,z+.88,.7]],'#d7ac78');
  poly([[x+.29,z+.12,.705],[x+.69,z+.12,.705],[x+.69,z+.82,.705],[x+.29,z+.82,.705]],'#6f9c8c');
 }
 const seat=decodeRugPose(world.window_seat());
 function drawSeat(){
  if(!seat)return;
  const {x,z,turned}=seat,w=turned?1:2,d=turned?2:1;
  rect(x+.06,z+.08,w-.12,d-.16,'#81684d');
  poly([[x+.06,z+d-.08,.1],[x+w-.06,z+d-.08,.1],[x+w-.06,z+d-.08,.4],[x+.06,z+d-.08,.4]],'#a97151');
  poly([[x+.06,z+.08,.4],[x+w-.06,z+.08,.4],[x+w-.06,z+d-.08,.4],[x+.06,z+d-.08,.4]],'#d6a66c');
  for(let i=0;i<2;i++){
   const sx=x+(turned?0:i),sz=z+(turned?i:0);
   poly([[sx+.13,sz+.14,.52],[sx+.87,sz+.14,.52],[sx+.87,sz+.86,.52],[sx+.13,sz+.86,.52]],'#79a39c');
   poly([[sx+.13,sz+.86,.4],[sx+.87,sz+.86,.4],[sx+.87,sz+.86,.52],[sx+.13,sz+.86,.52]],'#537b75');
   poly([[sx+.28,sz+.19,.535],[sx+.64,sz+.19,.535],[sx+.64,sz+.44,.535],[sx+.28,sz+.44,.535]],'#e4c99a');
  }
 }
 const seatDepth=seat?seat.z+(seat.turned?1.5:.5):0;
 const seatInFront=!!seat&&world.room_z()/1000<seatDepth&&!world.room_resting();
 if(!seatInFront)drawSeat();
 const tableInFront=!!table&&world.room_z()/1000<table.z+.5&&!world.room_resting();
 if(!tableInFront)drawSideTable();
 if(world.room_resting()){
  const fx=Math.floor((world.room_x()+world.room_fx()*750)/1000),fz=Math.floor((world.room_z()+world.room_fz()*750)/1000);
  if(world.room_furniture(fx,fz)===5){
   const [a,b]=pt(fx+.5,fz+.5,.52);drawPlayer(a,b,u*.65,-world.room_fx(),-world.room_fz());return;
  }
  const x=world.cottage_layout()?1:0;
  const head=pt(x+.5,.48,.35),body=pt(x+.5,1.15,.33);
  const appearance=appearanceVisual(world,world.appearance_code());
  ctx.fillStyle=appearance.skin;ctx.beginPath();ctx.ellipse(head[0],head[1],u*.22,u*.20,0,0,Math.PI*2);ctx.fill();
  ctx.fillStyle=appearance.hair;ctx.beginPath();ctx.ellipse(head[0],head[1]-u*.1,u*.22,u*.13,0,0,Math.PI*2);ctx.fill();
  ctx.fillStyle='#dd9b59';ctx.beginPath();ctx.ellipse(body[0],body[1],u*.23,u*.30,0,0,Math.PI*2);ctx.fill();
  ctx.fillStyle='#f0e4bd';ctx.font='bold '+Math.max(12,u*.22)+'px system-ui';ctx.fillText('z z',head[0]+u*.22,head[1]-u*.24);
  return;
 }
 const [px,py]=pt(world.room_x()/1000,world.room_z()/1000);
 drawPlayer(px,py,u*.84,world.room_fx(),world.room_fz());
 if(tableInFront)drawSideTable();
 if(seatInFront)drawSeat();
}

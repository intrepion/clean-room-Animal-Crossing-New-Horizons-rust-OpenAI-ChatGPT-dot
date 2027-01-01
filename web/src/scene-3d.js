// Original low-poly geometry. All island coordinates and interactive objects come from
// the same Rust world; the renderer cannot mutate gameplay.
import {groundColor,seasonalTree} from './terrain-art.js';
export const rgb=hex=>[parseInt(hex.slice(1,3),16)/255,parseInt(hex.slice(3,5),16)/255,parseInt(hex.slice(5,7),16)/255];
class Mesh{
  vertices=[];
  triangle(a,b,c,color,shade=1){
    const [r,g,bl]=rgb(color).map(v=>v*shade);
    for(const v of [a,b,c])this.vertices.push(...v,r,g,bl);
  }
  quad(a,b,c,d,color,shade=1){this.triangle(a,b,c,color,shade);this.triangle(a,c,d,color,shade);}
  box(x,y,z,w,h,d,color){
    const a=[x-w/2,y,z-d/2], b=[x+w/2,y,z-d/2], c=[x+w/2,y,z+d/2], e=[x-w/2,y,z+d/2];
    const f=[a[0],y+h,a[2]],g=[b[0],y+h,b[2]],i=[c[0],y+h,c[2]],j=[e[0],y+h,e[2]];
    this.quad(f,g,i,j,color,1);this.quad(a,b,g,f,color,.77);this.quad(b,c,i,g,color,.84);
    this.quad(c,e,j,i,color,.92);this.quad(e,a,f,j,color,.69);this.quad(e,c,b,a,color,.65);
  }
  crown(x,y,z,w,h,d,color){
    const top=[x,y+h,z],bottom=[x,y,z];
    const ring=[[x-w/2,y+h*.38,z-d/2],[x+w/2,y+h*.38,z-d/2],[x+w/2,y+h*.38,z+d/2],[x-w/2,y+h*.38,z+d/2]];
    for(let i=0;i<4;i++){const a=ring[i],b=ring[(i+1)%4];this.triangle(a,b,top,color,.83+.045*i);this.triangle(b,a,bottom,color,.65+.05*i);}
  }
  beam(a,b,width,color){
    const u=[width,0,0],v=[0,0,width],edge=(p,d,sign)=>p.map((n,i)=>n+d[i]*sign);
    for(const d of [u,v])this.quad(edge(a,d,-1),edge(a,d,1),edge(b,d,1),edge(b,d,-1),color);
  }
  finish(){return new Float32Array(this.vertices);}
}
export function buildIslandMesh(world,season){
  const m=new Mesh(),foliage=seasonalTree(season);
  for(let z=-5;z<37;z++)for(let x=-5;x<37;x++){
    const code=world.cell(x,z),ground=code%8,feature=Math.floor(code/8);
    const groundY=ground?.01:-.10,color=ground?groundColor(ground,x,z,season):'#79bac5';
    m.quad([x,groundY,z],[x+1,groundY,z],[x+1,groundY,z+1],[x,groundY,z+1],color);
    if(!ground)continue;
    const px=x+.5,pz=z+.5;
    if(feature===1){
      m.box(px,0,pz,.24,1.15,.24,foliage.trunk);
      m.crown(px,.72,pz,1.35,1.65,1.28,foliage.base);
      m.crown(px-.28,.98,pz-.08,.85,1.2,.9,foliage.left);
      m.crown(px+.3,.96,pz+.10,.9,1.15,.86,foliage.right);
      if(world.tree_drop(x,z)===1)m.box(px-.26,.03,pz+.24,.65,.07,.08,'#875d40');
      const fruit=world.fruit_status(x,z);
      if(fruit===1)for(const [dx,dz,dy] of [[-.35,.27,1.35],[.32,.3,1.42],[0,-.35,1.55]])m.crown(px+dx,dy,pz+dz,.22,.28,.24,'#efae4e');
      if(fruit===3)m.crown(px+.22,.025,pz+.30,.22,.25,.23,'#efae4e');
    }else if(feature===2)m.crown(px,0,pz,.86,.56,.75,'#a7b4a5');
    else if(feature===3)m.crown(px,.025,pz,.32,.18,.28,'#f1c8a7');
    else if(feature===4){
      m.box(px,0,pz,1.27,1.15,1.17,'#f4dfad');
      const a=[px-.8,1.08,pz-.72],b=[px+.8,1.08,pz-.72],c=[px+.8,1.08,pz+.72],d=[px-.8,1.08,pz+.72];
      const e=[px,1.79,pz-.72],f=[px,1.79,pz+.72];
      m.triangle(a,b,e,'#bf7658');m.triangle(c,d,f,'#b56c50');m.quad(a,d,f,e,'#c68060',.82);m.quad(b,c,f,e,'#c68060');
      m.box(px,.01,pz+.60,.35,.72,.07,'#749b89');m.box(px+.39,.55,pz+.60,.27,.27,.07,'#e8c982');
    }else if(feature===5)m.box(px,.025,pz,.6,.08,.10,'#97704d');
    else if(feature===6){
      m.crown(px,.12,pz,.60,.62,.57,'#638d86');m.crown(px,.60,pz,.66,.58,.61,'#f0e1c5');
      m.box(px,.61,pz+.28,.18,.12,.17,'#c98542');m.box(px,.48,pz,.48,.12,.45,'#d89b54');
    }else if(feature===7){
      const stage=world.garden_at(x,z);m.box(px,.012,pz,.83,.04,.76,stage===3?'#68503e':'#96704e');
      if(stage>=2){m.box(px,.05,pz,.055,.39,.06,'#53784e');m.crown(px-.09,.12,pz,.23,.16,.16,'#78a657');}
      if(stage===4)m.crown(px,.36,pz,.29,.26,.27,'#efb79e');
    }
  }
  return m.finish();
}
export function buildExplorerMesh(tool=0){
  const m=new Mesh();
  m.box(-.11,0,0,.16,.22,.22,'#554c57');m.box(.11,0,0,.16,.22,.22,'#554c57');
  m.box(0,.2,0,.43,.53,.33,'#dd9b59');m.box(-.29,.21,0,.12,.39,.15,'#e5b495');m.box(.29,.21,0,.12,.39,.15,'#e5b495');
  m.crown(0,.66,0,.62,.63,.61,'#e6b997');m.crown(0,.94,0,.68,.38,.65,'#664a41');
  m.box(-.12,.89,.24,.065,.065,.035,'#423e36');m.box(.12,.89,.24,.065,.065,.035,'#423e36');
  m.box(0,.38,-.19,.34,.24,.13,'#548e9f');
  if(tool===1){
    m.beam([.32,.36,.10],[.43,1.5,.68],.026,'#946a42');
    m.box(.34,.42,.17,.10,.1,.13,'#d5bf89');
  }else if(tool===2){
    m.box(.39,.24,.12,.25,.24,.28,'#76a6a4');
    m.beam([.47,.36,.20],[.68,.48,.45],.055,'#76a6a4');
    m.box(.39,.49,.12,.19,.045,.10,'#d2d9b5');
  }
  return m.finish();
}
export function buildFishingMesh(world){
 const m=new Mesh(),status=world.fishing_status();
 if(status!==1&&status!==2)return m.finish();
 const fx=world.facing_x(),fz=world.facing_z(),len=Math.hypot(fx,fz)||1,c=fz/len,s=-fx/len;
 const tip=[world.x()/1000+.43*c-.68*s,1.5,world.z()/1000+.43*s+.68*c];
 const x=world.fishing_x()/1000,z=world.fishing_z()/1000;
 const mid=[(tip[0]+x)/2,.32,(tip[2]+z)/2];
 const bob=[x,.05,z];
 m.beam(tip,mid,.012,'#eae5ca');m.beam(mid,bob,.012,'#eae5ca');
 m.crown(x,-.045,z,.17,status===2?.23:.16,.17,status===2?'#d35b40':'#efb45c');
 m.box(x,.04,z,.12,.05,.12,'#f5edd6');
 return m.finish();
}

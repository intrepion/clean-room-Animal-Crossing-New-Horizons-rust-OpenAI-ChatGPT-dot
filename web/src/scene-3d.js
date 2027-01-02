// Original low-poly geometry. All island coordinates and interactive objects come from
// the same Rust world; the renderer cannot mutate gameplay.
import {outfitPalette} from './outfit-art.js';
import {defaultAppearance} from './appearance.js';
import {cultivarColor} from './garden-art.js';
import {roofPalette} from './roof-art.js';
import {mailboxParts} from './mailbox-art.js';
import {trailMarkerParts} from './trail-art.js';
import {trailStations} from './trail.js';
import {fenceParts} from './fence-art.js';
import {lanternParts} from './lantern-art.js';
import {benchParts} from './bench-art.js';
import {PATH_COLORS} from './path-art.js';
import {groundColor,seasonalTree,tileHash,shoreEdges} from './terrain-art.js';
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
  // Rings avoid degenerate triangles at the poles; flat face shading keeps the
  // mesh compact and independent of a lighting/normal vertex attribute.
  ellipsoid(x,y,z,w,h,d,color,rings=4,sides=8){
    const point=(r,i)=>{const a=Math.PI*r/rings,b=2*Math.PI*i/sides;
      return [x+w*.5*Math.sin(a)*Math.cos(b),y+h*.5*Math.cos(a),z+d*.5*Math.sin(a)*Math.sin(b)];};
    for(let r=0;r<rings;r++)for(let i=0;i<sides;i++){
      const a=point(r,i),b=point(r,i+1),c=point(r+1,i+1),e=point(r+1,i);
      const phi=2*Math.PI*(i+.5)/sides,theta=Math.PI*(r+.5)/rings;
      const shade=.79+.18*Math.cos(theta)+.08*Math.sin(phi)*Math.sin(theta);
      if(r!==0)this.triangle(a,b,c,color,shade);
      if(r!==rings-1)this.triangle(a,c,e,color,shade);
    }
  }
  shadow(x,z,w,d,color){
    for(let i=0;i<12;i++){
      const point=j=>[x+w*.5*Math.cos(2*Math.PI*j/12),.022,z+d*.5*Math.sin(2*Math.PI*j/12)];
      this.triangle([x,.022,z],point(i),point(i+1),color,.83);
    }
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
    const style=world.path_style(x,z),isPath=!!style,groundY=ground?.01:-.10,color=isPath?PATH_COLORS[style]:ground?groundColor(ground,x,z,season):'#79bac5';
    m.quad([x,groundY,z],[x+1,groundY,z],[x+1,groundY,z+1],[x,groundY,z+1],color);
    if(!ground)continue;
    if(ground===3){for(const o of [.24,.49,.74])m.quad([x,.02,z+o],[x+1,.02,z+o],[x+1,.02,z+o+.03],[x,.02,z+o+.03],"#6e452b");continue;}
    if(style===2){m.quad([x+.48,.018,z],[x+.52,.018,z],[x+.52,.018,z+1],[x+.48,.018,z+1],'#858d88');m.quad([x,.019,z+.48],[x+1,.019,z+.48],[x+1,.019,z+.52],[x,.019,z+.52],'#858d88');}
    if(style===3)for(const o of [.24,.49,.74])m.quad([x,.018,z+o],[x+1,.018,z+o],[x+1,.018,z+o+.03],[x,.018,z+o+.03],'#8c6244');
    const px=x+.5,pz=z+.5;
    if(world.hole_at(x,z)){m.shadow(px,pz,.86,.77,'#98704e');m.ellipsoid(px,.03,pz,.55,.025,.48,'#554638',3,8);continue;}
    if(world.buried_at(x,z)){
      for(const [dx,dz] of [[1,0],[-1,0],[0,1],[0,-1]])m.triangle([px-dz*.06,.026,pz+dx*.06],[px+dx*.24,.026,pz+dz*.24],[px+dz*.06,.026,pz-dx*.06],'#896e4e');
    }else if(!isPath&&!feature&&ground!==1&&tileHash(x,z)%9===0){
      const dx=((tileHash(z,x)%5)-2)*.10;
      for(const k of [-1,0,1])m.triangle([px+dx+k*.05,.025,pz],[px+dx+k*.05+.038,.025,pz],[px+dx+k*.075,.12+Math.abs(k)*.025,pz-.03],foliage.blade);
    }
    if(feature===1){
      m.shadow(px,pz,.94,.82,color);
      m.box(px,0,pz,.24,1.15,.24,foliage.trunk);
      m.ellipsoid(px,1.48,pz,1.35,1.40,1.28,foliage.base);
      m.ellipsoid(px-.30,1.60,pz-.08,.90,1.08,.9,foliage.left,3,7);
      m.ellipsoid(px+.3,1.57,pz+.10,.90,1.06,.86,foliage.right,3,7);
      if(world.wood_drop(x,z))m.box(px+.31,.04,pz+.36,.45,.12,.15,'#b58b61');
      if(world.tree_drop(x,z)===1)m.box(px-.26,.03,pz+.24,.65,.07,.08,'#875d40');
      const insect=world.insect_kind(x,z);if(insect===2){const c=[px,.58,pz+.22];m.triangle(c,[px-.24,.81,pz+.25],[px-.23,.40,pz+.25],'#d0a051');m.triangle(c,[px+.24,.81,pz+.25],[px+.23,.40,pz+.25],'#d0a051');m.ellipsoid(px,.59,pz+.24,.06,.24,.06,'#685344',3,6);}else if(insect===1){m.ellipsoid(px,.55,pz+.16,.18,.28,.12,'#39766b',3,7);m.ellipsoid(px,.70,pz+.17,.13,.12,.12,'#263d39',3,7);m.box(px,.44,pz+.23,.025,.22,.02,'#d9b86c');}
      const fruit=world.fruit_status(x,z);
      if(fruit===1)for(const [dx,dz,dy] of [[-.35,.27,1.35],[.32,.3,1.42],[0,-.35,1.55]])m.crown(px+dx,dy,pz+dz,.22,.28,.24,'#efae4e');
      if(fruit===3)m.crown(px+.22,.025,pz+.30,.22,.25,.23,'#efae4e');
    }else if(feature===8){const stage=world.orchard_stage(x,z),h=.22+stage*.20;m.box(px,0,pz,.08,h,.08,foliage.trunk);m.ellipsoid(px-.09,h*.75,pz,.16*stage,.10*stage,.15*stage,foliage.left,3,7);m.ellipsoid(px+.10,h*.92,pz,.18*stage,.10*stage,.16*stage,foliage.right,3,7);}
    else if(feature===9||feature===10||feature===11){for(const [dx,y,dz,w,h,d,color] of feature===9?benchParts(world.bench_orientation()):feature===10?lanternParts:fenceParts(world.fence_style_at(x,z)))m.box(px+dx,y,pz+dz,w,h,d,color);}
    else if(feature===2){m.crown(px,0,pz,.86,.56,.75,'#a7b4a5');if(world.rock_drop(x,z))m.crown(px+.32,.03,pz+.43,.22,.17,.22,'#bdc7bd');}
    else if(feature===3)m.crown(px,.025,pz,.32,.18,.28,'#f1c8a7');
    else if(feature===4){
      m.box(px,0,pz,1.27,1.15,1.17,'#f4dfad');
      const a=[px-.8,1.08,pz-.72],b=[px+.8,1.08,pz-.72],c=[px+.8,1.08,pz+.72],d=[px-.8,1.08,pz+.72];
      const e=[px,1.79,pz-.72],f=[px,1.79,pz+.72];
      const [,front,back,side]=roofPalette(world.roof_finish());m.triangle(a,b,e,front);m.triangle(c,d,f,back);m.quad(a,d,f,e,side,.82);m.quad(b,c,f,e,side);
      m.box(px,.01,pz+.60,.35,.72,.07,'#749b89');m.box(px+.39,.55,pz+.60,.27,.27,.07,'#e8c982');
      for(const [dx,y,dz,w,h,d,color] of mailboxParts)m.box(px+dx,y,pz+dz,w,h,d,color);
    }else if(feature===5)m.box(px,.025,pz,.6,.08,.10,'#97704d');
    else if(feature===6&&world.resident_at(x,z)===2){
      m.shadow(px,pz,.66,.51,color);
      m.ellipsoid(px,.44,pz,.60,.64,.57,'#9879a3');m.ellipsoid(px,.88,pz,.65,.57,.60,'#dca47b');
      for(const dx of [-.16,.16]){m.ellipsoid(px+dx,1.30,pz,.17,.52,.17,'#d49a71',4,8);m.ellipsoid(px+dx,1.30,pz+.072,.09,.36,.042,'#f0bda5',3,7);m.box(px+dx,.92,pz+.27,.053,.065,.035,'#433c3c');}
      m.ellipsoid(px,.74,pz+.25,.30,.19,.18,'#f0c7a2',3,8);m.box(px,.80,pz+.32,.068,.05,.035,'#875f59');m.box(px,.49,pz,.49,.10,.45,'#87a89a');
    }
    else if(feature===6){
      m.shadow(px,pz,.66,.51,color);
      m.ellipsoid(px,.44,pz,.60,.62,.57,'#638d86');m.ellipsoid(px,.89,pz,.66,.58,.61,'#f0e1c5');
      m.box(px-.13,.92,pz+.28,.053,.065,.035,'#423e36');m.box(px+.13,.92,pz+.28,.053,.065,.035,'#423e36');
      m.box(px,.61,pz+.28,.18,.12,.17,'#c98542');m.box(px,.48,pz,.48,.12,.45,'#d89b54');
    }else if(feature===7){
      const stage=world.garden_at(x,z);m.box(px,.012,pz,.83,.04,.76,stage===3?'#68503e':'#96704e');
      if(stage>=2){m.box(px,.05,pz,.055,.39,.06,'#53784e');m.crown(px-.09,.12,pz,.23,.16,.16,'#78a657');}
      if(stage===4)m.crown(px,.36,pz,.29,.26,.27,cultivarColor(world.cultivar_at(x,z)));
    }
  }
  for(const station of trailStations(world)){
    for(const [dx,dz,w,d,color] of trailMarkerParts){
      const x=station.x+.5+dx,z=station.z+.5+dz;
      m.quad([x-w/2,.03,z-d/2],[x+w/2,.03,z-d/2],[x+w/2,.03,z+d/2],[x-w/2,.03,z+d/2],color);
    }
  }
  // Layered strips hug the actual coast; sea lies below land, so the foam
  // cannot obscure terrain or affect collision.
  for(let z=0;z<32;z++)for(let x=0;x<32;x++)if(world.cell(x,z)%8){
    shoreEdges(x,z,(a,b)=>world.cell(a,b)%8,(a,b,c,d,dx,dz)=>{
      for(const [inner,outer,color] of [[.025,.085,'#d8f0da'],[.085,.22,'#99d8d2']]){
        const at=(x,z,o)=>[x+dx*o,-.085,z+dz*o];
        m.quad(at(a,b,inner),at(c,d,inner),at(c,d,outer),at(a,b,outer),color);
      }
    });
  }
  return m.finish();
}
export function buildExplorerMesh(tool=0,aiming=false,striking=false,seated=false,outfit=0,appearance=defaultAppearance){
  const [coat,boots,satchel]=outfitPalette(outfit);
  const {skin,hair,eyes,style}=appearance;
  const m=new Mesh();
  for(const dx of [-.11,.11]){if(seated){m.box(dx,-.18,.24,.16,.22,.22,boots);m.box(dx,.05,.13,.17,.15,.32,'#bd8054');}else m.box(dx,0,0,.16,.22,.22,boots);}
  m.box(0,.2,0,.43,.53,.33,coat);m.box(-.29,.21,0,.12,.39,.15,skin);m.box(.29,.21,0,.12,.39,.15,skin);
  m.ellipsoid(0,.97,0,.64,.67,.62,skin,6,12);
  m.ellipsoid(0,1.19,-.035,.69,.36,.65,hair,4,10);
  if(style===1)m.ellipsoid(-.15,1.28,.045,.40,.25,.44,hair,3,8);
  else if(style===2)for(const dx of [-.21,0,.21])m.ellipsoid(dx,1.32,-.06,.29,.30,.32,hair,3,8);
  else if(style===3)m.ellipsoid(0,1.42,-.21,.31,.30,.30,hair,4,8);
  m.box(-.12,.91,.277,.065,.065,.035,eyes);m.box(.12,.91,.277,.065,.065,.035,eyes);
  m.box(0,.38,-.19,.34,.24,.13,satchel);
  if(tool===1){
    m.beam([.32,.36,.10],[.43,1.5,.68],.026,'#946a42');
    m.box(.34,.42,.17,.10,.1,.13,'#d5bf89');
  }else if(tool===4){
    const y=striking?.40:aiming?.81:1.10,z=striking?.88:aiming?.66:.33;
    m.beam([.27,.24,.10],[.48,y-.05,z],.033,'#98704d');
    const hoop=i=>[.48+.26*Math.cos(i*Math.PI/6),y+.22*Math.sin(i*Math.PI/6),z];
    for(let i=0;i<12;i++){m.beam(hoop(i),hoop(i+1),.025,'#ddbd74');if(i%2===0)m.beam(hoop(i),[.48,y-.20,z+.20],.009,'#c9d9c2');}
  }else if(tool===5){m.beam([.28,.22,.16],[.48,.98,.37],.032,'#98704d');m.box(.49,.87,.37,.36,.21,.10,'#a4b5af');
  }else if(tool===3){
    m.beam([.30,.86,.12],[.53,.15,.35],.035,'#98704d');m.box(.53,.06,.35,.22,.24,.065,'#90a39c');m.box(.30,.83,.12,.15,.07,.08,'#a7805b');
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

// Original visual-only terrain stylization. No effect on saved terrain/collision.
export function tileHash(x,z) {
 let n=(Math.imul(x,0x45d9f3b)^Math.imul(z,0x119de1f3))>>>0;
 n=Math.imul(n^(n>>>16),0x45d9f3b)>>>0;
 return (n^(n>>>16))>>>0;
}
const grass=[
 ['#d2dfd5','#d3e0d6','#d4e0d4','#d1ded3','#d4dfd5','#d3dfd6'],
 ['#99c783','#97c582','#9bc883','#96c481','#9ac784','#98c582'],
 ['#83b873','#82b772','#84b973','#81b671','#85b974','#83b772'],
 ['#b1ad72','#b2ae73','#b3ae72','#afab71','#b3af73','#b1ac72']
];
const sand=['#eed39a','#efd49b','#eed49d','#efd29a','#edd39a','#efd49c'];
export const treePalettes=[
 Object.freeze({trunk:'#846d5b',base:'#779891',left:'#8fa7a0',right:'#8aa39a',top:'#c7ddd6',accent:'#e9f1e8',blade:'#bdcfc2'}),
 Object.freeze({trunk:'#906844',base:'#498a56',left:'#78aa6a',right:'#77b66e',top:'#a8ca80',accent:'#f8c4bd',blade:'#78ab66'}),
 Object.freeze({trunk:'#906844',base:'#377b54',left:'#54965a',right:'#4f945e',top:'#78ab61',accent:'#f2aa65',blade:'#6fa15e'}),
 Object.freeze({trunk:'#906245',base:'#a86d3d',left:'#c68d49',right:'#bb8341',top:'#e3ae57',accent:'#f3c58b',blade:'#9a975d'})
];
export function seasonalTree(season){return treePalettes[season]??treePalettes[2];}
export function groundColor(kind,x,z,season=2){if(kind===3)return "#a8734a";return (kind===1?sand:(grass[season]??grass[2]))[tileHash(x,z)%6];}
// Clockwise edges of a land cell, in world coordinates.
const edges=Object.freeze([[0,0,1,0,0,-1],[1,0,1,1,1,0],[1,1,0,1,0,1],[0,1,0,0,-1,0]]);
export function shoreEdges(x,z,ground,visit){
 for(const [x0,z0,x1,z1,dx,dz]of edges)if(ground(x+dx,z+dz)===0)visit(x+x0,z+z0,x+x1,z+z1,dx,dz);
}

// Immutable terrain for the prototype: one compact byte per cell. Features
// remain live because pickup and later actions mutate them.
export function groundCache(world,size=32){
 const cells=new Uint8Array(size*size);
 for(let z=0;z<size;z++)for(let x=0;x<size;x++)cells[z*size+x]=world.cell(x,z)%8;
 return (x,z)=>x>=0&&x<size&&z>=0&&z<size?cells[z*size+x]:0;
}

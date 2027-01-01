// Original visual-only terrain stylization. No effect on saved terrain/collision.
export function tileHash(x,z) {
 let n=(Math.imul(x,0x45d9f3b)^Math.imul(z,0x119de1f3))>>>0;
 n=Math.imul(n^(n>>>16),0x45d9f3b)>>>0;
 return (n^(n>>>16))>>>0;
}
const grass=['#83b873','#82b772','#84b973','#81b671','#85b974','#83b772'];
const sand=['#eed39a','#efd49b','#eed49d','#efd29a','#edd39a','#efd49c'];
export function groundColor(kind,x,z){return (kind===1?sand:grass)[tileHash(x,z)%6];}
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

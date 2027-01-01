// Original bench geometry reused across the two independent renderers.
// Each entry encodes local position, dimensions, and color in world units.
const parts=[
 [-.29,0,0,.10,.34,.38,'#654e42'],[.29,0,0,.10,.34,.38,'#654e42'],
 [-.29,.34,-.16,.08,.34,.08,'#785744'],[.29,.34,-.16,.08,.34,.08,'#785744'],
 [0,.32,0,.85,.10,.44,'#b98b61'],[0,.54,-.17,.85,.13,.08,'#d3a779']
];
const rotated=Object.freeze([[1,0],[0,1],[-1,0],[0,-1]].map(([c,s])=>Object.freeze(parts.map(([x,y,z,w,h,d,color])=>Object.freeze([x*c-z*s,y,x*s+z*c,s?d:w,h,s?w:d,color])).sort((a,b)=>a[2]-b[2]||a[1]-b[1]))));
export const benchParts=direction=>rotated[direction]??rotated[0];
export const benchFacing=direction=>['south','west','north','east'][direction]??'south';

export function benchSeat(world){
 const index=world.bench_location()-2,[fx,fz]=[[0,1],[-1,0],[0,-1],[1,0]][world.bench_orientation()];
 return [index%32+.5,Math.floor(index/32)+.5,fx,fz];
}

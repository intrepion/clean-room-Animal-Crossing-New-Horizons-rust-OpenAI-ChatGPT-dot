// Original cedar-post and rail geometry shared by both browser renderers.
const PARTS=[[-.38,0,0,.12,.85,.12,'#956238'],[.38,0,0,.12,.85,.12,'#956238'],[0,.28,0,.82,.13,.09,'#c58c54'],[0,.58,0,.82,.13,.09,'#c58c54']];
export function fenceParts(style){
 return style===2?PARTS.map(([x,y,z,w,h,d,c])=>[-z,y,x,d,h,w,c]):PARTS;
}

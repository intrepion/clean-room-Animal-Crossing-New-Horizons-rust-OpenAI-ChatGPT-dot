// Original coastal lantern: stone plinth, tapered timber post, and amber glass.
export const lanternParts=Object.freeze([
 [0,0,0,.50,.12,.50,'#81948e'],
 [0,.12,0,.15,.88,.15,'#8c674c'],
 [0,.99,0,.38,.07,.38,'#715b47'],
 [0,1.06,0,.27,.30,.27,'#d9b878'],
 [0,1.36,0,.43,.09,.43,'#526b62'],
 [0,1.45,0,.26,.09,.26,'#526b62']
].map(Object.freeze));

// One bounded source; coordinates are identical to the persistent furniture tile.
export function lanternLight(world,phase){
 const index=world.lantern_location()-2;
 return world.lantern_lit()&&index>=0?[index%32+.5,Math.floor(index/32)+.5,[.85,.28,.12,.65][phase]??.12]:[0,0,0];
}

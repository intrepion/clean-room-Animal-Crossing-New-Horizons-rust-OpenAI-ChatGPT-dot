// Original palette shared by both web renderers. Cultivars are authoritative Rust values.
export const CULTIVAR_NAMES=['Coral','Cream','Violet','Seaglass'];
export const CULTIVAR_COLORS=['#f4c4ad','#f3dfa1','#be9acd','#91c9b3'];
export function cultivarColor(kind){return CULTIVAR_COLORS[kind]??CULTIVAR_COLORS[0];}

export function cultivarCollection(mask){
 return CULTIVAR_NAMES.map((name,id)=>({name,color:cultivarColor(id),unlocked:!!(mask&(1<<id)),primary:id<2}));
}

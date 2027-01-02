// A single bounded engine snapshot. This guide does not change the island.
const decoder=new TextDecoder('utf-8',{fatal:true});
function label(world,index,part){
 const n=world.island_review_text_len(index,part);
 if(n<1||n>128)throw Error('Invalid island review text');
 return decoder.decode(Uint8Array.from({length:n},(_,i)=>world.island_review_text_byte(index,part,i)));
}
export function readIslandReview(world){
 world.island_review_prepare();
 const [version,rating,total,...scores]=Array.from({length:8},(_,i)=>world.island_review_word(i));
 if(version!==1||rating!==Math.min(5,Math.floor(total/20)+1)||total!==scores.reduce((sum,n)=>sum+n,0)||scores.some(n=>n>20))throw Error('Invalid island review');
 return {rating,total,measures:scores.map((score,index)=>({score,name:label(world,index,0),suggestion:label(world,index,1)}))};
}

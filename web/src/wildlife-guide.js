const decode=new TextDecoder('utf-8',{fatal:true});
const unknown=['Coastal fish','Evening fish','Buried fossil','Coastal tree beetle','Warm-season moth','Summer dawn fish'];
function text(world,index,part){
 const n=world.wildlife_text_len(index,part);if(!n||n>64)return '';
 const bytes=new Uint8Array(n);
 for(let i=0;i<n;i++)bytes[i]=world.wildlife_text_byte(index,part,i);
 return decode.decode(bytes);
}
export function guideRows(world){
 const mask=world.wildlife_window_mask();
 const found=[world.fish_caught(),world.moonstripe_caught(),world.fossils_gathered(),world.insects_caught(),world.moths_caught(),world.copperwake_caught()];
 return found.map((count,index)=>({index,name:count?text(world,index,0):unknown[index],window:text(world,index,1),active:!!(mask&(1<<index))}));
}

// The shared Rust catalog is authoritative. Rendering consumes only reviewed colors.
const decoder=new TextDecoder('utf-8',{fatal:true});
export const defaultAppearance={skin:'#e6b997',hair:'#664a41',eyes:'#423e36',style:0};
const cache=new WeakMap();
export function appearanceVisual(world,code){
 const hit=cache.get(world);if(hit?.code===code)return hit.value;
 const values=[0,1,2].map(i=>world.appearance_palette_word(code,i));
 if(values.some(v=>v===0xffffffff))return defaultAppearance;
 const [skin,hair,eyes]=values.map(v=>'#'+v.toString(16).padStart(6,'0'));
 const value={skin,hair,eyes,style:(code>>8)&3};cache.set(world,{code,value});return value;
}
export function appearanceOptions(world,group){
 const options=[];
 for(let i=0;i<8;i++){
  const n=world.appearance_name_len(group,i);if(!n)break;
  if(n>64)throw Error('Invalid appearance label');
  const bytes=Uint8Array.from({length:n},(_,j)=>world.appearance_name_byte(group,i,j));
  options.push(decoder.decode(bytes));
 }
 return options;
}
export function appearanceFields(code){return [code&7,(code>>3)&7,(code>>6)&3,(code>>8)&3];}
export function appearanceWord(fields){return fields[0]|fields[1]<<3|fields[2]<<6|fields[3]<<8;}

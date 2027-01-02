// One original conversation catalog shared with every native client.
const decode=new TextDecoder('utf-8',{fatal:true});
export function conversationText(world,resident,code){
 const size=world.resident_dialogue_len(resident,code);
 if(!size||size>128)return '';
 const bytes=new Uint8Array(size);
 for(let i=0;i<size;i++)bytes[i]=world.resident_dialogue_byte(resident,code,i);
 return decode.decode(bytes);
}

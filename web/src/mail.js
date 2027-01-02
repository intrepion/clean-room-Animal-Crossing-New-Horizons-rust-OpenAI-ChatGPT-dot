// Original authored text is read from the shared Rust catalog, not duplicated here.
const decoder=new TextDecoder('utf-8',{fatal:true});
export function postcardRows(world){
 const rows=[];
 for(let i=0;i<7;i++){
  const day=world.mail_day(i),encoded=world.mail_code(i);
  if(!day)break;
  const kind=encoded&127,sender=world.mail_sender(kind),length=world.mail_text_len(kind);
  if(!length||length>128||sender<1||sender>2)continue;
  const bytes=new Uint8Array(length);
  for(let j=0;j<length;j++)bytes[j]=world.mail_text_byte(kind,j);
  const date=String(day).padStart(8,'0'),label=date.slice(0,4)+'-'+date.slice(4,6)+'-'+date.slice(6);
  rows.push({day,kind,read:!!(encoded&128),label,sender:sender===1?'Alder Finch':'Mira Sedge',text:decoder.decode(bytes)});
 }
 return rows;
}
export function mailBadge(count){return 'Island mail · '+count+' unread';}

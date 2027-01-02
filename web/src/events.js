import {clockLabel} from './calendar.js';
const names=['Tideglass Trail','Northlight Catch Day'];
const time=minute=>String(Math.floor(minute/60)).padStart(2,'0')+':'+String(minute%60).padStart(2,'0');
export function eventCalendarRows(world){
 return names.flatMap((name,index)=>{
  const date=world.island_event_word(index,0);
  if(date<0)return [];
  const opens=world.island_event_word(index,1),closes=world.island_event_word(index,2),active=world.island_event_word(index,3)===1,unlocked=world.island_event_word(index,4)===1;
  return [{index,date,label:name+' · '+clockLabel(date,opens)+'–'+time(closes)+(active?' · Open now':unlocked?'':' · Build Northlight pier first')}];
 });
}

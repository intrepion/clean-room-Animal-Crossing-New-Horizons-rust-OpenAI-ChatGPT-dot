export const PHASES=['Night','Dawn','Day','Dusk'];
export const SEASONS=['Winter','Spring','Summer','Autumn'];
export function civilParts(date){return [date.getFullYear(),date.getMonth()+1,date.getDate(),date.getHours(),date.getMinutes()];}
export function clockLabel(key,minute){
 const year=Math.floor(key/10000),month=Math.floor(key/100)%100,day=key%100,hour=Math.floor(minute/60);
 const names=['Jan','Feb','Mar','Apr','May','Jun','Jul','Aug','Sep','Oct','Nov','Dec'];
 return names[month-1]+' '+day+', '+year+' · '+String(hour).padStart(2,'0')+':'+String(minute%60).padStart(2,'0');
}
export function updateClock(world,element,date=new Date()){
 if(world.clock_set(...civilParts(date))!==1)return false;
 const text=clockLabel(world.clock_date(),world.clock_minute())+' · '+SEASONS[world.clock_season()]+' · '+PHASES[world.clock_phase()];
 if(element.textContent!==text)element.textContent=text;
 return true;
}

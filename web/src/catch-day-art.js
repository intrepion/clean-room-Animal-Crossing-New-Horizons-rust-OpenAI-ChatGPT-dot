// Original fishing pennants share their earned bits and palette with Rust.
export function fishingPennants(world,width){
 const bits=world.catch_day_pennants();
 if(!bits)return [];
 return Array.from({length:4},(_,index)=>({index,x:width/2-1.1+.55*index,earned:!!(bits&(1<<index)),color:'#'+world.catch_day_pennant_color(index).toString(16).padStart(6,'0')})).filter(p=>p.earned);
}

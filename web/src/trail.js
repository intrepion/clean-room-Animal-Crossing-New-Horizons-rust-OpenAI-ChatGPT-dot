// Original Tideglass Trail; coordinates and calendar come from the shared Rust model.
const decoder=new TextDecoder('utf-8',{fatal:true});
export const KEEPSAKES=['Winter tideglass','Spring tideglass','Summer tideglass','Autumn tideglass'];
export function trailStations(world){
 return Array.from({length:4},(_,i)=>{
  const code=i+1,tile=world.trail_station_tile(code)-1,n=world.trail_station_text_len(code);
  if(tile<0||!n||n>64)throw Error('Invalid trail catalog');
  const bytes=Uint8Array.from({length:n},(_,j)=>world.trail_station_text_byte(code,j));
  return {code,x:tile%32,z:Math.floor(tile/32),name:decoder.decode(bytes)};
 });
}
export function trailReview(world){
 const [day,station,visits,badges,completed]=Array.from({length:5},(_,i)=>world.trail_review_word(i));
 return {day,station,visits,badges,completed};
}
export function trailStatus(review){
 if(!review.day)return 'Tideglass Trail · Saturday';
 if(review.visits===15)return 'Tideglass Trail · Complete';
 return 'Tideglass Trail · '+[1,2,4,8].filter(bit=>review.visits&bit).length+'/4';
}

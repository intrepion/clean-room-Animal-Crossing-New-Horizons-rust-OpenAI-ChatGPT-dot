// Original low-profile inlays leave the middle of each shore station clear.
// Flat stone corners never create a gameplay obstacle or hide a shell.
export const TIDEGLASS='#4b9b91',BRASS='#d9ad62';
export const trailMarkerParts=Object.freeze([
 [-.32,-.32,.18,.18,TIDEGLASS],[.32,-.32,.18,.18,TIDEGLASS],
 [-.32,.32,.18,.18,TIDEGLASS],[.32,.32,.18,.18,TIDEGLASS],
 [0,-.39,.22,.07,BRASS],[0,.39,.22,.07,BRASS],
 [-.39,0,.07,.22,BRASS],[.39,0,.07,.22,BRASS],
]);

// Slots are visually separate from the window; the frame is wall-mounted and non-solid.
export function keepsakeGallery(world,width){
 const badges=world.trail_review_word(3);
 if(!badges)return [];
 const x=width/2+1.06;
 const slots=[];
 for(let i=0;i<4;i++){
  const color=badges&(1<<i)?'#'+world.trail_badge_color(i).toString(16).padStart(6,'0'):'#b3a187';
  slots.push({x:x+.18+(i%2)*.48,y:.78+Math.floor(i/2)*.32,color,earned:!!(badges&(1<<i))});
 }
 return slots;
}

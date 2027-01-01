export const SAVE_KEY='driftwillow:island:v1';
export function encodeSnapshot(world) {
  world.save_prepare();
  return Array.from({length:world.save_len()},(_,i)=>world.save_byte(i).toString(16).padStart(2,'0')).join('');
}
export function restoreSnapshot(world,value) {
  if(typeof value!=='string'||value.length!==world.save_len()*2||!/^[0-9a-f]+$/i.test(value))return false;
  for(let i=0;i<world.save_len();i++)if(world.restore_byte(i,Number.parseInt(value.slice(i*2,i*2+2),16))!==1)return false;
  return world.restore_commit()===1;
}

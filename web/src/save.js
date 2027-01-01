export const SAVE_KEY='driftwillow:island:v1';
export const PORTABLE_PAYLOAD_LIMIT=8192;
export const PORTABLE_DOCUMENT_LIMIT=8194;
export function portablePayload(text){
  if(typeof text!=='string'||new TextEncoder().encode(text).length>PORTABLE_DOCUMENT_LIMIT)return null;
  const value=text.trim();
  if(!value||value.length%2!==0||value.length>PORTABLE_PAYLOAD_LIMIT||!/^[0-9a-f]+$/i.test(value))return null;
  return value.toLowerCase();
}
export function encodeSnapshot(world) {
  world.save_prepare();
  return Array.from({length:world.save_len()},(_,i)=>world.save_byte(i).toString(16).padStart(2,'0')).join('');
}
export function stageSnapshot(world,value) {
  if(typeof value!=='string'||value.length%2!==0||value.length>PORTABLE_PAYLOAD_LIMIT||!/^[0-9a-f]+$/i.test(value))return false;
  const size=value.length/2;if(world.restore_prepare(size)!==1)return false;
  for(let i=0;i<size;i++)if(world.restore_byte(i,Number.parseInt(value.slice(i*2,i*2+2),16))!==1)return false;
  return true;
}

export function validateSnapshot(world,value) { return stageSnapshot(world,value)&&world.restore_validate()===1; }
export function restoreSnapshot(world,value) { return stageSnapshot(world,value)&&world.restore_commit()===1; }

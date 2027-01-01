// One cooperating writer per origin/save key. Exact baseline comparison also
// detects out-of-protocol changes observed before a write; it cannot lock legacy apps.
export function createSaveLease({get,set,locks,key,initial,onStatus=()=>{}}){
 let baseline=initial,state='idle',unlock=null,request=null;
 const change=next=>{state=next;onStatus(next);};
 const release=()=>{
  const done=unlock;unlock=null;if(done)done();
  if(state==='writer')change('released');
 };
 function conflict(){release();change('conflict');return 'conflict';}
 function observe(){
  if(state==='conflict')return;
  try{if(get()!==baseline)conflict();}catch{release();change('unavailable');}
 }
 async function acquire(){
  if(state==='writer')return true;
  if(state==='conflict')return false;
  if(!locks?.request){change('unavailable');return false;}
  // A BFCache return can happen before the previous request has fully settled.
  if(request)await request.catch(()=>{});
  let admitted;
  const ready=new Promise(resolve=>{admitted=resolve;});
  try{
   request=locks.request(key+':writer',{mode:'exclusive',ifAvailable:true},lock=>{
    if(!lock){change('busy');admitted(false);return;}
    try{if(get()!==baseline){conflict();admitted(false);return;}}
    catch{change('unavailable');admitted(false);return;}
    return new Promise(done=>{unlock=done;change('writer');admitted(true);});
   });
   request.catch(()=>{release();change('unavailable');admitted(false);});
  }catch{change('unavailable');admitted(false);}
  return ready;
 }
 function write(value){
  if(state!=='writer')return state;
  try{
   if(get()!==baseline)return conflict();
   set(value);baseline=value;return 'saved';
  }catch{return 'failed';}
 }
 return {acquire,release,observe,write,status:()=>state};
}
export const saveIssue=state=>({
 busy:'Another tab holds this island’s save lock. Export your draft from Backup, then close the other tab and reload.',
 conflict:'A newer island save exists. Export your draft from Backup, then reload to open the newer island.',
 unavailable:'Safe local saving is unavailable here. You can play and export your island from Backup.',
 released:'This tab no longer holds the save lock. Export your draft or reload.',
 failed:'Island could not be saved. Local storage may be full or disabled.'
}[state]??'');

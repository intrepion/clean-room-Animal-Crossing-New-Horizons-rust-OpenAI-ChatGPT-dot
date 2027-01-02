// The Rust ledger supplies all progress and reward authority.
export const CARE_TASKS=['','Gather a branch from a tree','Catch a fish','Gather a stone','Gather a piece of wood','Catch an insect'];
export function decodeCareWord(word){
 const kind=word&15;
 if(kind<1||kind>=CARE_TASKS.length)return null;
 const shells=(word>>>4)&3,greeted=(word>>>6)&1,activity=(word>>>7)&1,claimed=(word>>>8)&1;
 return {kind,shells,greeted,activity,claimed,complete:shells===2&&greeted===1&&activity===1};
}

export function careBadge(word){
 const b=decodeCareWord(word);
 if(!b)return 'Daily care · next at 5 AM';
 if(b.claimed)return 'Daily care · reward claimed';
 if(b.complete)return 'Daily care · claim ready';
 const completed=Number(b.shells===2)+b.greeted+b.activity;
 return 'Daily care · '+completed+'/3 goals';
}

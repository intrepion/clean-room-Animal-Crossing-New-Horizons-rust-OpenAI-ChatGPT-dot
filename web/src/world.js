import {readIslandReview} from './island-review.js';
import {postcardRows,mailBadge} from './mail.js';
import {guideRows} from './wildlife-guide.js';
import {trailStations,trailReview,trailStatus,KEEPSAKES} from './trail.js';
import {trailMarkerParts} from './trail-art.js';
import {MAILBOX_BODY,MAILBOX_CAP,MAILBOX_SLOT,MAILBOX_BRASS} from './mailbox-art.js';
import {portablePayload,PORTABLE_DOCUMENT_LIMIT,SAVE_KEY,encodeSnapshot,restoreSnapshot,validateSnapshot} from './save.js';
import {createSaveLease,saveIssue} from './save-lease.js';
import {VIEWS,nextView,viewUnit,project,follow} from './camera.js';
export {project} from './camera.js';
// Original procedural art; all world rules are in Rust.
import {InputGate,ToolCycleGate,PanelGate,inputVector,controllerProfile,rolePressed,standardPad} from './input.js';
import {photoFilename,photoData} from './photo.js';
import {CULTIVAR_NAMES,cultivarColor,cultivarCollection} from './garden-art.js';
import {ROOF_NAMES,roofPalette} from './roof-art.js';
import {fenceParts} from './fence-art.js';
import {CARE_TASKS,decodeCareWord,careBadge} from './care-board.js';
import {outfitPalette,OUTFIT_NAMES} from './outfit-art.js';
import {appearanceVisual,appearanceFields,appearanceWord,appearanceOptions} from './appearance.js';
import {lanternParts,lanternLight} from './lantern-art.js';
import {benchParts,benchFacing,benchSeat} from './bench-art.js';
import {makeMap,describeMapTile,mapTile,islandLandmarks,sector} from './map.js';
import {FrameGate} from './frame-gate.js';
import {updateClock} from './calendar.js';
import {PATH_COLORS,PATH_NAMES,nextPathMaterial} from './path-art.js';
import {lightPalette} from './light.js';
import {eventCalendarRows} from './events.js';
import {WEATHER,drawWeather,outlookRows} from './weather.js';
import {conversationText} from './resident.js';
import {drawRoom,decorNames,rugNames,decodeRugPose,encodeRugPose,centeredRugPose,rugFootprint,adjustedRugPose} from './room-art.js';
import {createIslandRenderer} from './webgl-island.js';
import {groundColor,tileHash,shoreEdges,groundCache,seasonalTree} from './terrain-art.js';
export {inputVector} from './input.js';
export async function start(root) {
  const canvas=root.querySelector('canvas'),ctx=canvas.getContext('2d',{alpha:false});
  const response=await fetch(root.dataset.base+root.dataset.wasm);
  if(!response.ok) throw Error('WASM request failed');
  const {instance}=await WebAssembly.instantiate(await response.arrayBuffer());
  const world=instance.exports;
  world.reset(42);
  const ready=root.querySelector('#ready'),shells=root.querySelector('#shells'),twigs=root.querySelector('#twigs'),fishCount=root.querySelector('#fish-count'),balance=root.querySelector('#balance'),message=root.querySelector('#message');
  const saveButton=root.querySelector('#save');
  const roomKey=()=>world.inside()?world.room_x()+":"+world.room_z()+":"+world.room_fx()+":"+world.room_fz():"outside";
  let lastRoom=roomKey();
  let saveAllowed=true,lastX=world.x(),lastZ=world.z(),lastCollected=world.collected_count(),lastFx=world.facing_x(),lastFz=world.facing_z();lastRoom=roomKey();
  let stored=null;
  try {
    stored=localStorage.getItem(SAVE_KEY);
    if(stored!==null&&!restoreSnapshot(world,stored)){
      saveAllowed=false;saveButton.textContent='Replace damaged save';
      message.textContent='Your old island save is damaged. It has not been overwritten.';
    }else if(stored!==null){message.textContent='Welcome back to your island.';}
  }catch{saveAllowed=false;message.textContent='Local storage is unavailable. You can still explore.';}
  const saveStatus=root.querySelector('#save-status');
  const showSaveState=state=>{saveStatus.dataset.state=state;const issue=saveIssue(state);saveStatus.textContent=issue;saveStatus.hidden=!issue;};
  const lease=createSaveLease({get:()=>localStorage.getItem(SAVE_KEY),set:value=>localStorage.setItem(SAVE_KEY,value),locks:navigator.locks,key:SAVE_KEY,initial:stored,onStatus:showSaveState});
  await lease.acquire();
  addEventListener('storage',event=>{if(event.key===SAVE_KEY||event.key===null)lease.observe();});
  shells.textContent=String(world.shells());twigs.textContent=String(world.twigs());fishCount.textContent=String(world.fish_count()+world.moonstripe_count()+world.copperwake_count());balance.textContent=String(world.balance());
  lastX=world.x();lastZ=world.z();lastCollected=world.collected_count();lastFx=world.facing_x();lastFz=world.facing_z();lastRoom=roomKey();
  let onCareProgress=()=>{},onMailProgress=()=>{};
  function persist(explicit=false){
    onCareProgress();onMailProgress();
    if(!explicit&&!saveAllowed)return;
    try{
      const value=encodeSnapshot(world);
      const result=lease.write(value);if(result!=='saved'){showSaveState(result);if(explicit)message.textContent=saveIssue(result);return;}
      showSaveState('writer');saveAllowed=true;saveButton.textContent='Save island';
      lastX=world.x();lastZ=world.z();lastCollected=world.collected_count();lastFx=world.facing_x();lastFz=world.facing_z();lastRoom=roomKey();
      if(explicit)message.textContent='Island saved on this device.';
    }catch{message.textContent='Island could not be saved. Local storage may be full or disabled.';}
  }
  const flush=()=>{if(world.x()!==lastX||world.z()!==lastZ||world.collected_count()!==lastCollected||world.facing_x()!==lastFx||world.facing_z()!==lastFz||roomKey()!==lastRoom)persist();};
  saveButton.addEventListener('click',()=>persist(true));
  setInterval(flush,1000);
  addEventListener('pagehide',()=>{flush();lease.release();});
  addEventListener('pageshow',event=>{if(event.persisted)void lease.acquire();});
  const islandClock=root.querySelector('#island-clock'),marketHeld=root.querySelector('#market-held');
  const weatherLabel=root.querySelector('#island-weather'),weatherOutlook=root.querySelector('#weather-outlook-list');
  let lastWeatherPeriod=-1;
  let gardenRevision=0,sceneRevision=0,landscapeRevision=0;
  let eventCalendarKey="";const eventCalendar=root.querySelector("#event-calendar-list");
  let onCareDayChange=()=>{},onMailDayChange=()=>{},onWildlifeClock=()=>{},onTrailClock=()=>{},onNeighborDayChange=()=>{},onCatchClock=()=>{};
  const refreshClock=()=>{
    if(!updateClock(world,islandClock))return;
    const text=WEATHER[world.clock_weather()];if(weatherLabel.textContent!==text)weatherLabel.textContent=text;
    const period=world.clock_date()*8+Math.floor(world.clock_minute()/180);
    if(period!==lastWeatherPeriod){
      lastWeatherPeriod=period;
      weatherOutlook.replaceChildren(...outlookRows(world).map(row=>{
        const li=document.createElement('li');li.dataset.weather=String(row.kind);li.textContent=row.label;return li;
      }));
    }
    const previousDay=world.gameplay_day(),spoiled=world.market_spoiled();
    if(world.refresh_day()===1){landscapeRevision++;gardenRevision++;persist();onCareDayChange();onMailDayChange();onNeighborDayChange();if(previousDay!==0)message.textContent='A new island day! Fresh shells have washed ashore.';const lost=world.market_spoiled()-spoiled;if(lost>0)message.textContent=lost+' saltroot basket'+(lost===1?' spoiled.':'s spoiled.')+' A new market week has begun.';}
    const eventKey=[world.clock_date(),world.clock_minute(),world.gameplay_day(),world.north_pier()].join(':');
    if(eventCalendarKey!==eventKey){eventCalendarKey=eventKey;eventCalendar.replaceChildren(...eventCalendarRows(world).map(row=>{const li=document.createElement('li');li.dataset.event=String(row.index);li.textContent=row.label;return li;}));}
    onWildlifeClock();onTrailClock();onCatchClock();
    const marketCountText=String(world.market_held());if(marketHeld.textContent!==marketCountText)marketHeld.textContent=marketCountText;
    const watered=world.rain_water();if(watered){gardenRevision++;persist();message.textContent='Rain watered '+watered+(watered===1?' garden bed.':' garden beds.');}
  };refreshClock();setInterval(refreshClock,1000);
  ready.textContent='Island ready';
  const keys=new Set(); const pointers=new Map(); let cx=world.x()/1000,cz=world.z()/1000,previous=performance.now(),acc=0,lastAction=false,phase=0,moving=false;
  let netAimSource=null,netPointerId=null,netStrikeUntil=0;
  let width=1,height=1,viewportRevision=0,viewIndex=0,lastCamera=false,lastPickup=false,paused=false,lastFishing=0;
  const gate=new InputGate(),toolGate=new ToolCycleGate(),panelGate=new PanelGate(),frameGate=new FrameGate();
  // The controller preference is separate from portable island progress.
  let padProfile='switch';
  try{const storedProfile=localStorage.getItem('driftwillow:controller-profile');if(storedProfile!==null)padProfile=controllerProfile(storedProfile);}catch{}
  const padProfileSelect=root.querySelector('#controller-profile'),padProfileHint=root.querySelector('#controller-profile-hint');
  function syncPadProfile(){
    padProfileSelect.value=padProfile;
    padProfileHint.textContent=padProfile==='switch'?'Right interact · Bottom run · Top pockets · Left pickup':'Bottom interact · Right run · Left pockets · Top pickup';
  }
  syncPadProfile();
  padProfileSelect.addEventListener('keydown',event=>{if(event.key!=='Escape')event.stopPropagation();});
  padProfileSelect.addEventListener('change',()=>{
    clearInput();padProfile=controllerProfile(padProfileSelect.value);
    try{localStorage.setItem('driftwillow:controller-profile',padProfile);}catch{}
    syncPadProfile();
  });
  const pauseButton=root.querySelector('#pause'),pauseScreen=root.querySelector('#pause-screen');
  const notesPanel=root.querySelector('#notes-panel'),notesToggle=root.querySelector('#notes-toggle');
  function collapseNotes(collapsed){
    notesPanel.dataset.collapsed=String(collapsed);
    notesToggle.setAttribute('aria-expanded',String(!collapsed));
    notesToggle.textContent=collapsed?'Show notes':'Hide notes';
    if(collapsed&&notesPanel.querySelector('#notes-detail').contains(document.activeElement))notesToggle.focus();
  }
  notesToggle.addEventListener('click',()=>collapseNotes(notesPanel.dataset.collapsed!=='true'));
  collapseNotes(matchMedia('(max-width:650px)').matches);

  const minimap=root.querySelector('#minimap'),mapButton=root.querySelector('#map-toggle');
  let mapUpdate=makeMap(world,minimap.querySelector('canvas'),minimap.querySelector('figcaption'),()=>landscapeRevision,root.querySelector('#landscape-map-summary'));
  function toggleMap(){if(world.inside())return;minimap.hidden=!minimap.hidden;mapButton.setAttribute('aria-pressed',String(!minimap.hidden));if(!minimap.hidden)mapUpdate();}
  mapButton.addEventListener('click',toggleMap);mapUpdate();
  const atlas=root.querySelector('#map-atlas'),atlasButton=root.querySelector('#atlas-open'),atlasCanvas=atlas.querySelector('canvas'),atlasDetail=root.querySelector('#atlas-detail');
  let atlasSelection=[0,0],atlasUpdate,landmarks=[];
  const landmarkSearch=atlas.querySelector('#landmark-search'),landmarkList=atlas.querySelector('#landmark-list'),landmarkEmpty=atlas.querySelector('#landmark-empty');
  function drawLandmarks(){
    const query=landmarkSearch.value.trim().toLocaleLowerCase('en'),matches=landmarks.filter(item=>(item.name+' '+item.state).toLocaleLowerCase('en').includes(query));
    landmarkList.replaceChildren();landmarkEmpty.hidden=matches.length!==0;
    for(const item of matches){const row=document.createElement('li'),name=document.createElement('span'),detail=document.createElement('small');name.textContent=item.name;detail.textContent=item.state+(item.x===null?'':' · '+sector(item.x*1000,item.z*1000));name.append(detail);row.append(name);
      if(item.x!==null){const button=document.createElement('button');button.type='button';button.textContent='Locate '+item.name;button.addEventListener('click',()=>{inspectAtlas(item.x,item.z);atlasCanvas.focus();});row.append(button);}
      landmarkList.append(row);
    }
  }
  landmarkSearch.addEventListener('input',drawLandmarks);
  landmarkSearch.addEventListener('keydown',event=>{if(event.key!=='Escape')event.stopPropagation();});
  function inspectAtlas(x,z){atlasSelection=[x,z];atlasDetail.textContent=describeMapTile(world,x,z);atlasUpdate();}
  atlasButton.addEventListener('click',()=>{if(paused||anyModal()||world.inside())return;clearInput();
    atlasUpdate=makeMap(world,atlasCanvas,atlas.querySelector('figcaption'),()=>landscapeRevision,null,()=>atlasSelection,320);
    landmarks=islandLandmarks(world);landmarkSearch.value='';drawLandmarks();inspectAtlas(Math.floor(world.x()/1000),Math.floor(world.z()/1000));atlas.showModal();atlasCanvas.focus();});
  atlasCanvas.addEventListener('click',event=>{const r=atlasCanvas.getBoundingClientRect();inspectAtlas(mapTile(event.clientX,r.left,r.width),mapTile(event.clientY,r.top,r.height));});
  atlasCanvas.addEventListener('keydown',event=>{const direction={ArrowLeft:[-1,0],ArrowRight:[1,0],ArrowUp:[0,-1],ArrowDown:[0,1]}[event.key];if(!direction)return;event.preventDefault();event.stopPropagation();inspectAtlas(Math.max(0,Math.min(31,atlasSelection[0]+direction[0])),Math.max(0,Math.min(31,atlasSelection[1]+direction[1])));});
  atlas.querySelector('button').addEventListener('click',()=>atlas.close());
  atlas.addEventListener('close',()=>{clearInput();previous=performance.now();if(!paused)atlasButton.focus();});

  const pockets=root.querySelector('#pockets'),pocketsButton=root.querySelector('#open-pockets'),pocketsGrid=root.querySelector('#pocket-grid');
  const journal=root.querySelector('#journal'),journalButton=root.querySelector('#open-journal');
  const backup=root.querySelector('#backup'),backupButton=root.querySelector('#open-backup');
  const backupInput=root.querySelector('#backup-input'),backupStatus=root.querySelector('#backup-status'),importButton=root.querySelector('#import-backup');
  let candidate=null,readToken=0;
  backupButton.addEventListener('click',()=>{if(paused||anyModal())return;clearInput();backup.showModal();flush();});
  function closeBackup(){clearInput();previous=performance.now();backup.close();if(!paused)backupButton.focus();}
  backup.querySelector('button[aria-label="Close backup"]').addEventListener('click',closeBackup);
  backup.addEventListener('close',()=>{readToken++;candidate=null;importButton.disabled=true;backupInput.value='';backupStatus.textContent='Choose a backup file to validate it.';});
  root.querySelector('#download-backup').addEventListener('click',()=>{
    const url=URL.createObjectURL(new Blob([encodeSnapshot(world)+'\n'],{type:'text/plain'}));
    const anchor=document.createElement('a');anchor.href=url;anchor.download='driftwillow-island.driftwillow';anchor.click();setTimeout(()=>URL.revokeObjectURL(url),1000);
    backupStatus.textContent='Backup downloaded. Keep it somewhere safe.';
  });
  backupInput.addEventListener('change',async()=>{
    const token=++readToken,file=backupInput.files?.[0];candidate=null;importButton.disabled=true;
    if(!file||file.size>PORTABLE_DOCUMENT_LIMIT){backupStatus.textContent='No valid bounded backup selected.';return;}
    try{const value=portablePayload(await file.slice(0,PORTABLE_DOCUMENT_LIMIT+1).text());if(token!==readToken)return;
      if(!validateSnapshot(world,value)){backupStatus.textContent='Invalid backup. Your current island has not changed.';return;}
      candidate=value;importButton.disabled=false;backupStatus.textContent='Valid island backup. Replace current island only if you are ready.';
    }catch{if(token===readToken)backupStatus.textContent='Could not read the backup.';}
  });
  importButton.addEventListener('click',()=>{
    if(!candidate||!validateSnapshot(world,candidate)){backupStatus.textContent='Backup no longer valid. Your island has not changed.';return;}
    // Check and write under the origin lock before mutating this tab's live island.
    const result=lease.write(candidate);if(result!=='saved'){showSaveState(result);backupStatus.textContent=saveIssue(result);return;}
    if(!restoreSnapshot(world,candidate)){backupStatus.textContent='Could not reopen the validated backup. Reload to recover it.';return;}
    cx=world.x()/1000;cz=world.z()/1000;phase=0;moving=false;lastFishing=0;lastFled=world.insect_fled_count();lastFledDay=world.gameplay_day();viewportRevision++;
    ground=groundCache(world);mapUpdate=makeMap(world,minimap.querySelector('canvas'),minimap.querySelector('figcaption'),()=>landscapeRevision,root.querySelector('#landscape-map-summary'));mapUpdate();
    shells.textContent=String(world.shells());twigs.textContent=String(world.twigs());fishCount.textContent=String(world.fish_count()+world.moonstripe_count()+world.copperwake_count());balance.textContent=String(world.balance());
    craftButton.hidden=true;sellOptions.hidden=true;enterButton.hidden=true;refreshRecipe();syncScene();refreshRod();saveAllowed=true;sceneRevision++;lastWeatherPeriod=-1;refreshClock();persist(true);
    if(message.textContent==='Island saved on this device.')message.textContent='Backup restored and saved on this device.';
    closeBackup();
  });

  const conversation=root.querySelector('#conversation'),collection=root.querySelector('#collection'),collectionButton=root.querySelector('#open-collection'),saleTray=root.querySelector('#sale-tray'),bulkSaleButton=root.querySelector('#bulk-sale');
  const fenceDialog=root.querySelector("#fence-dialog"),fenceButton=root.querySelector("#fence-open"),buyFence=root.querySelector("#buy-fence"),buyPier=root.querySelector("#buy-pier");
  const roofDialog=root.querySelector("#roof-dialog"),roofButton=root.querySelector("#roof-open");
  const cultivarDialog=root.querySelector("#cultivar-dialog"),cultivarButton=root.querySelector("#cultivar-open");
  const marketDialog=root.querySelector('#market-dialog'),marketButton=root.querySelector('#market-open');
  const storageDialog=root.querySelector("#home-storage"),rugDialog=root.querySelector("#rug-placement"),tableDialog=root.querySelector("#table-placement"),seatDialog=root.querySelector("#seat-placement");
  const photoDialog=root.querySelector('#photo-dialog'),photoButton=root.querySelector('#open-photo'),photoView=root.querySelector('#photo-view'),photoPreview=root.querySelector('#photo-preview'),photoSave=root.querySelector('#save-photo'),photoStatus=root.querySelector('#photo-status');
  const mailDialog=root.querySelector("#mail-dialog"),mailShortcut=root.querySelector("#mail-shortcut"),mailCounter=root.querySelector("#mail-counter"),mailList=root.querySelector("#mail-list"),mailSummary=root.querySelector("#mail-summary"),mailFeedback=root.querySelector("#mail-feedback");
  const appearanceDialog=root.querySelector('#appearance-dialog'),appearanceButton=root.querySelector('#appearance-open');
  const appearanceApply=root.querySelector('#appearance-apply'),appearanceFeedback=root.querySelector('#appearance-feedback'),appearanceGroup=root.querySelector('#appearance-options');
  const ringDialog=root.querySelector("#tool-ring"),ringButton=root.querySelector("#tool-ring-open"),ringFeedback=root.querySelector("#tool-ring-feedback"),ringOptions=[...root.querySelectorAll("#tool-ring-options button")];
  const anyModal=()=>ringDialog.open||appearanceDialog.open||mailDialog.open||photoDialog.open||pockets.open||journal.open||backup.open||conversation.open||collection.open||saleTray.open||atlas.open||storageDialog.open||rugDialog.open||tableDialog.open||seatDialog.open||marketDialog.open||cultivarDialog.open||roofDialog.open||fenceDialog.open;
  let appearanceExpected=0,appearanceCandidate=0;
  const appearanceGroups=['Skin tone','Hair color','Eye color','Hair style'];
  const previewHair=[
    'M25 41Q17 9 50 10Q82 9 75 41L68 28Q50 39 25 41Z',
    'M25 42Q19 12 49 10Q81 11 76 38L64 29Q42 32 25 42Z',
    'M24 41Q13 23 28 13Q34 3 45 11Q54 1 63 12Q80 8 79 28L75 39Q56 29 24 41Z',
    'M25 41Q18 13 45 11Q36 -1 51 0Q66 0 64 12Q82 17 75 41L68 28Q50 39 25 41Z',
  ];
  function drawAppearance(){
    const fields=appearanceFields(appearanceCandidate),a=appearanceVisual(world,appearanceCandidate);
    for(const button of appearanceGroup.querySelectorAll('button[data-group]'))button.setAttribute('aria-pressed',String(fields[Number(button.dataset.group)]===Number(button.dataset.index)));
    root.querySelector('#preview-skin').setAttribute('fill',a.skin);
    const hair=root.querySelector('#preview-hair');hair.setAttribute('fill',a.hair);hair.setAttribute('d',previewHair[a.style]);
    root.querySelector('#preview-eye-left').setAttribute('fill',a.eyes);root.querySelector('#preview-eye-right').setAttribute('fill',a.eyes);
    appearanceApply.disabled=appearanceExpected===appearanceCandidate;
  }
  for(let group=0;group<4;group++){
    const field=document.createElement('fieldset'),legend=document.createElement('legend');legend.textContent=appearanceGroups[group];field.append(legend);
    for(const [index,name]of appearanceOptions(world,group).entries()){
      const button=document.createElement('button');button.textContent=name;button.dataset.group=String(group);button.dataset.index=String(index);
      button.addEventListener('click',()=>{if(paused||!appearanceDialog.open)return;const fields=appearanceFields(appearanceCandidate);fields[group]=index;appearanceCandidate=appearanceWord(fields);drawAppearance();});field.append(button);
    }
    appearanceGroup.append(field);
  }
  appearanceButton.addEventListener('click',()=>{
    if(paused||anyModal())return;
    if(!world.appearance_available()){message.textContent='Visit your cottage to change your explorer appearance.';return;}
    clearInput();flush();appearanceExpected=world.appearance_code();appearanceCandidate=appearanceExpected;appearanceFeedback.textContent='';drawAppearance();appearanceDialog.showModal();
  });
  appearanceDialog.querySelector('button').addEventListener('click',()=>appearanceDialog.close());
  appearanceDialog.addEventListener('close',()=>{clearInput();previous=performance.now();if(!paused)appearanceButton.focus();});
  appearanceApply.addEventListener('click',()=>{
    if(paused||!appearanceDialog.open||appearanceApply.disabled)return;
    const result=world.appearance_change(appearanceExpected,appearanceCandidate);
    if(result===1){viewportRevision++;persist();appearanceDialog.close();message.textContent='Explorer appearance saved.';}
    else{appearanceFeedback.textContent='Appearance review changed. Close and reopen.';}
  });
  let lastUnread=-1,mailOpener=mailShortcut;
  onMailProgress=()=>{const count=world.mail_unread();if(count!==lastUnread){lastUnread=count;mailShortcut.textContent=mailBadge(count);}};
  onMailProgress();
  function drawMail(){
    const rows=postcardRows(world);mailSummary.textContent=world.mail_unread()+' unread · '+rows.length+' / 7 postcards';
    mailList.replaceChildren();
    if(!rows.length){const empty=document.createElement('p');empty.textContent='No postcards yet. Check again on a new island day.';mailList.append(empty);return;}
    for(const row of rows){
      const card=document.createElement('article');card.className='postcard';card.dataset.unread=String(!row.read);
      const title=document.createElement('h3');title.textContent=row.sender+(row.read?' · Read':' · New');
      const time=document.createElement('time');time.dateTime=row.label;time.textContent=row.label;
      const body=document.createElement('p');body.textContent=row.text;
      const read=document.createElement('button');read.className='save';read.textContent=row.read?'Read':'Mark as read';
      read.setAttribute('aria-label','Read postcard from '+row.sender+', '+row.label);read.disabled=row.read;
      read.addEventListener('click',()=>{
        if(paused||!mailDialog.open)return;
        const result=world.mail_read(row.day,row.kind);
        if(result===1){persist();mailFeedback.textContent='Postcard marked as read.';}
        else mailFeedback.textContent=result===4?'Already read.':result===2?'Face the cottage counter.':'This letter changed. Review your mail again.';
        drawMail();mailDialog.querySelector('button').focus();
      });
      card.append(title,time,body,read);mailList.append(card);
    }
  }
  onMailDayChange=()=>{if(mailDialog.open)drawMail();};
  function openMail(event){
    if(paused||anyModal())return;
    if(!world.mail_at_counter()){message.textContent='Face the cottage counter to check island mail.';return;}
    clearInput();flush();mailOpener=event.currentTarget;mailFeedback.textContent='';drawMail();mailDialog.showModal();
  }
  mailShortcut.addEventListener('click',openMail);mailCounter.addEventListener('click',openMail);
  mailDialog.querySelector('button').addEventListener('click',()=>mailDialog.close());
  mailDialog.addEventListener('close',()=>{clearInput();previous=performance.now();if(!paused)mailOpener.focus();});
  function closeConversation(){clearInput();previous=performance.now();conversation.close();if(!paused)root.querySelector('#action').focus();}
  conversation.querySelector('button').addEventListener('click',closeConversation);
  const giftReplies={1:['Alder: Thank you! I’ll put this on my windowsill.','Mira: What a lovely shell. I’ll sketch its little ridges.'],6:['Alder: You grew this? It will brighten my kitchen.','Mira: I can’t wait to see how it looks on my table.'],8:['Alder: A sunpear! I was saving an afternoon snack.','Mira: Oh, sunpears are my favorite! Thank you.']};
  function drawResidentMemento(){
    const mira=world.facing_resident()===2,name=mira?'Mira':'Alder';
    const points=mira?world.mira_friendship():world.alder_friendship(),goal=world.memento_threshold();
    root.querySelector('#resident-memento-status').textContent=world.friendship_mementos()&(mira?2:1)?name+'’s friendship portrait earned.':Math.min(points,goal)+' / '+goal+' toward '+name+'’s friendship portrait.';
  }
  function drawFriendshipMementos(){
    const rows=[['Alder Finch',world.alder_friendship()],['Mira Sedge',world.mira_friendship()]],goal=world.memento_threshold(),mask=world.friendship_mementos(),list=root.querySelector('#memento-list');
    list.replaceChildren();
    for(const [index,[name,points]] of rows.entries()){
      const row=document.createElement('li'),label=document.createElement('span'),status=document.createElement('strong'),bar=document.createElement('progress');
      label.textContent=name;status.textContent=mask&(1<<index)?'Portrait earned':Math.min(points,goal)+' / '+goal;
      bar.max=goal;bar.value=Math.min(points,goal);bar.setAttribute('aria-label',name+' friendship portrait progress');row.append(label,status,bar);list.append(row);
    }
  }
  function giveResident(kind){
    const mira=world.facing_resident()===2,name=mira?'Mira':'Alder';
    const result=mira?world.gift_mira(kind):kind===1?world.gift_alder_shell():kind===6?world.gift_alder_flower():world.gift_alder_fruit();
    root.querySelector('#gift-feedback').textContent=['',giftReplies[kind][Number(mira)],name+': One gift is plenty for today.','You have no '+({1:'shell',6:'dawnbell',8:'sunpear'}[kind])+' to give.','Say hello to '+name+' first.',name+': Your company is enough.','Choose a valid gift.'][result];
    root.querySelector('#resident-friendship').textContent='Friendship: '+(mira?world.mira_friendship():world.alder_friendship())+' / 100';drawResidentMemento();
    if(result===1){shells.textContent=String(world.shells());persist();}
  }
  root.querySelector('#gift-alder').addEventListener('click',()=>giveResident(1));
  root.querySelector('#gift-fruit').addEventListener('click',()=>giveResident(8));
  root.querySelector('#gift-flower').addEventListener('click',()=>giveResident(6));
  let reviewedErrand={day:0,status:0,kind:0,reward:0};
  const errandItems=['item','shell','twig','stone','wood'],errandReasons=['material.','coastal shell to sketch.','twig to use as a bookmark.','smooth stone for a paperweight.','piece of wood for a picture frame.'];
  function refreshMiraErrand(){
    const status=world.mira_errand_status(),kind=world.mira_errand_kind(),item=errandItems[kind]??'item',reward=world.mira_errand_reward();reviewedErrand={day:world.gameplay_day(),status,kind,reward};root.querySelector('#mira-errand').hidden=status===0;
    root.querySelector('#mira-errand-description').textContent=['','Mira is looking for a '+(errandReasons[world.mira_errand_kind()]??'material.')+' Reward: '+reward+' island coins.','Bring one '+(item==='shell'?'coastal shell':item)+' from your pockets. Reward: '+reward+' island coins.','Today’s errand is complete.'][status]+' · Completed: '+world.mira_errands();
    const accept=root.querySelector('#mira-accept'),deliver=root.querySelector('#mira-deliver');accept.hidden=status!==1;deliver.hidden=status!==2;accept.textContent='Accept '+item+' errand';deliver.textContent='Deliver '+item;
  }
  onNeighborDayChange=()=>{
    if(!conversation.open)return;
    refreshMiraErrand();
    root.querySelector('#resident-greeting').textContent='A new island day began. Close this conversation and say hello again.';
    for(const id of ['#gift-alder','#gift-fruit','#gift-flower'])root.querySelector(id).hidden=true;
  };
  root.querySelector('#mira-accept').addEventListener('click',()=>{if(!conversation.open||paused)return;const {day,status,kind}=reviewedErrand;const r=status===1?world.reviewed_mira_errand(day,status,kind):2;if(r===1){persist();refreshMiraErrand();root.querySelector('#mira-errand-feedback').textContent='Mira: Thanks! That will be a big help.';}else{refreshMiraErrand();root.querySelector('#mira-errand-feedback').textContent='Errand changed. Review today’s request.';}});
  root.querySelector('#mira-deliver').addEventListener('click',()=>{if(!conversation.open||paused)return;const {day,status,kind,reward}=reviewedErrand,item=errandItems[kind]??'item',r=status===2?world.reviewed_mira_errand(day,status,kind):2;if(r===1){persist();refreshMiraErrand();shells.textContent=String(world.shells());twigs.textContent=String(world.twigs());balance.textContent=String(world.balance());root.querySelector('#resident-friendship').textContent='Friendship: '+world.mira_friendship()+' / 100';}
    if(r===2)refreshMiraErrand();root.querySelector('#mira-errand-feedback').textContent=['','Mira: Perfect! Here are '+reward+' island coins for your time.','Errand changed. Review today’s request.','You have no '+item+' in pockets.'][r];});
  function talk(){
    const line=world.resident_conversation_code();if(!line)return;
    clearInput();const mira=world.facing_resident()===2,name=mira?'Mira':'Alder';
    root.querySelector('#resident-name').textContent=mira?'Mira Sedge':'Alder Finch';
    conversation.querySelector('.resident-portrait').textContent=mira?'❋':'✿';
    for(const id of ['#gift-alder','#gift-fruit','#gift-flower'])root.querySelector(id).hidden=false;
    root.querySelector('#resident-dialogue').textContent=conversationText(world,mira?2:1,line);
    const result=mira?world.greet_mira():world.greet_alder();root.querySelector('#gift-feedback').textContent='';
    root.querySelector('#resident-friendship').textContent='Friendship: '+(mira?world.mira_friendship():world.alder_friendship())+' / 100';drawResidentMemento();
    root.querySelector('#resident-greeting').textContent=result===1?'First hello today: +1 friendship.':result===2?'You have already greeted '+name+' today.':result===3?'Your friendship is at its current maximum.':'Say hello as the island day begins.';
    if(result===1||result===3){persist();viewportRevision++;}root.querySelector("#mira-errand-feedback").textContent="";refreshMiraErrand();conversation.showModal();
  }

  const fenceOptions=root.querySelector('#fence-options'),fenceReview=root.querySelector('#fence-review'),fenceApply=root.querySelector('#fence-apply');
  let fenceTile=0,fenceExpected=0,fenceDesired=0;
  const fenceFeedback=['No change selected.','Ready to place or rotate.','Ready to lift; segment returns to stock.','This tile is reserved, obstructed, or overlaps your feet.','No free fence segments. Lift one to reuse it.','Fence changed. Close and review again.','This fence would disconnect reachable land.','Invalid fence finish.'];
  function drawFenceReview(){
    for(const button of fenceOptions.querySelectorAll('button'))button.setAttribute('aria-pressed',String(Number(button.dataset.finish)===fenceDesired));
    const result=world.fence_preview(fenceTile,fenceExpected,fenceDesired);
    fenceReview.textContent=fenceFeedback[result];fenceApply.disabled=result!==1&&result!==2;
  }
  fenceButton.addEventListener('click',()=>{
    if(paused||anyModal())return;
    fenceTile=world.fence_target();if(!fenceTile){message.textContent='Face an outdoor grass tile with hands free.';return;}
    const x=(fenceTile-1)%32,z=Math.floor((fenceTile-1)/32);
    fenceExpected=world.fence_style_at(x,z);fenceDesired=fenceExpected;
    clearInput();flush();root.querySelector('#fence-stock').textContent=world.fence_stock()+' / 8 segments available';
    root.querySelector('#fence-target').textContent='Column '+(x+1)+', row '+(z+1)+'.';
    drawFenceReview();fenceDialog.showModal();
  });
  fenceDialog.querySelector('button').addEventListener('click',()=>fenceDialog.close());
  fenceDialog.addEventListener('close',()=>{clearInput();previous=performance.now();if(!paused&&!fenceButton.hidden)fenceButton.focus();});
  fenceOptions.addEventListener('click',event=>{const button=event.target.closest('[data-finish]');if(button&&fenceDialog.open&&!paused){fenceDesired=Number(button.dataset.finish);drawFenceReview();}});
  fenceApply.addEventListener('click',()=>{
    if(paused||!fenceDialog.open||fenceApply.disabled)return;
    const result=world.change_fence(fenceTile,fenceExpected,fenceDesired);
    if(result===1||result===2){
      fenceDialog.close();persist();sceneRevision++;landscapeRevision++;viewportRevision++;
      message.textContent=result===2?'Cedar fence lifted. Segment returned to stock.':'Cedar fence placed.';
    }else{fenceReview.textContent=fenceFeedback[result];fenceApply.disabled=true;}
  });
  buyFence.addEventListener('click',()=>{
    if(paused||anyModal())return;const result=world.buy_fence_kit();
    message.textContent=['','Cedar fence kit purchased. Eight reusable segments.', 'Face the cottage counter.','You already own the fence kit.','You need 100 island coins.'][result];
    if(result===1){balance.textContent=String(world.balance());persist();refreshRod();}
  });
  const roofOptions=root.querySelector('#roof-options'),roofReview=root.querySelector('#roof-review'),roofApply=root.querySelector('#roof-apply');
  let roofExpected=0,roofDesired=0;
  function drawRoofReview(){
    for(const button of roofOptions.querySelectorAll('button'))button.setAttribute('aria-pressed',String(Number(button.dataset.finish)===roofDesired));
    roofApply.disabled=roofExpected===roofDesired;
    roofReview.textContent=ROOF_NAMES[roofExpected]+' → '+ROOF_NAMES[roofDesired]+' · no additional cost';
  }
  roofButton.addEventListener('click',()=>{
    if(paused||anyModal()||world.context_hint()!==6||!world.cottage_expanded())return;
    clearInput();flush();roofExpected=world.roof_finish();roofDesired=roofExpected;
    roofOptions.replaceChildren();
    for(let i=0;i<ROOF_NAMES.length;i++){
      const button=document.createElement('button'),swatch=document.createElement('span');
      button.dataset.finish=String(i);button.className='save';
      swatch.className='roof-swatch';swatch.style.background=roofPalette(i)[0];swatch.setAttribute('aria-hidden','true');
      button.append(swatch,document.createTextNode(ROOF_NAMES[i]));
      button.addEventListener('click',()=>{roofDesired=i;drawRoofReview();});
      roofOptions.append(button);
    }
    drawRoofReview();roofDialog.showModal();
  });
  roofDialog.querySelector('button').addEventListener('click',()=>roofDialog.close());
  roofDialog.addEventListener('close',()=>{clearInput();previous=performance.now();if(!paused&&!roofButton.hidden)roofButton.focus();});
  roofApply.addEventListener('click',()=>{
    if(paused||!roofDialog.open||roofApply.disabled)return;
    const result=world.change_roof_finish(roofExpected,roofDesired);
    if(result===1){
      roofDialog.close();persist();sceneRevision++;landscapeRevision++;viewportRevision++;
      message.textContent=ROOF_NAMES[roofDesired]+' cottage roof applied.';
    }else{roofReview.textContent='Roof selection is no longer available. Close and review again.';roofApply.disabled=true;}
  });
  const cultivarOptions=root.querySelector('#cultivar-options'),cultivarStatus=root.querySelector('#cultivar-status');
  function showCultivar(){
    if(paused||anyModal()||world.context_hint()!==8)return;
    const tile=world.cultivar_target();
    if(!tile)return;
    const x=(tile-1)%32,z=Math.floor((tile-1)/32);
    clearInput();flush();cultivarOptions.replaceChildren();cultivarStatus.textContent='';
    root.querySelector('#cultivar-target').textContent='Garden bed: column '+(x+1)+', row '+(z+1)+'.';
    const mask=world.cultivar_mask();
    for(let i=0;i<CULTIVAR_NAMES.length;i++){
      const button=document.createElement('button'),swatch=document.createElement('span');
      button.className='save';button.disabled=!(mask&(1<<i));swatch.className='cultivar-swatch';swatch.style.background=cultivarColor(i);
      swatch.setAttribute('aria-hidden','true');button.append(swatch,document.createTextNode((button.disabled?'Discover ':'Plant ')+CULTIVAR_NAMES[i]+' dawnbell'));
      button.addEventListener('click',()=>{
        if(paused||!cultivarDialog.open)return;const result=world.plant_cultivar_reviewed(x,z,i);
        if(result===1){cultivarDialog.close();persist();gardenRevision++;viewportRevision++;message.textContent=CULTIVAR_NAMES[i]+' dawnbell planted. Water the new sprout.';}
        else cultivarStatus.textContent=['Face an established garden bed.','','This bed is occupied.','Stow your tool first.','Discover this hybrid first.','Garden target changed. Close and reopen seed selection.'][result];
      });cultivarOptions.append(button);
    }
    cultivarDialog.showModal();
  }
  cultivarButton.addEventListener('click',showCultivar);
  cultivarDialog.querySelector('button').addEventListener('click',()=>cultivarDialog.close());
  cultivarDialog.addEventListener('close',()=>{clearInput();previous=performance.now();if(!paused&&!cultivarButton.hidden)cultivarButton.focus();});
  let marketReview=null;
  const marketCount=root.querySelector('#market-count'),marketStock=root.querySelector('#market-stock'),marketQuote=root.querySelector('#market-quote'),marketTotal=root.querySelector('#market-total'),marketApply=root.querySelector('#market-apply'),marketStatus=root.querySelector('#market-status');
  function marketSelection(){
    const count=Number(marketCount.value),r=marketReview;
    const valid=!!r&&Number.isInteger(count)&&count>=1&&count<=r.limit;
    marketApply.disabled=!valid;
    marketTotal.textContent=valid?(r.mode===1?'Total cost: ':'Total proceeds: ')+String(count*r.price)+' island coins':'Choose a valid quantity.';
    marketApply.textContent=r?.mode===1?'Confirm purchase':r?.mode===2?'Confirm sale':'Confirm trade';
  }
  function drawMarketHistory(){
    const spent=world.market_spent(),earned=world.market_earned();
    root.querySelector('#market-bought').textContent=String(world.market_bought());
    root.querySelector('#market-sold').textContent=String(world.market_sold());
    root.querySelector('#market-spent').textContent=String(spent);
    root.querySelector('#market-earned').textContent=String(earned);
    root.querySelector('#market-net').textContent=String(earned-spent);
  }
  function reviewMarket(){
    drawMarketHistory();
    const packed=world.market_quote(),slot=world.market_review_slot(),limit=world.market_review_limit(),held=world.market_held();
    marketStock.textContent=held+' basket'+(held===1?'':'s')+' in your market crate · '+world.market_spoiled()+' spoiled over time.';
    marketReview=slot?{slot,mode:packed&3,price:packed>>>8,limit,held,balance:world.balance()}:null;
    marketQuote.textContent=marketReview?(marketReview.mode===1?'Buy':'Sell')+' · '+marketReview.price+' island coins per basket · up to '+limit:'Market closed or quote unavailable.';
    marketCount.max=String(Math.max(1,limit));marketCount.disabled=!marketReview||limit===0;
    const old=Number(marketCount.value);marketCount.value=String(Math.max(1,Math.min(limit,Number.isInteger(old)?old:1)));
    marketStatus.textContent=marketReview&&limit===0?(marketReview.mode===1?'No remaining capacity or funds.':'No baskets available to sell.'):'';marketSelection();
  }
  function closeMarket(){marketDialog.close();}
  marketDialog.querySelector('button').addEventListener('click',closeMarket);
  marketDialog.addEventListener('close',()=>{marketReview=null;clearInput();previous=performance.now();if(!paused)marketButton.focus();});
  marketButton.addEventListener('click',()=>{if(paused||anyModal()||world.context_hint()!==6)return;clearInput();flush();marketCount.value='1';reviewMarket();marketDialog.showModal();});
  root.querySelector('#market-review').addEventListener('click',reviewMarket);
  marketCount.addEventListener('input',marketSelection);
  marketApply.addEventListener('click',()=>{
    if(paused||!marketDialog.open||!marketReview||marketApply.disabled)return;
    const r=marketReview,count=Number(marketCount.value);
    const result=world.market_trade(r.slot,r.price,r.held,r.balance,count);
    marketReview=null;marketCount.disabled=true;marketSelection();
    if(result===1){
      balance.textContent=String(world.balance());marketHeld.textContent=String(world.market_held());persist();
      marketStock.textContent=world.market_held()+' baskets in your market crate · '+world.market_spoiled()+' spoiled over time.';drawMarketHistory();
      marketStatus.textContent=(r.mode===1?'Purchased ':'Sold ')+count+' basket'+(count===1?'':'s')+' for '+count*r.price+' island coins. Review again to trade more.';
    }else marketStatus.textContent=result===3?'Quote changed. Review the current quote; nothing was traded.':result===2?'Quantity unavailable. Review the current quote.':'Market no longer available. Review the current quote.';
  });
  let saleMask=0;
  const saleKinds=root.querySelector('#sale-kinds'),confirmSale=root.querySelector('#confirm-sale'),saleTotal=root.querySelector('#sale-total');
  function closeSale(){saleTray.close();clearInput();previous=performance.now();if(!paused)bulkSaleButton.focus();}
  function updateSale(){const quote=world.sale_quote(saleMask);saleTotal.textContent=quote+' island coins';confirmSale.disabled=quote===0;}
  function showSale(){if(paused||anyModal()||world.context_hint()!==6)return;clearInput();saleMask=0;saleKinds.replaceChildren();
    const finds=[['Shells',world.shells()],['Silverfin',world.fish_count()],['Moonstripe',world.moonstripe_count()],['Dawnbells',world.flower_count()],['Sunpears',world.fruit_count()],['Fossils',world.fossil_count()],['Cedarwings',world.insect_count()],['Amber moths',world.moth_count()],['Stones',world.stone_count()],['Wood',world.wood_count()],['Copperwake',world.copperwake_count()]];
    finds.forEach(([name,count],i)=>{const label=document.createElement('label'),input=document.createElement('input');input.type='checkbox';input.disabled=count===0;input.addEventListener('change',()=>{if(input.checked)saleMask|=1<<i;else saleMask&=~(1<<i);updateSale();});label.append(input,document.createTextNode(name+' · '+count));saleKinds.append(label);});
    updateSale();saleTray.showModal();flush();
  }
  saleTray.querySelector('button').addEventListener('click',closeSale);bulkSaleButton.addEventListener('click',showSale);
  confirmSale.addEventListener('click',()=>{if(!saleTray.open||paused)return;const quote=world.sale_quote(saleMask),result=world.sell_bundle(saleMask);
    if(result===1){shells.textContent=String(world.shells());fishCount.textContent=String(world.fish_count()+world.moonstripe_count()+world.copperwake_count());balance.textContent=String(world.balance());persist();refreshRecipe();message.textContent='Sold selected finds! '+quote+' island coins added.';closeSale();}
    else{saleTotal.textContent=['','Sold','Return to the counter.','No selected finds.','Sale rejected; your belongings are unchanged.','Invalid selection.'][result];}
  });
  function closeCollection(){collection.close();clearInput();previous=performance.now();if(!paused)(world.inside()?actionButton:collectionButton).focus();}
  function showCollection(){
    if(paused||anyModal())return;
    clearInput();const mask=world.collection_mask(),grid=root.querySelector('#collection-grid');
    const specimens=[['Coastal silverfin','#journal-art'],['Moonstripe','#moonstripe-art'],['Spiral imprint fossil','#field-fossil-art'],['Cedarwing beetle','#field-insect-art'],['Amber lantern moth','#field-moth-art'],['Copperwake','#copperwake-art']];
    grid.replaceChildren();let count=0;
    for(let i=0;i<specimens.length;i++){const [name,art]=specimens[i],card=document.createElement('article'),title=document.createElement('h3');
      card.className='exhibit-card';if(mask&(1<<i)){count++;const pic=root.querySelector(art).cloneNode(true);pic.removeAttribute('id');pic.removeAttribute('hidden');card.append(pic);title.textContent=name;}else{const empty=document.createElement('div');empty.className='empty-exhibit';empty.textContent='Space for a donation';card.append(empty);title.textContent='Undonated specimen';}
      card.append(title);grid.append(card);
    }
    root.querySelector('#collection-total').textContent=count+' / 6 exhibits donated';collection.showModal();flush();
  }
  collection.querySelector('button').addEventListener('click',closeCollection);
  collectionButton.addEventListener('click',()=>{if(world.context_hint()===6)showCollection();});
  // The maximum is a reviewed shared-engine quantity, not a guess based on free slots.
  for(const section of storageDialog.querySelectorAll('section')){
    const sample=section.querySelector('[data-storage-kind]');if(!sample)continue;
    const name=section.querySelector('h3').textContent;
    for(const direction of [1,0]){
      const button=document.createElement('button');button.type='button';button.dataset.storageKind=sample.dataset.storageKind;
      button.dataset.store=String(direction);button.dataset.storageMax='1';button.dataset.materialName=name;button.dataset.count='0';button.disabled=true;
      section.append(' ',button);
    }
  }
  function drawStorage(){
    const rows=[[1,'shells',world.shells()],[2,'twigs',world.twigs()],[6,'flowers',world.flower_count()],[8,'fruit',world.fruit_count()],[4,'fish',world.fish_count()],[5,'moonstripe',world.moonstripe_count()],[10,'fossils',world.fossil_count()],[12,'insects',world.insect_count()],[13,'moths',world.moth_count()],[16,'stones',world.stone_count()],[18,'wood',world.wood_count()],[20,'copperwake',world.copperwake_count()]];
    let total=0;for(const [kind,name,held] of rows){const stored=world.stored_material(kind);total+=stored;root.querySelector('#storage-'+name).textContent='Pockets: '+held+' · Chest: '+stored;}
    root.querySelector('#storage-capacity').textContent=total+' / '+world.storage_capacity()+' items stored';
    for(const button of storageDialog.querySelectorAll('[data-storage-max]')){
      const count=world.storage_max_transfer(Number(button.dataset.storageKind),Number(button.dataset.store));
      const verb=button.dataset.store==='1'?'Store':'Take';
      button.dataset.count=String(count);button.disabled=count===0;button.textContent=verb+' maximum ('+count+')';
      button.setAttribute('aria-label',verb+' maximum '+button.dataset.materialName+' ('+count+')');
    }
  }
  function showStorage(){if(paused||anyModal())return;clearInput();drawStorage();root.querySelector('#storage-feedback').textContent='';storageDialog.showModal();flush();}
  function closeStorage(){storageDialog.close();clearInput();previous=performance.now();if(!paused)actionButton.focus();}
  storageDialog.querySelector('button').addEventListener('click',closeStorage);
  storageDialog.querySelectorAll('[data-storage-kind]').forEach(button=>button.addEventListener('click',()=>{
    if(!storageDialog.open||paused)return;
    const kind=Number(button.dataset.storageKind),count=Number(button.dataset.count),deposit=Number(button.dataset.store);
    if(button.dataset.storageMax&&world.storage_max_transfer(kind,deposit)!==count){
      drawStorage();root.querySelector('#storage-feedback').textContent='Storage changed. Review the new maximum.';return;
    }
    const result=world.storage_transfer(kind,count,deposit);
    root.querySelector('#storage-feedback').textContent=['','Material moved.','Face the chest.','Choose a valid amount.','Not enough materials in the source.','Chest is full.','Pockets are full.'][result];
    if(result===1){shells.textContent=String(world.shells());twigs.textContent=String(world.twigs());fishCount.textContent=String(world.fish_count()+world.moonstripe_count()+world.copperwake_count());drawStorage();persist();refreshRecipe();}}));
  const careDate=root.querySelector('#care-date'),careTasks=root.querySelector('#care-tasks'),careTotal=root.querySelector('#care-total'),careClaim=root.querySelector('#care-claim'),careFeedback=root.querySelector('#care-feedback');
  let reviewedCareDay=0;
  function drawCareBoard(){
    const board=decodeCareWord(world.care_word()),day=world.gameplay_day();
    reviewedCareDay=day;careTasks.replaceChildren();careFeedback.textContent='';
    careTotal.textContent=world.care_rewards()+' daily reward'+(world.care_rewards()===1?'':'s')+' earned';
    if(!board){careDate.textContent='The next board arrives on the next island day at 5 AM.';careClaim.textContent='Claim 40 island coins';careClaim.disabled=true;return;}
    const d=String(day);careDate.textContent='Island day '+d.slice(0,-4)+'-'+d.slice(-4,-2)+'-'+d.slice(-2)+' · resets at 5 AM';
    for(const [name,value,target] of [['Collect two shells',board.shells,2],['Say hello to Alder Finch',board.greeted,1],[CARE_TASKS[board.kind],board.activity,1]]){
      const row=document.createElement('li'),label=document.createElement('span'),status=document.createElement('strong');
      label.textContent=name;status.textContent=value+' / '+target;row.append(label,status);careTasks.append(row);
    }
    careClaim.textContent=board.claimed?'Reward claimed':'Claim 40 island coins';careClaim.disabled=!board.complete||!!board.claimed;
  }
  onCareDayChange=()=>{if(journal.open)drawCareBoard();};
  const careShortcut=root.querySelector('#care-shortcut');let lastCareWord=-1;
  onCareProgress=()=>{
    const word=world.care_word();
    if(word!==lastCareWord){lastCareWord=word;careShortcut.textContent=careBadge(word);}
  };
  onCareProgress();
  careShortcut.addEventListener('click',()=>{if(!anyModal()&&!paused)showJournal();});
  careClaim.addEventListener('click',()=>{
    if(paused||!journal.open||careClaim.disabled)return;
    const result=world.claim_care_reward(reviewedCareDay);drawCareBoard();
    if(result===1){balance.textContent=String(world.balance());persist();drawIslandReview();drawMilestones();careFeedback.textContent='Thank you for caring for your island! 40 coins earned.';}
    else careFeedback.textContent='The daily board changed. Review today’s goals.';
  });
  let lastWildlifeMask=-1;
  function drawWildlifeGuide(force=false){
    const mask=world.wildlife_window_mask();if(!force&&mask===lastWildlifeMask)return;lastWildlifeMask=mask;
    const list=root.querySelector('#wildlife-windows');list.replaceChildren();
    for(const row of guideRows(world)){
      const li=document.createElement('li');li.dataset.active=String(row.active);li.dataset.specimen=String(row.index);
      const title=document.createElement('strong');title.textContent=row.name+' · '+(row.active?'Window open':'Outside window');
      const detail=document.createElement('span');detail.textContent=row.window;
      li.append(title,detail);list.append(li);
    }
  }
  onWildlifeClock=()=>{if(journal.open)drawWildlifeGuide();};
  const catchShortcut=root.querySelector('#catch-day-shortcut'),catchClaim=root.querySelector('#catch-day-claim'),catchFeedback=root.querySelector('#catch-day-feedback');
  let catchKey='',catchBadge='',reviewedCatchDay=0;
  function drawCatchDay(force=false){
    const [day,onPier,caught,claimed,pennants,completed]=Array.from({length:6},(_,i)=>world.catch_day_review_word(i));
    const badge=day?'Northlight Catch Day · '+(claimed?'Claimed':caught+'/3'):'Northlight Catch Day · Third Sunday';
    if(badge!==catchBadge){catchBadge=badge;catchShortcut.textContent=badge;}
    if(!force&&!journal.open)return;
    const key=[day,onPier,caught,claimed,pennants,completed].join(':');
    if(!force&&catchKey===key)return;catchKey=key;reviewedCatchDay=day;
    root.querySelector('#catch-day-status').textContent=!world.north_pier()?'Build Northlight pier at the cottage counter to participate.':!day?'Closed. Return on the third Sunday.':claimed?'Your reward is claimed.':!onPier?'Walk onto Northlight pier to participate.':'Catch Day is open at the pier!';
    root.querySelector('#catch-day-progress').textContent=caught+' / 3 fish landed';
    const list=root.querySelector('#catch-day-pennants');list.replaceChildren();
    for(const [i,name] of ['Winter pennant','Spring pennant','Summer pennant','Autumn pennant'].entries()){
      const row=document.createElement('li');row.dataset.pennant=String(i);
      const title=document.createElement('span');title.textContent=name;
      const state=document.createElement('strong');state.textContent=pennants&(1<<i)?'Collected':'Not yet earned';
      row.append(title,state);list.append(row);
    }
    root.querySelector('#catch-day-completed').textContent=completed+' completed catch days';
    catchClaim.disabled=!day||!onPier||caught!==3||!!claimed;
  }
  onCatchClock=()=>drawCatchDay();drawCatchDay();
  catchShortcut.addEventListener('click',()=>{if(!anyModal()&&!paused){showJournal();root.querySelector('#catch-day-title').scrollIntoView({block:'nearest'});}});
  catchClaim.addEventListener('click',()=>{
    if(paused||!journal.open||catchClaim.disabled)return;
    const code=world.catch_day_claim(reviewedCatchDay);
    if(code===1){persist();balance.textContent=String(world.balance());catchFeedback.textContent='120 island coins and a seasonal pennant earned!';drawMilestones();drawIslandReview();}
    else catchFeedback.textContent='Review today’s Catch Day requirements again.';
    drawCatchDay(true);
  });
  const trailShortcut=root.querySelector('#trail-shortcut'),trailStamp=root.querySelector('#trail-stamp'),trailFeedback=root.querySelector('#trail-feedback');
  const stations=trailStations(world);let trailKey='',trailBadge='',reviewedTrail={day:0,station:0};
  function drawTrail(force=false){
    const review=trailReview(world),badge=trailStatus(review);
    if(badge!==trailBadge){trailBadge=badge;trailShortcut.textContent=badge;}
    if(!force&&!journal.open)return;
    const key=JSON.stringify(review);if(!force&&key===trailKey)return;trailKey=key;reviewedTrail=review;
    root.querySelector('#trail-status').textContent=!review.day?'Closed. Come back on Saturday.':review.visits===15?'All four shores stamped!':review.station?'You are at '+stations[review.station-1].name+'.':'Walk to a shore station, then open your journal.';
    const list=root.querySelector('#trail-stations');list.replaceChildren();
    for(const row of stations){
      const li=document.createElement('li');const label=document.createElement('span');label.textContent=row.name+' · Column '+(row.x+1)+', row '+(row.z+1);
      const state=document.createElement('strong');state.textContent=review.visits&(1<<(row.code-1))?'Stamped':'Not stamped';li.dataset.station=String(row.code);li.append(label,state);list.append(li);
    }
    const badges=root.querySelector('#trail-keepsakes');badges.replaceChildren();
    for(const [i,name] of KEEPSAKES.entries()){
      const li=document.createElement('li');li.dataset.keepsake=String(i);
      const title=document.createElement('span');title.textContent=name;
      const state=document.createElement('strong');state.textContent=review.badges&(1<<i)?'Collected':'Not yet earned';li.append(title,state);badges.append(li);
    }
    root.querySelector('#trail-completed').textContent=review.completed+' completed trails';
    trailStamp.disabled=!review.day||!review.station||!!(review.visits&(1<<(review.station-1)));
  }
  onTrailClock=()=>drawTrail();
  drawTrail();
  trailShortcut.addEventListener('click',()=>{if(!anyModal()&&!paused){showJournal();root.querySelector('#trail-title').scrollIntoView({block:'nearest'});}});
  trailStamp.addEventListener('click',()=>{
    if(paused||!journal.open||trailStamp.disabled)return;
    const result=world.trail_stamp(reviewedTrail.day,reviewedTrail.station);
    if(result===1||result===2){persist();drawIslandReview();drawTrail(true);if(result===2)drawMilestones();trailFeedback.textContent=result===2?'Trail complete! Seasonal keepsake recorded.':'Shore stamped.';}
    else{drawTrail(true);trailFeedback.textContent='Trail or station changed. Review again.';}
  });
  function drawIslandReview(){
    const review=readIslandReview(world);
    root.querySelector('#island-review-summary').textContent=review.rating+' / 5 stars · '+review.total+' / 100 points';
    const list=root.querySelector('#island-review-measures');list.replaceChildren();
    for(const measure of review.measures){
      const row=document.createElement('li'),name=document.createElement('strong'),points=document.createElement('span'),meter=document.createElement('meter'),tip=document.createElement('p');
      name.textContent=measure.name;points.textContent=measure.score+' / 20';
      meter.min=0;meter.max=20;meter.value=measure.score;meter.setAttribute('aria-label',measure.name+' points');
      tip.textContent=measure.score===20?'Flourishing!':measure.suggestion;
      row.append(name,points,meter,tip);list.append(row);
    }
  }
  function showJournal(){
    if(paused||appearanceDialog.open||mailDialog.open||pockets.open||backup.open||conversation.open||collection.open||saleTray.open||atlas.open||storageDialog.open||photoDialog.open)return;
    if(journal.open){journal.close();return;}
    clearInput();drawIslandReview();drawCatchDay(true);catchFeedback.textContent="";drawTrail(true);trailFeedback.textContent="";drawWildlifeGuide(true);const caught=world.fish_caught(),moon=world.moonstripe_caught(),copper=world.copperwake_caught();
    root.querySelector('#journal-total').textContent=(Number(!!caught)+Number(!!moon)+Number(!!copper))+' / 3 species discovered';
    root.querySelector('#journal-name').textContent=caught?'Coastal silverfin':'Unidentified coastal fish';
    root.querySelector('#journal-description').textContent=caught?'A small, quick fish with silver-blue scales. Found in the waters around Driftwillow.':'Try a twig rod at the sandy shoreline after you build one.';
    root.querySelector('#journal-count').textContent=caught?'Caught: '+caught+' · In pockets: '+world.fish_count():'Not yet discovered';
    root.querySelector('#journal-art').toggleAttribute('hidden',!caught);
    root.querySelector('#moonstripe-name').textContent=moon?'Moonstripe':'Unidentified evening fish';
    root.querySelector('#moonstripe-description').textContent=moon?'A violet coastal swimmer with pale bands. It visits the shore from dusk until dawn.':'Try fishing between 18:00 and 05:00.';
    root.querySelector('#moonstripe-count').textContent=moon?'Caught: '+moon+' · In pockets: '+world.moonstripe_count():'Not yet discovered';
    root.querySelector('#moonstripe-art').toggleAttribute('hidden',!moon);
    root.querySelector('#copperwake-name').textContent=copper?'Copperwake':'Unidentified summer fish';
    root.querySelector('#copperwake-description').textContent=copper?'A copper-colored swimmer with pale golden speckles. It visits the shore during summer dawn.':'Try fishing from 05:00 to 08:00 in June, July, or August.';
    root.querySelector('#copperwake-count').textContent=copper?'Caught: '+copper+' · In pockets: '+world.copperwake_count():'Not yet discovered';
    root.querySelector('#copperwake-art').toggleAttribute('hidden',!copper);
    root.querySelector('#copperwake-exhibit').textContent=world.fish_donated(20)?'Island collection: on display':'Island collection: not donated';
    const finds=[
      ['shell',world.shells_gathered(),world.shells(),'Coastal fan shell','Search the sandy shore.','A ridged shell washed ashore by the island tide.'],
      ['flower',world.flowers_gathered(),world.flower_count(),'Dawnbell','Plant and water a garden bed, then harvest after the next island day.','A soft coral bloom tended in the cottage garden.'],
      ['fruit',world.fruit_gathered(),world.fruit_count(),'Sunpear','Shake a tree with ripe golden fruit and collect the drop.','A golden fruit that regrows three island days after shaking.'],
      ['fossil',world.fossils_gathered(),world.fossil_count(),'Spiral imprint fossil','Look for a dark ground mark and excavate with a shovel.','A curled imprint in coastal stone. Donate one to the island collection.'],
      ['insect',world.insects_caught(),world.insect_count(),'Cedarwing beetle','Walk slowly near a teal beetle on a coastal tree, then use a net.','A year-round tree beetle with a golden wing-case seam.'],
      ['moth',world.moths_caught(),world.moth_count(),'Amber lantern moth','Look for amber wings on tree trunks from April through October.','A warm-season moth with golden wings and ringed markings.'],
    ];
    root.querySelector('#field-total').textContent=finds.filter(f=>f[1]>0).length+' / 6 kinds discovered';
    for(const [id,count,held,name,hint,description]of finds){
      const prefix='#field-'+id;
      root.querySelector(prefix+'-name').textContent=count?name:'Unknown island find';
      root.querySelector(prefix+'-description').textContent=count?description:hint;
      root.querySelector(prefix+'-count').textContent=count?'Collected: '+count+' · In pockets: '+held:'Not yet discovered';
      root.querySelector(prefix+'-art').toggleAttribute('hidden',!count);
    }
    root.querySelector('#fossil-exhibit').textContent=world.fossil_donated()?'Island collection: on display':'Island collection: not donated';
    root.querySelector('#insect-exhibit').textContent=world.insect_donated()?'Island collection: on display':'Island collection: not donated';
    root.querySelector('#moth-exhibit').textContent=world.moth_donated()?'Island collection: on display':'Island collection: not donated';
    root.querySelector('#silverfin-exhibit').textContent=world.fish_donated(4)?'Island collection: on display':'Island collection: not donated';
    root.querySelector('#moonstripe-exhibit').textContent=world.fish_donated(5)?'Island collection: on display':'Island collection: not donated';
    const cultivarEntries=cultivarCollection(world.cultivar_mask());
    const cultivarList=root.querySelector('#cultivar-journal-list');cultivarList.replaceChildren();
    root.querySelector('#cultivar-journal-total').textContent=cultivarEntries.filter(entry=>entry.unlocked).length+' / 4 strains available';
    for(const entry of cultivarEntries){
      const row=document.createElement('li'),swatch=document.createElement('span'),name=document.createElement('span'),status=document.createElement('strong');
      row.dataset.locked=String(!entry.unlocked);swatch.className='cultivar-swatch';swatch.style.background=entry.color;swatch.setAttribute('aria-hidden','true');
      name.textContent=entry.name+' dawnbell';status.textContent=entry.primary?'Starter seeds':entry.unlocked?'Discovered · seeds available':'Not yet discovered';
      row.append(swatch,name,status);cultivarList.append(row);
    }
    drawCareBoard();drawMilestones();drawFriendshipMementos();
    journal.showModal();flush();
  }
  function drawMilestones(){
    const milestones=['Shorecomber · Gather shells','Patient angler · Catch fish','Garden keeper · Harvest flowers','Orchard steward · Plant trees','Community collector · Donate specimens','Room to grow · Expand cottage','Good neighbor · Meet both residents','Stone seeker · Gather stones','Timber tender · Gather wood','Helping hand · Finish Mira’s errands','Daily care · Complete three boards','Tideglass seasons · Earn two seasonal keepsakes','Northlight catch · Finish Catch Day','Pier builder · Build Northlight pier','Fish variety · Discover all three fish'],milestoneList=root.querySelector('#milestone-list'),mask=world.milestone_mask();
    milestoneList.replaceChildren();let achieved=0;
    milestones.forEach((title,id)=>{const goal=world.milestone_target(id),count=world.milestone_progress(id),earned=!!(mask&(1<<id));if(earned)achieved++;
      const row=document.createElement('li'),label=document.createElement('span'),status=document.createElement('strong'),bar=document.createElement('progress');label.textContent=title;status.textContent=earned?(world.milestone_claims()&(1<<id)?'Claimed':'Complete'):Math.min(count,goal)+' / '+goal;bar.max=goal;bar.value=Math.min(count,goal);bar.setAttribute('aria-label',title+' progress');row.append(label,status,bar);if(earned&&!(world.milestone_claims()&(1<<id))){const claim=document.createElement('button');claim.textContent='Claim stamp';claim.setAttribute('aria-label','Claim stamp for '+title);claim.addEventListener('click',()=>{if(!journal.open||paused)return;if(world.claim_milestone(id)===1){persist();drawMilestones();root.querySelector('#island-stamps').focus();}});row.append(claim);}milestoneList.append(row);});
    root.querySelector('#milestone-total').textContent=achieved+' / '+milestones.length+' milestones achieved';
    const stamps=root.querySelector('#island-stamps');stamps.textContent=world.island_stamps()+' island stamp'+(world.island_stamps()===1?'':'s');stamps.tabIndex=-1;
  }
  journalButton.addEventListener('click',showJournal);
  journal.querySelector('button').addEventListener('click',()=>journal.close());
  journal.addEventListener('close',()=>{clearInput();previous=performance.now();if(!paused)journalButton.focus();});

  const releaseOptions=root.querySelector('#release-options'),releaseStatus=root.querySelector('#release-status'),releaseSilver=root.querySelector('#release-silverfin'),releaseMoon=root.querySelector('#release-moonstripe'),releaseCopper=root.querySelector('#release-copperwake'),releaseMoth=root.querySelector('#release-moth'),releaseInsect=root.querySelector('#release-insect'),releaseInsectOptions=root.querySelector('#release-insect-options'),releaseInsectStatus=root.querySelector('#release-insect-status');
  const plantOptions=root.querySelector('#plant-options'),plantButton=root.querySelector('#plant-sunpear'),replantButton=root.querySelector('#replant-sapling'),flowerPlantButton=root.querySelector('#plant-dawnbell'),plantStatus=root.querySelector('#plant-status');
  const benchOptions=root.querySelector("#bench-options"),benchStatus=root.querySelector("#bench-status");
  // Tool selection goes through the same shared engine commands as physical keyboard input.
  const pocketTools={
    3:['twig rod',1,()=>world.toggle_rod()],
    7:['watering can',2,()=>world.toggle_can()],
    9:['twig shovel',3,()=>world.toggle_shovel()],
    11:['twig net',4,()=>world.toggle_net()],
    17:['stone axe',5,()=>world.toggle_axe()]
  };
  function pocketTool(index){
    if(!pockets.open||paused||world.inside())return;
    const tool=pocketTools[world.pocket_kind(index)];
    if(!tool||!world.pocket_stack(index))return;
    const outcome=tool[2]();
    if(!outcome)return;
    refreshRod();lastFishing=world.fishing_status();viewportRevision++;
    message.textContent=outcome===1?'Equipped '+tool[0]+'.':'Stowed '+tool[0]+'.';
    drawPockets();
    pocketsGrid.querySelector('[data-pocket-tool="'+index+'"]')?.focus();
  }
  const snackOptions=root.querySelector('#snack-options'),snackCharges=root.querySelector('#snack-charges'),snackButton=root.querySelector('#eat-sunpear'),snackFeedback=root.querySelector('#snack-feedback');
  snackButton.addEventListener('click',()=>{
    if(!pockets.open||paused)return;
    const code=world.eat_sunpear(),feedback=['','Enjoyed a sunpear! One landscaping charge earned.','No sunpear in pockets.','You already have three landscaping charges.','The fruit ledger cannot confirm this snack.'][code];
    snackFeedback.textContent=feedback;
    if(code===1){persist();drawPockets();viewportRevision++;message.textContent=feedback;}
  });
  function drawPockets(){
    const charges=world.transplant_charges();snackOptions.hidden=!world.fruit_count()&&!charges;
    snackCharges.textContent=charges+' / 3 landscaping charges · Move a rested adult planted sunpear tree.';
    snackButton.disabled=!world.fruit_count()||charges>=3;
    replantButton.textContent=world.potted_stage()===4?'Replant mature tree':'Replant sapling';
    benchOptions.hidden=world.bench_location()!==1;
    root.querySelector('#lantern-options').hidden=world.lantern_location()!==1;
    pocketsGrid.setAttribute("aria-label",world.pocket_slots()===30?"Thirty pocket slots":"Twenty pocket slots");
    pocketsGrid.replaceChildren();plantOptions.hidden=!(world.fruit_count()||world.potted_stage()||world.flower_count());flowerPlantButton.disabled=!world.flower_count();plantButton.disabled=!world.fruit_count();replantButton.disabled=!world.potted_stage();releaseInsectOptions.hidden=!(world.insect_count()||world.moth_count());releaseInsect.disabled=!world.insect_count();releaseMoth.disabled=!world.moth_count();releaseOptions.hidden=!(world.fish_count()||world.moonstripe_count()||world.copperwake_count());releaseSilver.disabled=!world.fish_count();releaseMoon.disabled=!world.moonstripe_count();releaseCopper.disabled=!world.copperwake_count();
    let used=0;
    for(let i=0;i<world.pocket_slots();i++){
      const count=world.pocket_stack(i),kind=world.pocket_kind(i),slot=document.createElement('li');
      const label=kind===20?'copperwake':kind===19?'coastal lantern':kind===18?'wood':kind===17?'stone axe':kind===16?'stone':kind===15?'cedar bench':kind===14?(world.potted_stage()===4?'potted mature tree':'potted sapling'):kind===13?'amber moth':kind===12?'cedarwing':kind===11?'twig net':kind===10?'fossil':kind===9?'twig shovel':kind===8?'sunpear':kind===7?'watering can':kind===6?'dawnbell':kind===5?'moonstripe':kind===4?'silverfin':kind===3?'twig rod':kind===2?'twig':'shell';
      slot.className='pocket-slot';
      slot.textContent=count?(kind===20?'✧ ':kind===18?'▥ ':kind===17?'⚒ ':kind===16?'◆ ':kind===15?'▰ ':kind===14?'♧ ':kind===13?'✦ ':kind===12?'✣ ':kind===11?'○ ':kind===10?'◎ ':kind===9?'♠ ':kind===8?'◉ ':kind===7?'♧ ':kind===6?'✿ ':kind===5?'☾ ':kind===4?'≋ ':kind===3?'⌇ ':kind===2?'⌁ ':'◒ ')+count:'·';
      slot.setAttribute('aria-label',count?('Slot '+(i+1)+': '+count+(' '+label+(count===1?'':'s'))):'Slot '+(i+1)+': empty');
      if(count){slot.classList.add('occupied');used++;}
      const tool=count?pocketTools[kind]:null;
      if(tool&&!world.inside()){
        const button=document.createElement('button'),equipped=world.active_tool()===tool[1];
        button.type='button';button.className='pocket-tool';button.dataset.pocketTool=String(i);
        button.textContent=equipped?'Stow':'Equip';button.setAttribute('aria-label',(equipped?'Stow ':'Equip ')+tool[0]+' from pockets');
        button.setAttribute('aria-pressed',String(equipped));button.addEventListener('click',()=>pocketTool(i));slot.append(button);
      }
      pocketsGrid.append(slot);
    }
    root.querySelector('#pocket-total').textContent=used+' / '+world.pocket_slots()+' slots · '+world.shells()+(world.shells()===1?' shell':' shells')+(world.twigs()?' · '+world.twigs()+(world.twigs()===1?' twig':' twigs'):'')+(world.has_rod()?' · Twig rod':'')+(world.has_can()?' · Watering can':'')+(world.has_shovel()?' · Twig shovel':'')+(world.has_net()?' · Twig net':'')+(world.fish_count()?' · '+world.fish_count()+' silverfin':'')+(world.moonstripe_count()?' · '+world.moonstripe_count()+' moonstripe':'')+(world.copperwake_count()?' · '+world.copperwake_count()+' copperwake':'')+(world.flower_count()?' · '+world.flower_count()+' dawnbell':'')+(world.fruit_count()?' · '+world.fruit_count()+' sunpear':'')+(world.fossil_count()?' · '+world.fossil_count()+' fossil':'')+(world.insect_count()?' · '+world.insect_count()+' cedarwing':'')+(world.moth_count()?' · '+world.moth_count()+' amber moth':'')+(world.potted_stage()?(world.potted_stage()===4?' · Potted mature tree':' · Potted sapling'):'')+(world.bench_location()===1?' · Cedar bench':'')+(world.stone_count()?' · '+world.stone_count()+(world.stone_count()===1?' stone':' stones'):'')+(world.has_axe()?' · Stone axe':'')+(world.wood_count()?' · '+world.wood_count()+' wood':'')+(world.lantern_location()===1?' · Coastal lantern':'');
  }
  root.querySelector('#place-lantern').addEventListener('click',()=>{if(!pockets.open||paused)return;const r=world.place_lantern(),feedback=['','Coastal lantern placed on the island.','Carry a lantern outdoors first.','Face clear grass away from your feet.'][r];if(r===1){drawPockets();persist();sceneRevision++;landscapeRevision++;viewportRevision++;message.textContent=feedback;}root.querySelector('#lantern-status').textContent=feedback;});
  root.querySelector('#place-bench').addEventListener('click',()=>{if(!pockets.open||paused)return;const result=world.place_bench(),feedback=['','Cedar bench placed on the island.','Carry a bench outdoors first.','Face clear grass away from your feet.'][result];if(result===1){drawPockets();persist();sceneRevision++;landscapeRevision++;viewportRevision++;message.textContent=feedback;}benchStatus.textContent=feedback;});
  flowerPlantButton.addEventListener('click',()=>{if(!pockets.open||paused)return;const r=world.plant_flower(),feedback=['','Planted a dawnbell bed! Water it to bloom the next island day.','Face a dug hole outside first.','No dawnbell in pockets.','The custom garden is full.','This tile is reserved or unsuitable.'][r];if(r===1){drawPockets();persist();sceneRevision++;landscapeRevision++;viewportRevision++;plantOptions.hidden=false;message.textContent=feedback;}plantStatus.textContent=feedback;});
  replantButton.addEventListener('click',()=>{if(!pockets.open||paused)return;const adult=world.potted_stage()===4,r=world.replant_sapling(),feedback=['',adult?'Adult tree replanted. Give it three island days to regrow fruit.':'Sapling replanted at its original growth stage.','Face a dug hole outside first.','No potted sapling in pockets.','','This tile needs clearance from trees and reserved features.'][r];if(r===1){drawPockets();persist();sceneRevision++;landscapeRevision++;viewportRevision++;plantOptions.hidden=false;message.textContent=feedback;}plantStatus.textContent=feedback;});
  plantButton.addEventListener('click',()=>{if(!pockets.open||paused)return;const result=world.plant_fruit(),feedback=['','Sunpear planted! It will mature in three island days.','Face a dug hole outside first.','No sunpear in pockets.','The island orchard is full.','This tile needs clearance from trees and reserved features.'][result];if(result===1){drawPockets();persist();sceneRevision++;landscapeRevision++;viewportRevision++;plantOptions.hidden=false;message.textContent=feedback;}plantStatus.textContent=feedback;});
  function togglePockets(){
    if(paused||appearanceDialog.open||mailDialog.open||journal.open||backup.open||conversation.open||collection.open||saleTray.open||atlas.open||storageDialog.open||photoDialog.open)return;
    if(pockets.open){pockets.close();return;}
    clearInput();releaseStatus.textContent='';releaseInsectStatus.textContent='';plantStatus.textContent='';snackFeedback.textContent='';benchStatus.textContent='';root.querySelector('#lantern-status').textContent='';drawPockets();pockets.showModal();flush();
  }
  releaseMoth.addEventListener('click',()=>{if(!pockets.open||paused)return;const result=world.release_moth(),feedback=['','Released! Your journal is unchanged.','Go outdoors onto grass.','No amber moth in pockets.','The capture ledger is full.'][result];if(result===1){drawPockets();persist();viewportRevision++;message.textContent=feedback;releaseInsectOptions.hidden=false;}releaseInsectStatus.textContent=feedback;});
  releaseInsect.addEventListener('click',()=>{if(!pockets.open||paused)return;const result=world.release_insect(),feedback=['','Released! Your journal is unchanged.','Go outdoors onto grass.','No cedarwing in pockets.','The capture ledger is full.'][result];if(result===1){drawPockets();persist();viewportRevision++;message.textContent=feedback;releaseInsectOptions.hidden=false;}releaseInsectStatus.textContent=feedback;});
  function release(kind){if(!pockets.open||paused)return;const result=world.release_fish(kind);const feedback=['','Released! Your journal is unchanged.','Face the sea from the beach first.','No fish of that species in pockets.','That item cannot be released.'][result];if(result===1){drawPockets();fishCount.textContent=String(world.fish_count()+world.moonstripe_count()+world.copperwake_count());persist();viewportRevision++;message.textContent=feedback;if(releaseOptions.hidden){releaseOptions.hidden=false;releaseSilver.disabled=true;releaseMoon.disabled=true;releaseCopper.disabled=true;}}releaseStatus.textContent=feedback;}
  releaseSilver.addEventListener('click',()=>release(4));releaseMoon.addEventListener('click',()=>release(5));releaseCopper.addEventListener('click',()=>release(20));
  pocketsButton.addEventListener('click',togglePockets);
  pockets.addEventListener('close',()=>{clearInput();previous=performance.now();if(!paused)pocketsButton.focus();});
  pockets.querySelector('button').addEventListener('click',()=>pockets.close());
  const clearInput=()=>{cancelNetAim();if(netStrikeUntil){netStrikeUntil=0;viewportRevision++;}keys.clear();pointers.clear();gate.reset();toolGate.reset();panelGate.reset();lastAction=false;lastCamera=false;lastPickup=false;acc=0;};
  function setPaused(value){
    if(paused===value)return;
    paused=value;if(value&&ringDialog.open)ringDialog.close();if(value&&appearanceDialog.open)appearanceDialog.close();if(value&&mailDialog.open)mailDialog.close();if(value&&pockets.open)pockets.close();if(value&&journal.open)journal.close();if(value&&backup.open)closeBackup();if(value&&conversation.open)closeConversation();if(value&&collection.open)closeCollection();if(value&&saleTray.open)closeSale();if(value&&storageDialog.open)closeStorage();if(value&&rugDialog.open)rugDialog.close();if(value&&tableDialog.open)tableDialog.close();if(value&&seatDialog.open)seatDialog.close();if(value&&marketDialog.open)marketDialog.close();if(value&&cultivarDialog.open)cultivarDialog.close();if(value&&roofDialog.open)roofDialog.close();if(value&&fenceDialog.open)fenceDialog.close();if(value&&atlas.open)atlas.close();if(value&&photoDialog.open)photoDialog.close();clearInput();previous=performance.now();
    pauseScreen.hidden=!paused;pauseButton.textContent=paused?'Resume':'Pause';
    pauseButton.setAttribute('aria-pressed',String(paused));
    if(paused){pauseScreen.querySelector('button').focus();flush();}
    else{if(notesPanel.dataset.collapsed==='true')notesToggle.focus();else pauseButton.focus();root.querySelector('#ready').textContent='Island ready';}
  }
  pauseButton.addEventListener('click',()=>setPaused(!paused));
  pauseScreen.querySelector('button').addEventListener('click',()=>setPaused(false));
  const cameraButton=root.querySelector('#camera'),gpuCanvas=root.querySelector('#world-3d'),gpuButton=root.querySelector('#preview-3d');
  let gpu=null,gpuActive=false,gpuLost=false;
  function stopGpu(text){gpuActive=false;gpuCanvas.hidden=true;gpuButton.setAttribute('aria-pressed','false');gpuButton.textContent='3D preview';if(text)message.textContent=text;viewportRevision++;}
  gpuCanvas.addEventListener('webglcontextlost',event=>{
    event.preventDefault();gpu=null;gpuLost=true;
    stopGpu('3D context lost. Returned to the original island view.');
    gpuButton.disabled=true;gpuButton.textContent='3D recovering…';
  });
  gpuCanvas.addEventListener('webglcontextrestored',()=>{
    gpu=null;gpuLost=false;gpuButton.disabled=!!world.inside();gpuButton.textContent='3D preview';
    message.textContent='3D preview is available again. Select it to retry.';
  });
  gpuButton.addEventListener('click',()=>{if(paused||anyModal()||world.inside()||gpuLost)return;if(gpuActive){stopGpu();return;}try{gpu??=createIslandRenderer(gpuCanvas);if(!gpu){stopGpu('3D preview is unavailable on this browser.');return;}gpuActive=true;gpuButton.setAttribute('aria-pressed','true');gpuButton.textContent='Use original view';viewportRevision++;message.textContent='Experimental low-poly 3D island view.';}catch{stopGpu('3D preview is unavailable on this browser.');}});
  function cycleCamera(){if(world.inside())return;viewIndex=nextView(viewIndex);cameraButton.textContent='View: '+VIEWS[viewIndex].label;cameraButton.setAttribute('aria-label','Change camera view, current '+VIEWS[viewIndex].label);}
  cameraButton.addEventListener('click',cycleCamera);
  function resize(){const box=canvas.getBoundingClientRect(),ratio=Math.min(devicePixelRatio||1,2);width=box.width;height=box.height;canvas.width=Math.round(width*ratio);canvas.height=Math.round(height*ratio);ctx.setTransform(ratio,0,0,ratio,0,0);viewportRevision++;}
  new ResizeObserver(resize).observe(canvas);resize();
  const craftButton=root.querySelector('#craft'),rodButton=root.querySelector('#rod'),sellOptions=root.querySelector('#sell-options'),enterButton=root.querySelector('#enter-cottage'),actionButton=root.querySelector('#action'),sceneLabel=root.querySelector('#scene-label'),arrangeButton=root.querySelector('#arrange-cottage'),recipeStatus=root.querySelector('#recipe-status'),canCraft=root.querySelector('#craft-can'),canRecipe=root.querySelector('#can-recipe-status'),canButton=root.querySelector('#can'),cycleButton=root.querySelector('#cycle-tool'),shovelCraft=root.querySelector('#craft-shovel'),shovelRecipe=root.querySelector('#shovel-recipe-status'),shovelButton=root.querySelector('#shovel'),netCraft=root.querySelector('#craft-net'),netRecipe=root.querySelector('#net-recipe-status'),netButton=root.querySelector('#net'),pathButton=root.querySelector('#path-mode'),buyPathButton=root.querySelector('#buy-path-permit'),pathMaterialButton=root.querySelector('#path-material'),buyBenchButton=root.querySelector('#buy-bench'),buyExpansionButton=root.querySelector('#buy-expansion'),buyDecorButton=root.querySelector('#buy-decor'),inviteMiraButton=root.querySelector('#invite-mira'),decorButton=root.querySelector('#room-decor'),axeCraft=root.querySelector('#craft-axe'),axeRecipe=root.querySelector('#axe-recipe-status'),axeButton=root.querySelector('#axe');
  const lanternCraft=root.querySelector('#craft-lantern'),lanternRecipe=root.querySelector('#lantern-recipe-status');
  function refreshRecipe(){lanternCraft.hidden=craftButton.hidden;lanternRecipe.hidden=craftButton.hidden;if(!craftButton.hidden)lanternRecipe.textContent=['','Lantern recipe: ready · 3 wood + 1 stone','Lantern recipe: already owned','Lantern recipe: '+world.wood_count()+' / 3 wood · '+world.stone_count()+' / 1 stone','Lantern recipe: return to the workbench','Lantern recipe: make room in pockets'][world.lantern_preview()];axeCraft.hidden=craftButton.hidden;axeRecipe.hidden=craftButton.hidden;if(!craftButton.hidden)axeRecipe.textContent=['','Axe recipe: ready · 3 twigs + 2 stones','Axe recipe: already owned','Axe recipe: '+world.twigs()+' / 3 twigs · '+world.stone_count()+' / 2 stones','Axe recipe: return to the workbench','Axe recipe: make room in pockets'][world.axe_preview()];recipeStatus.hidden=craftButton.hidden;canCraft.hidden=craftButton.hidden;canRecipe.hidden=craftButton.hidden;shovelCraft.hidden=craftButton.hidden;shovelRecipe.hidden=craftButton.hidden;netCraft.hidden=craftButton.hidden;netRecipe.hidden=craftButton.hidden;if(!craftButton.hidden){netRecipe.textContent=['','Net recipe: ready · 5 twigs','Net recipe: already owned','Net recipe: '+world.twigs()+' / 5 twigs','Net recipe: return to the workbench','Net recipe: make room in your pockets'][world.net_preview()];shovelRecipe.textContent=['','Shovel recipe: ready · 4 twigs','Shovel recipe: already owned','Shovel recipe: '+world.twigs()+' / 4 twigs','Shovel recipe: return to the workbench','Shovel recipe: make room in your pockets'][world.shovel_preview()];canRecipe.textContent=['','Watering can recipe: ready · 3 twigs','Watering can recipe: already owned','Watering can recipe: '+world.twigs()+' / 3 twigs','Watering can recipe: return to the workbench','Watering can recipe: make room in your pockets'][world.can_preview()];recipeStatus.textContent=['','Rod recipe: ready · 5 twigs','Rod recipe: already owned','Rod recipe: '+world.twigs()+' / 5 twigs','Rod recipe: return to the workbench','Rod recipe: make room in your pockets'][world.rod_preview()];}}
  const outfitButton=root.querySelector("#outfit"),wardrobeButton=root.querySelector("#redeem-wardrobe");
  const rugButton=root.querySelector("#room-rug"),buyRugButton=root.querySelector("#buy-rug"),rugPlaceButton=root.querySelector("#room-rug-place");
  const tablePlace=root.querySelector("#room-table-place"),buyTable=root.querySelector("#buy-side-table"),tableGrid=root.querySelector("#table-grid"),tableStatus=root.querySelector("#table-placement-status"),tableApply=root.querySelector("#table-apply");
  let tableExpected=0,tableCandidate=0;
  function tablePreview(){
    const status=world.side_table_preview(tableExpected,tableCandidate);
    tableApply.disabled=status!==1;
    for(const cell of tableGrid.querySelectorAll('button'))cell.dataset.selected=String(Number(cell.dataset.code)===tableCandidate);
    const n=tableCandidate-2;
    const label=tableCandidate===1?'Side table stowed':'Column '+(n%8+1)+', row '+(Math.floor(n/8)+1);
    tableStatus.textContent=status===1?label:['Arrange an owned table inside your cottage.','',(tableCandidate===1?'Move or stow the window seat first.':'This position blocks access.'),'The table moved. Reopen to review.'][status];
  }
  function openTablePlan(){
    const width=world.room_width(),depth=world.room_depth();
    tableGrid.replaceChildren();tableGrid.style.gridTemplateColumns='repeat('+width+',1fr)';
    for(let z=0;z<depth;z++)for(let x=0;x<width;x++){
      const code=2+x+z*8,cell=document.createElement('button'),valid=world.side_table_preview(tableExpected,code)===1;
      cell.dataset.code=String(code);cell.disabled=!valid;
      cell.setAttribute('aria-label','Column '+(x+1)+', row '+(z+1)+(valid?'':' blocked'));
      cell.textContent=z===depth-1?'D':valid?'·':'×';
      cell.addEventListener('click',()=>{tableCandidate=code;tablePreview();});
      tableGrid.append(cell);
    }
    tablePreview();
  }
  tablePlace.addEventListener('click',()=>{
    if(paused||anyModal()||!world.inside()||!world.side_table())return;
    clearInput();flush();tableExpected=world.side_table();tableCandidate=tableExpected;openTablePlan();tableDialog.showModal();
  });
  tableDialog.querySelector('button').addEventListener('click',()=>tableDialog.close());
  tableDialog.addEventListener('close',()=>{clearInput();previous=performance.now();if(!paused)tablePlace.focus();});
  root.querySelector('#table-stow').addEventListener('click',()=>{tableCandidate=1;tablePreview();});
  tableApply.addEventListener('click',()=>{
    if(paused||!tableDialog.open)return;
    const status=world.change_side_table(tableExpected,tableCandidate);
    if(status===1){viewportRevision++;persist();tableDialog.close();message.textContent=tableCandidate===1?'You stowed your cedar side table.':'Side table arrangement saved.';}
    else tablePreview();
  });
  const seatPlace=root.querySelector('#room-seat-place'),buySeat=root.querySelector('#buy-seat'),seatGrid=root.querySelector('#seat-grid'),seatStatus=root.querySelector('#seat-status'),seatApply=root.querySelector('#seat-apply');
  let seatExpected=0,seatCandidate=1,seatTurned=false;
  function refreshSeatPlan(){
    const width=world.room_width(),depth=world.room_depth(),n=seatCandidate-2,px=n%8,pz=Math.floor(n/8)%8;
    seatGrid.replaceChildren();seatGrid.style.gridTemplateColumns='repeat('+width+',1fr)';
    for(let z=0;z<depth;z++)for(let x=0;x<width;x++){
      const code=2+x+8*z+(seatTurned?64:0),valid=world.window_seat_preview(seatExpected,code)===1,cell=document.createElement('button');
      cell.disabled=!valid;cell.dataset.code=String(code);cell.dataset.selected=String(seatCandidate>1&&((x===px&&z===pz)||(x===px+(seatTurned?0:1)&&z===pz+(seatTurned?1:0))));
      cell.setAttribute('aria-label','Column '+(x+1)+', row '+(z+1)+(valid?'':' blocked'));cell.textContent=z===depth-1?'D':valid?'·':'×';
      cell.addEventListener('click',()=>{seatCandidate=code;refreshSeatPlan();seatGrid.querySelector('[data-code="'+code+'"]')?.focus();});seatGrid.append(cell);
    }
    const status=world.window_seat_preview(seatExpected,seatCandidate);
    seatApply.disabled=status!==1;
    const orientation=seatTurned?'vertical':'horizontal';
    seatStatus.textContent=status===1?(seatCandidate===1?'Window seat stowed · '+orientation:'Column '+(px+1)+', row '+(pz+1)+' · '+orientation):['Stand up to arrange your seat.','',(seatCandidate===1?'Move or stow the side table first.':'This footprint blocks access. Choose another tile.'),'The seat changed. Reopen to review.'][status];
  }
  seatPlace.addEventListener('click',()=>{
    if(paused||anyModal()||!world.inside()||!world.window_seat()||world.room_resting())return;
    clearInput();flush();seatExpected=world.window_seat();seatCandidate=seatExpected;seatTurned=seatCandidate>=66;refreshSeatPlan();seatDialog.showModal();
  });
  seatDialog.querySelector('button').addEventListener('click',()=>seatDialog.close());
  seatDialog.addEventListener('close',()=>{clearInput();previous=performance.now();if(!paused)seatPlace.focus();});
  root.querySelector('#seat-rotate').addEventListener('click',()=>{seatTurned=!seatTurned;if(seatCandidate>=2)seatCandidate=2+(seatCandidate-2)%64+(seatTurned?64:0);refreshSeatPlan();});
  root.querySelector('#seat-stow').addEventListener('click',()=>{seatCandidate=1;refreshSeatPlan();});
  seatApply.addEventListener('click',()=>{
    if(paused||!seatDialog.open)return;const status=world.change_window_seat(seatExpected,seatCandidate);
    if(status===1){viewportRevision++;persist();seatDialog.close();message.textContent=seatCandidate===1?'Window seat stowed.':'Window seat arrangement saved.';}else refreshSeatPlan();
  });
  buySeat.addEventListener('click',()=>{
    if(paused||anyModal())return;const status=world.buy_window_seat();
    message.textContent=['','Window seat purchased! Arrange it inside.','Face the cottage counter.','You already own the window seat.','You need 160 island coins.'][status];
    if(status===1){balance.textContent=String(world.balance());persist();refreshRod();}
  });
  const rugGrid=root.querySelector("#rug-grid"),rugStatus=root.querySelector("#rug-placement-status"),rugApply=root.querySelector("#rug-apply");
  let rugExpected=0,rugCandidate=0;
  function rugPreviewPose(){
    if(rugCandidate===1)return null;
    return rugCandidate===0?centeredRugPose(world.room_width()):decodeRugPose(rugCandidate);
  }
  function refreshRugPlan(){
    const w=world.room_width(),d=world.room_depth(),pose=rugPreviewPose(),status=world.rug_pose_preview(rugExpected,rugCandidate);
    rugGrid.replaceChildren();rugGrid.style.gridTemplateColumns='repeat('+w+',1fr)';
    const [rw,rd]=pose? rugFootprint(pose):[0,0];
    for(let z=0;z<d;z++)for(let x=0;x<w;x++){
      const cell=document.createElement('span');
      cell.dataset.covered=String(!!pose&&x>=pose.x&&x<pose.x+rw&&z>=pose.z&&z<pose.z+rd);
      cell.dataset.door=String(z===d-1);
      cell.dataset.furniture=String(world.room_furniture(x,z)!==0);
      rugGrid.append(cell);
    }
    const detail=pose?('Column '+(pose.x+1)+', row '+(pose.z+1)+' · '+rw+' × '+rd+' · '+(pose.turned?'Rotated':'Straight')):'Rug stowed';
    rugGrid.setAttribute('aria-label',detail+'; final row reserved for the cottage door');
    rugApply.disabled=status!==1;
    rugStatus.textContent=status===1?detail:['Arrange a rug inside your cottage.','','The rug will not fit.','Your arrangement changed. Reopen to review.'][status];
  }
  function moveRug(dx,dz,rotate=false){
    const from=rugPreviewPose()??centeredRugPose(world.room_width());
    const pose=adjustedRugPose(from,world.room_width(),world.room_depth(),dx,dz,rotate);
    rugCandidate=encodeRugPose(pose.x,pose.z,pose.turned);refreshRugPlan();
  }
  rugPlaceButton.addEventListener('click',()=>{
    if(paused||anyModal()||!world.inside()||!world.woven_rug())return;
    clearInput();flush();rugExpected=world.rug_pose();rugCandidate=rugExpected;refreshRugPlan();rugDialog.showModal();
  });
  for(const [id,dx,dz] of [['rug-left',-1,0],['rug-right',1,0],['rug-up',0,-1],['rug-down',0,1]])
    root.querySelector('#'+id).addEventListener('click',()=>moveRug(dx,dz));
  root.querySelector('#rug-rotate').addEventListener('click',()=>moveRug(0,0,true));
  root.querySelector('#rug-center').addEventListener('click',()=>{rugCandidate=0;refreshRugPlan();});
  root.querySelector('#rug-stow').addEventListener('click',()=>{rugCandidate=1;refreshRugPlan();});
  rugDialog.querySelector('button').addEventListener('click',()=>rugDialog.close());
  rugDialog.addEventListener('close',()=>{clearInput();previous=performance.now();if(!paused)rugPlaceButton.focus();});
  rugApply.addEventListener('click',()=>{
    if(!rugDialog.open||paused)return;
    const result=world.change_rug_pose(rugExpected,rugCandidate);
    if(result===1){viewportRevision++;persist();rugDialog.close();message.textContent=rugCandidate===1?'You stowed your woven rug.':'Rug arrangement saved.';}
    else refreshRugPlan();
  });
  function refreshArrangement(){const design=world.woven_rug();rugButton.hidden=!world.inside()||!design;rugPlaceButton.hidden=rugButton.hidden;tablePlace.hidden=!world.inside()||!world.side_table();seatPlace.hidden=!world.inside()||!world.window_seat();rugButton.dataset.design=String(design);rugButton.textContent="Rug: "+rugNames[design];outfitButton.hidden=!world.inside()||!world.wardrobe();outfitButton.textContent="Outfit: "+OUTFIT_NAMES[world.wardrobe()];decorButton.hidden=!world.inside()||!world.room_decor();decorButton.textContent="Wallpaper: "+decorNames[world.room_decor()];arrangeButton.hidden=!world.inside();arrangeButton.textContent=world.cottage_layout()?'Furniture: Framed window':'Furniture: By the walls';}
  outfitButton.addEventListener("click",()=>{if(paused||anyModal())return;const r=world.cycle_outfit();if(r){refreshArrangement();viewportRevision++;persist();message.textContent="Chose the "+OUTFIT_NAMES[r]+" outfit.";}});
  const storageUpgradeButton=root.querySelector("#redeem-storage");
  storageUpgradeButton.addEventListener("click",()=>{
    if(paused||anyModal())return;const result=world.redeem_storage_upgrade();
    message.textContent=["","Home chest expanded to 200 items!","Face the cottage counter.","Your home chest is already expanded.","You need 3 island stamps.","Expand your cottage first."][result];
    if(result===1){persist();refreshRod();}
  });
  const pocketUpgradeButton=root.querySelector("#redeem-pockets");
  pocketUpgradeButton.addEventListener("click",()=>{if(paused||anyModal())return;const r=world.redeem_pocket_upgrade();message.textContent=["","Pockets expanded to thirty slots!","Face the cottage counter.","Your pockets are already expanded.","Earn and claim two unspent island stamps first."][r];if(r===1){persist();refreshRod();}});
  wardrobeButton.addEventListener("click",()=>{if(paused||anyModal())return;const r=world.redeem_wardrobe();message.textContent=["","Redeemed your wardrobe! Change outfits inside your cottage.","Face the cottage counter.","You already own the wardrobe.","Earn and claim one island stamp first."][r];if(r===1){persist();refreshRod();}});
  rugButton.addEventListener('click',()=>{
    if(paused||anyModal())return;
    const expected=Number(rugButton.dataset.design),next=expected%3+1;
    const result=world.change_woven_rug(expected,next);
    if(result===1){refreshArrangement();viewportRevision++;persist();message.textContent='Wove the '+rugNames[next]+' pattern into your rug.';}
    else{message.textContent=['Enter the cottage with an owned rug.','','Choose another pattern.','Rug changed. Review the current pattern.'][result];refreshArrangement();}
  });
  decorButton.addEventListener('click',()=>{if(paused||anyModal())return;const result=world.cycle_room_decor();if(result){refreshArrangement();viewportRevision++;persist();message.textContent='Chose the '+decorNames[result]+' interior palette.';}});
  arrangeButton.addEventListener('click',()=>{if(paused||anyModal())return;const result=world.arrange_cottage(1-world.cottage_layout());if(result===1){refreshArrangement();viewportRevision++;persist();message.textContent='Furniture rearranged.';}else message.textContent='Step clear of the new furniture first.';});
  function syncScene(){
    const inside=!!world.inside();sceneLabel.hidden=!inside;sceneLabel.textContent=world.cottage_expanded()?'Inside your expanded cottage · 8 × 7':'Inside your cottage';canvas.setAttribute('aria-label',inside?'Your cottage interior':'Driftwillow island');
    minimap.hidden=inside||mapButton.getAttribute('aria-pressed')==='false';mapButton.disabled=inside;cameraButton.disabled=inside;gpuButton.disabled=inside||gpuLost;
    craftButton.hidden=true;sellOptions.hidden=true;enterButton.hidden=true;refreshRecipe();
    actionButton.innerHTML=inside?'Use / leave <kbd>E / A</kbd>':'Interact <kbd>E / A</kbd>';
    refreshRod();refreshArrangement();viewportRevision++;clearInput();
  }
  function enterCottage(){if(paused||anyModal())return;if(world.enter_cottage()){syncScene();persist();message.textContent='Welcome home! Walk around, or return to the marked door to leave.';}else{enterButton.hidden=true;message.textContent='Face the cottage with your rod stowed to enter.';}}
  enterButton.addEventListener('click',enterCottage);
  function refreshRod(){ringButton.hidden=!!world.inside();storageUpgradeButton.textContent=world.storage_capacity()===200?"Home chest expansion owned":"Home chest expansion · 3 stamps";buyPier.textContent=world.north_pier()?'Northlight pier built':'Northlight pier · 240';fenceButton.hidden=!world.fence_owned()||!!world.inside();buyFence.textContent=world.fence_owned()?'Cedar fence kit owned':'Cedar fence kit · 100';roofButton.hidden=!world.cottage_expanded();buySeat.textContent=world.window_seat()?"Window seat owned":"Window seat · 160";buyTable.textContent=world.side_table()?"Cedar side table owned":"Cedar side table · 120";buyRugButton.textContent=world.woven_rug()?"Woven rug owned":"Woven rug · 80";pocketUpgradeButton.textContent=world.pocket_upgrade_owned()?"Pocket upgrade owned":"Pocket upgrade · 2 stamps";wardrobeButton.textContent=world.wardrobe()?"Wardrobe owned":"Wardrobe · 1 stamp";axeButton.hidden=!!world.inside()||!world.has_axe();axeButton.textContent=world.axe_equipped()?'Stow stone axe · V':'Equip stone axe · V';axeButton.setAttribute('aria-pressed',String(!!world.axe_equipped()));inviteMiraButton.textContent=world.mira_site()?'Mira lives here':'Invite Mira Sedge';buyDecorButton.textContent=world.room_decor()?'Home decor kit owned':'Home decor kit · 180';buyExpansionButton.textContent=world.cottage_expanded()?'Cottage expanded':'Expand cottage · 500';buyBenchButton.textContent=world.bench_location()?'Cedar bench owned':'Cedar bench · 200';pathMaterialButton.hidden=!world.path_mode();pathMaterialButton.textContent='Material: '+PATH_NAMES[world.path_material()]+' · K';pathButton.hidden=!!world.inside()||!world.path_permit();pathButton.textContent=world.path_mode()?'Finish landscaping · P':'Landscape paths · P';pathButton.setAttribute('aria-pressed',String(!!world.path_mode()));buyPathButton.textContent=world.path_permit()?'Landscape permit owned':'Landscape permit · 300';if(!world.net_aiming()){netAimSource=null;netPointerId=null;}actionButton.dataset.netAiming=String(!!world.net_aiming());cycleButton.hidden=!!world.inside()||(!world.has_rod()&&!world.has_can()&&!world.has_shovel()&&!world.has_net()&&!world.has_axe());cycleButton.textContent=['Hands','Twig rod','Watering can','Twig shovel','Twig net','Stone axe'][world.active_tool()]+' · Next tool (Q)';netButton.hidden=!!world.inside()||!world.has_net();netButton.textContent=world.net_equipped()?'Stow net':'Equip net';netButton.setAttribute('aria-pressed',String(!!world.net_equipped()));shovelButton.hidden=!!world.inside()||!world.has_shovel();shovelButton.textContent=world.shovel_equipped()?'Stow shovel':'Equip shovel';shovelButton.setAttribute('aria-pressed',String(!!world.shovel_equipped()));canButton.hidden=!!world.inside()||!world.has_can();canButton.textContent=world.can_equipped()?'Stow watering can':'Equip watering can';canButton.setAttribute('aria-pressed',String(!!world.can_equipped()));rodButton.hidden=!!world.inside()||!world.has_rod();rodButton.textContent=world.equipped()?'Stow rod':'Equip rod';rodButton.setAttribute('aria-pressed',String(!!world.equipped()));}
  function toggleRod(){if(paused||anyModal()||world.inside())return;const result=world.toggle_rod();refreshRod();message.textContent=['Make a twig rod first.','Rod equipped. Face the sea from the shore.','Rod stowed.'][result];lastFishing=world.fishing_status();viewportRevision++;}
  function toggleCan(){if(paused||anyModal()||world.inside())return;const result=world.toggle_can();refreshRod();lastFishing=world.fishing_status();message.textContent=['Craft a watering can first.','Watering can equipped. Face a garden bed and interact.','Watering can stowed.'][result];viewportRevision++;}
  function toggleShovel(){if(paused||anyModal()||world.inside())return;const result=world.toggle_shovel();refreshRod();lastFishing=world.fishing_status();message.textContent=['Craft a shovel first.','Shovel equipped. Face empty grass to dig, or a hole to fill.','Shovel stowed.'][result];viewportRevision++;}
  shovelButton.addEventListener('click',toggleShovel);
  function togglePath(){if(paused||anyModal()||world.inside())return;const r=world.toggle_path_mode();refreshRod();lastFishing=world.fishing_status();message.textContent=['Buy a landscape permit at the cottage.','Landscape mode. Interact to lay or erase packed-earth paths.','Finished landscaping.'][r];viewportRevision++;}
  function cyclePathMaterial(){if(paused||anyModal())return;if(world.select_path_material(nextPathMaterial(world.path_material()))){refreshRod();viewportRevision++;}}
  pathMaterialButton.addEventListener('click',cyclePathMaterial);pathButton.addEventListener('click',togglePath);buyPathButton.addEventListener('click',()=>{if(paused||anyModal())return;const r=world.buy_path_permit();message.textContent=['','Landscape permit purchased for 300 coins.','Face the cottage counter.','You already own the landscape permit.','You need 300 island coins.'][r];if(r===1){balance.textContent=String(world.balance());persist();refreshRod();}});
  inviteMiraButton.addEventListener('click',()=>{if(paused||anyModal())return;const result=world.invite_mira();message.textContent=['','Mira Sedge has arrived! Find her on the atlas.','Face the cottage counter.','Mira already lives on the island.','Clear an open grass site near the east side.','Expand the cottage before inviting Mira.'][result];if(result===1){persist();refreshRod();landscapeRevision++;sceneRevision++;viewportRevision++;}});
  buyTable.addEventListener('click',()=>{
    if(paused||anyModal())return;
    const status=world.buy_side_table();
    message.textContent=['','Cedar side table purchased! Arrange it in the cottage.','Face the cottage counter.','You already own the side table.','You need 120 island coins.'][status];
    if(status===1){balance.textContent=String(world.balance());persist();refreshRod();}
  });
  buyRugButton.addEventListener('click',()=>{
    if(paused||anyModal())return;
    const result=world.buy_woven_rug();
    message.textContent=['','Woven rug purchased! Choose a pattern inside your cottage.','Face the cottage counter.','You already own the woven rug.','You need 80 island coins.'][result];
    if(result===1){balance.textContent=String(world.balance());persist();refreshRod();}
  });
  buyDecorButton.addEventListener('click',()=>{if(paused||anyModal())return;const result=world.buy_decor();message.textContent=['','Purchased three interior palettes!','Face the cottage counter.','You already own the decor kit.','You need 180 island coins.'][result];if(result===1){balance.textContent=String(world.balance());persist();refreshRod();}});
  buyExpansionButton.addEventListener('click',()=>{if(paused||anyModal())return;const previous=world.side_table(),previousSeat=world.window_seat();const result=world.buy_cottage_expansion();message.textContent=['','Your cottage now has an 8 × 7 interior!','Face the cottage counter.','Your cottage is already expanded.','You need 500 island coins.'][result];if(result===1&&previous>1&&world.side_table()===1)message.textContent+=' Your cedar side table was put away safely; arrange it again inside.';if(result===1&&previousSeat>1&&world.window_seat()===1)message.textContent+=' Your window seat was put away safely; arrange it again inside.';if(result===1){balance.textContent=String(world.balance());persist();refreshRod();}});
  buyPier.addEventListener('click',()=>{
    if(paused||anyModal())return;
    const result=world.build_pier();
    message.textContent=['','Northlight pier built! Walk north past the tidepool to fish from the planks.','Face the cottage counter.','Northlight pier is already built.','You need 240 island coins.'][result];
    if(result===1){ground=groundCache(world);landscapeRevision++;sceneRevision++;viewportRevision++;balance.textContent=String(world.balance());persist();refreshRod();mapUpdate();}
  });
  buyBenchButton.addEventListener('click',()=>{if(paused||anyModal())return;const r=world.buy_bench();message.textContent=['','Cedar bench purchased! Place it from pockets.','Face the cottage counter.','You already own the cedar bench.','You need 200 island coins.','Make room in pockets first.'][r];if(r===1){balance.textContent=String(world.balance());persist();refreshRod();}});
  function toggleAxe(){if(paused||anyModal()||world.inside())return;const r=world.toggle_axe();refreshRod();lastFishing=world.fishing_status();message.textContent=['Craft a stone axe first.','Stone axe equipped. Face a tree and interact.','Stone axe stowed.'][r];viewportRevision++;}
  axeButton.addEventListener('click',toggleAxe);
  function toggleNet(){if(paused||anyModal()||world.inside())return;const result=world.toggle_net();refreshRod();lastFishing=world.fishing_status();message.textContent=['Craft a net first.','Net equipped. Hold Interact to creep; release to swing.','Net stowed.'][result];viewportRevision++;}
  netButton.addEventListener('click',toggleNet);
  let ringExpected=0;
  function drawRing(){
    ringExpected=world.tool_choice_state();const mask=world.tool_choice_mask();
    for(const button of ringOptions){
      const id=Number(button.dataset.toolChoice);
      button.disabled=!(mask&(1<<id));
      button.setAttribute('aria-pressed',String(ringExpected===id));
    }
  }
  function showRing(){
    if(paused||anyModal()||world.inside())return;
    clearInput();flush();drawRing();ringFeedback.textContent='';ringDialog.showModal();
    (ringOptions.find(b=>b.getAttribute('aria-pressed')==='true')||ringOptions[0]).focus();
  }
  ringButton.addEventListener('click',showRing);
  ringDialog.querySelector('button').addEventListener('click',()=>ringDialog.close());
  ringDialog.addEventListener('close',()=>{clearInput();previous=performance.now();if(!paused&&!ringButton.hidden)ringButton.focus();});
  for(const button of ringOptions)button.addEventListener('click',()=>{
    if(!ringDialog.open||paused)return;
    const choice=Number(button.dataset.toolChoice),result=world.choose_tool(ringExpected,choice);
    if(result===1||result===2){
      refreshRod();lastFishing=world.fishing_status();viewportRevision++;
      message.textContent=['Tools stowed.','Twig rod equipped.','Watering can equipped.','Twig shovel equipped.','Twig net equipped.','Stone axe equipped.'][choice];
      ringDialog.close();
    }else{drawRing();ringFeedback.textContent=result===4?'Your tool selection changed. Review again.':result===3?'Craft this tool first.':'Choose a tool outdoors.';}
  });
  function cycleTool(direction){if(paused||anyModal()||world.inside())return;const result=world.cycle_tool(direction);refreshRod();lastFishing=world.fishing_status();message.textContent=['Tools stowed.','Twig rod equipped.','Watering can equipped.','Twig shovel equipped.','Twig net equipped.','Stone axe equipped.'][result];viewportRevision++;}
  cycleButton.addEventListener('click',()=>cycleTool(1));
  canButton.addEventListener('click',toggleCan);
  rodButton.addEventListener('click',toggleRod);refreshRod();if(world.inside()){syncScene();message.textContent='Welcome back to your cottage.';}
  function fish(){const result=world.fish_action();message.textContent=['Equip a rod first.','Stand on the beach or pier and face open water.','Cast out. Watch for a bite.','Too early! Try another cast.','You caught a coastal silverfin!','Your pockets are full. The fish was released.','You caught a moonstripe!','You caught a copperwake!'][result];fishCount.textContent=String(world.fish_count()+world.moonstripe_count()+world.copperwake_count());if(result>=4)persist();lastFishing=world.fishing_status();viewportRevision++;}

  function netFeedback(result){if(!matchMedia('(prefers-reduced-motion: reduce)').matches)netStrikeUntil=performance.now()+170;message.textContent=['Equip a net first.','Caught a cedarwing beetle!','No beetle in reach.','Pockets are full; the insect is safe.','Caught an amber lantern moth!'][result];if(result===1||result===4){persist();sceneRevision++;}viewportRevision++;}
  function beginNetAim(source){if(paused||anyModal()||netAimSource!==null)return;if(world.begin_net_aim()){netAimSource=source;refreshRod();message.textContent='Net raised. Move slowly, then release to swing.';viewportRevision++;}}
  function releaseNetAim(source){if(netAimSource!==source)return;netAimSource=null;const result=world.release_net_aim();refreshRod();if(result)netFeedback(result);}
  function cancelNetAim(){if(netAimSource!==null){netAimSource=null;netPointerId=null;world.cancel_net_aim();viewportRevision++;if(actionButton)actionButton.dataset.netAiming='false';}}
  function interact(){if(paused||anyModal())return;if(world.inside()){if(world.leave_cottage()){syncScene();persist();message.textContent='Back outside your cottage.';}else {const result=world.use_furniture();if(result===5){showCollection();return;}if(result===6){showStorage();return;}message.textContent=['','You settle into a quiet rest. Move or interact to stand.','You get back up.','You read a few pages about coastal plants.','Walk to the marked door to leave.'][result]||'Walk to the marked door to leave.';viewportRevision++;}return;}if(world.path_mode()){const r=world.path_action();message.textContent=['Enable landscape mode first.','Laid a packed-earth path.','Restored grass.','Face clear grass without a hole or obstacle.','Replaced path material.'][r];if(r===1||r===2||r===4){sceneRevision++;landscapeRevision++;viewportRevision++;persist();}return;}if(world.axe_equipped()){const r=world.wood_action();message.textContent=['Wait for the island day.','A piece of wood fell! Use Pick up.','Pick up the wood first.','This tree has no more wood today.','Face a mature tree.'][r];if(r===1){persist();viewportRevision++;sceneRevision++;}return;}if(world.net_equipped()){if(netAimSource===null){world.begin_net_aim();netFeedback(world.release_net_aim());}return;}if(world.shovel_equipped()){const result=world.dig_action();message.textContent=['Equip a shovel on an island day.','Dug a hole. Interact again to fill it.','Filled the hole.','Face empty grass, clear of your feet.','You excavated a fossil!','Pockets are full; the buried find is safe.','Lifted the young sunpear tree into pockets.','Make a free slot or replant the sapling you already carry.','Removed the empty flower bed.','Harvest the living flower before removing its bed.','A loose stone fell from the rock! Use Pick up.','Pick up the loose stone before striking again.','This rock is exhausted until the next island day.','Lifted the adult sunpear tree. One landscaping charge used.','Enjoy a sunpear snack before moving an adult planted tree.','Let this tree rest: collect any drops and wait for regrowth.'][result];if(result===1||result===2||result===4||result===6||result===8||result===10||result===13){if(result===6||result===8||result===13)landscapeRevision++;persist();viewportRevision++;sceneRevision++;}return;}if(world.can_equipped()){const n=world.water_zone();message.textContent=n?'Watered '+n+(n===1?' garden bed.':' garden beds.'):'Face a garden bed with unwatered sprouts.';if(n){persist();viewportRevision++;sceneRevision++;}return;}if(world.equipped()){fish();return;}if(world.stand_bench()){message.textContent="You get back up.";viewportRevision++;return;}const switched=world.toggle_lantern();if(switched){message.textContent=switched===1?'The coastal lantern glows warmly.':'You switched off the coastal lantern.';persist();viewportRevision++;return;}if(world.rotate_bench()){message.textContent='Cedar bench now faces '+benchFacing(world.bench_orientation())+'.';persist();viewportRevision++;sceneRevision++;landscapeRevision++;return;}if(world.kick_hole()){message.textContent='Kicked soil back into the hole.';persist();viewportRevision++;sceneRevision++;return;}const result=world.interact();if(result===8){message.textContent='A young sunpear tree. It will mature after three forward island days.';return;}if(result===4&&!enterButton.hidden){enterCottage();return;}if(result===6){talk();return;}if(result===2){const shaken=world.shake_tree();message.textContent=['Face a tree.','A branch dropped! Use Pick up.','A branch is lying at the base.','You already gathered a branch from this tree today.','Stow your rod and wait for the island clock.','A sunpear dropped! Use Pick up.','A sunpear lies at the base.'][shaken];if(shaken===1||shaken===5){persist();viewportRevision++;sceneRevision++;}return;}if(result===7){const action=world.tend_garden();message.textContent=['Face a garden bed.','A little dawnbell seed is planted. Interact again to water.','Watered! Come back after the next 05:00 island day begins.','Already watered today.','Your dawnbell is in bloom! Use Pick up to harvest.','Stow your rod and wait for the island clock.'][action];if(action===1||action===2){persist();viewportRevision++;sceneRevision++;}return;}craftButton.hidden=result!==4;sellOptions.hidden=result!==4;enterButton.hidden=result!==4;refreshRecipe();if(result===4)collapseNotes(false);message.textContent=['Nothing close enough yet.','A shell! Use Pick up to collect it.','A sturdy coastal tree.','A smooth weathered stone.','Your cottage. Craft, sell a find, or interact again to enter.','A fallen twig. Pick it up for later.'][result];}
  function pickup(){if(paused||anyModal()||world.inside())return;const result=world.pickup();message.textContent=result===1?'A pretty shell! You tucked it safely away.':result===2?'Your pockets are full.':result===3?'A fallen twig! You tucked it away.':result===4?'You picked a dawnbell!':result===5?'You picked a sunpear!':result===6?'Cedar bench returned to pockets.':result===7?'You picked up a stone!':result===8?'You picked up a piece of wood!':result===9?'Coastal lantern returned to pockets.':'There is nothing loose within reach.';shells.textContent=String(world.shells());twigs.textContent=String(world.twigs());fishCount.textContent=String(world.fish_count()+world.moonstripe_count()+world.copperwake_count());if(result===1||result===3||result===4||result===5||result===6||result===7||result===8||result===9){if(result===6||result===9)landscapeRevision++;persist();viewportRevision++;sceneRevision++;}}
  addEventListener('keydown',e=>{
    const key=e.key.toLowerCase();
    if(key==='escape'&&!e.repeat){e.preventDefault();if(ringDialog.open)ringDialog.close();else if(appearanceDialog.open)appearanceDialog.close();else if(mailDialog.open)mailDialog.close();else if(pockets.open)pockets.close();else if(journal.open)journal.close();else if(backup.open)closeBackup();else if(conversation.open)closeConversation();else if(collection.open)closeCollection();else if(saleTray.open)closeSale();else if(atlas.open)atlas.close();else if(storageDialog.open)closeStorage();else if(rugDialog.open)rugDialog.close();else if(tableDialog.open)tableDialog.close();else if(seatDialog.open)seatDialog.close();else if(marketDialog.open)marketDialog.close();else if(cultivarDialog.open)cultivarDialog.close();else if(roofDialog.open)roofDialog.close();else if(fenceDialog.open)fenceDialog.close();else if(photoDialog.open)photoDialog.close();else setPaused(!paused);return;}
    if(key==='h'&&!e.repeat){e.preventDefault();if(!paused&&!anyModal())collapseNotes(notesPanel.dataset.collapsed!=='true');return;}
    if(key==='j'&&!e.repeat){e.preventDefault();showJournal();return;}
    if(key==='i'&&!e.repeat){e.preventDefault();togglePockets();return;}
    if(key==='u'&&!e.repeat){e.preventDefault();showRing();return;}
    if(key==='q'&&!e.repeat){e.preventDefault();cycleTool(1);return;}
    if(key==='k'&&!e.repeat){e.preventDefault();cyclePathMaterial();return;}
    if(key==='p'&&!e.repeat){e.preventDefault();togglePath();return;}
    if(key==='v'&&!e.repeat){e.preventDefault();toggleAxe();return;}
    if(key==='n'&&!e.repeat){e.preventDefault();toggleNet();return;}
    if(key==='g'&&!e.repeat){e.preventDefault();toggleShovel();return;}
    if(key==='t'&&!e.repeat){e.preventDefault();toggleCan();return;}
    if(key==='r'&&!e.repeat){e.preventDefault();toggleRod();return;}
    if(key==='m'&&!e.repeat){e.preventDefault();if(!paused&&!anyModal())toggleMap();return;}
    if(!['w','a','s','d','arrowup','arrowleft','arrowdown','arrowright','shift','e','c','f'].includes(key))return;
    e.preventDefault();if(paused||anyModal()||e.repeat&&!keys.has(key))return;
    keys.add(key);if(key==='e'&&!e.repeat){if(world.net_equipped())beginNetAim('keyboard');else interact();}if(key==='c'&&!e.repeat)cycleCamera();if(key==='f'&&!e.repeat)pickup();
  });
  addEventListener('keyup',e=>{const key=e.key.toLowerCase();keys.delete(key);if(key==='e')releaseNetAim('keyboard');});
  addEventListener('blur',()=>{if(backup.open)clearInput();else setPaused(true);});
  document.addEventListener('visibilitychange',()=>{if(document.hidden){if(backup.open)clearInput();else setPaused(true);}});
  root.querySelectorAll('[data-dir]').forEach(button=>{
    button.addEventListener('pointerdown',e=>{if(paused||anyModal())return;button.setPointerCapture(e.pointerId);pointers.set(e.pointerId,button.dataset.dir.split(',').map(Number));});
    for(const name of ['pointerup','pointercancel','lostpointercapture'])button.addEventListener(name,e=>pointers.delete(e.pointerId));
  });
  actionButton.addEventListener('pointerdown',e=>{if(world.net_equipped()&&!paused&&!anyModal()&&netAimSource===null){actionButton.setPointerCapture(e.pointerId);netPointerId=e.pointerId;beginNetAim('pointer');}});
  actionButton.addEventListener('pointerup',e=>{if(netPointerId===e.pointerId)releaseNetAim('pointer');});
  for(const name of ['pointercancel','lostpointercapture'])actionButton.addEventListener(name,e=>{if(netAimSource==='pointer'&&netPointerId===e.pointerId)cancelNetAim();});
  actionButton.addEventListener('click',e=>{if(!world.net_equipped()||e.detail===0)interact();});
  root.querySelector('#pickup').addEventListener('click',pickup);
  function sell(kind){if(paused||anyModal())return;
    const result=kind==='shell'?world.sell_shell():kind==='moon'?world.sell_moonstripe():kind==='copper'?world.sell_copperwake():kind==='flower'?world.sell_flower():kind==='fruit'?world.sell_fruit():kind==='fossil'?world.sell_fossil():kind==='insect'?world.sell_insect():kind==='moth'?world.sell_moth():world.sell_fish(),price=kind==='shell'?40:kind==='moon'?180:kind==='copper'?260:kind==='flower'?60:kind==='fruit'?100:kind==='fossil'?250:kind==='insect'?140:kind==='moth'?210:120;
    message.textContent=['','Sold! '+price+' island coins added.','Face the cottage drop-off counter.','You have none of that item to sell.','The sales ledger is full.'][result];
    if(result===1){shells.textContent=String(world.shells());fishCount.textContent=String(world.fish_count()+world.moonstripe_count()+world.copperwake_count());balance.textContent=String(world.balance());persist();refreshRecipe();}
    else if(result===2)sellOptions.hidden=true;
  }
  root.querySelector('#sell-wood').addEventListener('click',()=>{if(paused||anyModal())return;const r=world.sell_wood();message.textContent=['','Sold wood for 30 island coins.','Face the cottage counter.','You have no wood in pockets.','No valid wood to sell.'][r];if(r===1){balance.textContent=String(world.balance());persist();refreshRecipe();}});
  root.querySelector('#sell-stone').addEventListener('click',()=>{if(paused||anyModal())return;const result=world.sell_stone();message.textContent=['','Sold a stone for 25 island coins.','Face the cottage counter.','You have no stone in pockets.','No valid stone to sell.'][result];if(result===1){balance.textContent=String(world.balance());persist();refreshRecipe();}});
  root.querySelector('#sell-shell').addEventListener('click',()=>sell('shell'));
  root.querySelector('#sell-fish').addEventListener('click',()=>sell('fish'));
  root.querySelector('#sell-moonstripe').addEventListener('click',()=>sell('moon'));root.querySelector('#sell-copperwake').addEventListener('click',()=>sell('copper'));
  root.querySelector('#sell-flower').addEventListener('click',()=>sell('flower'));
  function donateFish(kind){if(paused||anyModal())return;const result=world.donate_fish(kind);message.textContent=['','Donated! Your fish is now in the island collection.','Face the cottage drop-off counter.','You have none of that fish to donate.','This fish is already in the collection.','The donation ledger is full.','Unsupported specimen.'][result];if(result===1){fishCount.textContent=String(world.fish_count()+world.moonstripe_count()+world.copperwake_count());persist();}}
  root.querySelector('#donate-silverfin').addEventListener('click',()=>donateFish(4));root.querySelector('#donate-moonstripe').addEventListener('click',()=>donateFish(5));root.querySelector('#donate-copperwake').addEventListener('click',()=>donateFish(20));
  root.querySelector('#donate-moth').addEventListener('click',()=>{if(paused||anyModal())return;const result=world.donate_moth();message.textContent=['','Donated! Your amber moth is now in the island collection.','Face the cottage drop-off counter.','You have no amber moth to donate.','This moth is already in the collection.','The donation ledger is full.'][result];if(result===1)persist();});
  root.querySelector('#donate-insect').addEventListener('click',()=>{if(paused||anyModal())return;const result=world.donate_insect();message.textContent=['','Donated! Your cedarwing is now in the island collection.','Face the cottage drop-off counter.','You have no cedarwing to donate.','This beetle is already in the collection.','The donation ledger is full.'][result];if(result===1)persist();});
  root.querySelector('#donate-fossil').addEventListener('click',()=>{if(paused||anyModal())return;const result=world.donate_fossil();message.textContent=['','Donated! Your fossil is now in the island collection.','Face the cottage drop-off counter.','You have no fossil to donate.','This fossil is already in the collection.','The donation ledger is full.'][result];if(result===1)persist();});
  root.querySelector('#sell-moth').addEventListener('click',()=>sell('moth'));
  root.querySelector('#sell-insect').addEventListener('click',()=>sell('insect'));
  root.querySelector('#sell-fossil').addEventListener('click',()=>sell('fossil'));
  root.querySelector('#sell-fruit').addEventListener('click',()=>sell('fruit'));
  craftButton.addEventListener('click',()=>{
    if(paused||anyModal())return;
    const result=world.craft_rod();
    message.textContent=['','Your twig rod is ready!','You already have a twig rod.','You need five twigs.','Face the cottage workbench to craft.','Make room in your pockets before crafting.'][result];
    twigs.textContent=String(world.twigs());fishCount.textContent=String(world.fish_count()+world.moonstripe_count()+world.copperwake_count());refreshRod();if(result===1)persist();
    if(result===4)craftButton.hidden=true;refreshRecipe();
  });

  lanternCraft.addEventListener('click',()=>{if(paused||anyModal())return;const r=world.craft_lantern();message.textContent=['','Your coastal lantern is ready! Place it from pockets.','You already own a coastal lantern.','You need three wood and one stone.','Face the cottage workbench.','Make room in pockets first.'][r];refreshRecipe();if(r===1)persist();});
  axeCraft.addEventListener('click',()=>{if(paused||anyModal())return;const result=world.craft_axe();message.textContent=['','Your stone axe is ready!','You already own a stone axe.','You need three twigs and two stones.','Face the cottage workbench.','Make room in pockets first.'][result];twigs.textContent=String(world.twigs());refreshRod();refreshRecipe();if(result===1)persist();});
  netCraft.addEventListener('click',()=>{if(paused||anyModal())return;const result=world.craft_net();message.textContent=['','Your twig net is ready!','You already have a twig net.','You need five twigs.','Face the cottage workbench to craft.','Make room in your pockets before crafting.'][result];twigs.textContent=String(world.twigs());refreshRod();refreshRecipe();if(result===1)persist();});
  shovelCraft.addEventListener('click',()=>{if(paused||anyModal())return;const result=world.craft_shovel();message.textContent=['','Your twig shovel is ready!','You already have a twig shovel.','You need four twigs.','Face the cottage workbench to craft.','Make room in your pockets before crafting.'][result];twigs.textContent=String(world.twigs());refreshRod();refreshRecipe();if(result===1)persist();});
  canCraft.addEventListener('click',()=>{if(paused||anyModal())return;const result=world.craft_can();message.textContent=['','Your watering can is ready!','You already have a watering can.','You need three twigs.','Face the cottage workbench to craft.','Make room in your pockets before crafting.'][result];twigs.textContent=String(world.twigs());refreshRod();refreshRecipe();if(result===1)persist();});
  let ground=groundCache(world);
  const p=(x,z,y=0)=>project(x,z,y,cx,cz,width,height,VIEWS[viewIndex]);
  const ellipse=(x,y,rx,ry,color)=>{ctx.fillStyle=color;ctx.beginPath();ctx.ellipse(x,y,Math.max(.1,rx),Math.max(.1,ry),0,0,Math.PI*2);ctx.fill();};
  const poly=(points,color)=>{ctx.fillStyle=color;ctx.beginPath();points.forEach(([x,y],i)=>i?ctx.lineTo(x,y):ctx.moveTo(x,y));ctx.closePath();ctx.fill();};
  function feature(n,x,z,foliage,light) {
    const [px,py,s]=p(x+.5,z+.5),u=viewUnit(width,height)*s;
    ellipse(px+u*.09,py+u*.07,u*.51,u*.18,'#315d4230');
    if(n===1){
      poly([[px-u*.12,py],[px+u*.13,py],[px+u*.1,py-u*1.42],[px-u*.1,py-u*1.42]],foliage.trunk);
      ellipse(px,py-u*1.45,u*.66,u*.67,foliage.base);
      ellipse(px-u*.27,py-u*1.62,u*.43,u*.51,foliage.left);
      ellipse(px+u*.23,py-u*1.66,u*.43,u*.5,foliage.right);
      ellipse(px-u*.12,py-u*1.85,u*.42,u*.36,foliage.top);
      ellipse(px+u*.24,py-u*1.43,u*.08,u*.08,foliage.accent);
      const insect=world.insect_kind(x,z);if(insect===2){poly([[px+u*.10,py-u*.48],[px-u*.13,py-u*.77],[px-u*.16,py-u*.47],[px+u*.10,py-u*.40]],'#cf9f54');poly([[px+u*.10,py-u*.48],[px+u*.33,py-u*.77],[px+u*.36,py-u*.47],[px+u*.10,py-u*.40]],'#cf9f54');ellipse(px+u*.10,py-u*.53,u*.035,u*.12,'#685344');}else if(insect===1){ellipse(px+u*.10,py-u*.53,u*.095,u*.135,'#263d39');ellipse(px+u*.10,py-u*.52,u*.065,u*.092,'#4e897d');ellipse(px+u*.10,py-u*.62,u*.045,u*.048,'#203e36');ctx.strokeStyle='#d9b86c';ctx.lineWidth=Math.max(1,u*.022);ctx.beginPath();ctx.moveTo(px+u*.10,py-u*.59);ctx.lineTo(px+u*.10,py-u*.45);ctx.stroke();}
      const fruit=world.fruit_status(x,z);if(fruit===1){for(const [ox,oy] of [[-.28,-1.7],[.31,-1.56],[.02,-1.33]]){ellipse(px+u*ox,py+u*oy,u*.095,u*.12,'#e9a648');ellipse(px+u*ox+u*.025,py+u*oy-u*.08,u*.032,u*.05,'#8ca55b');}}else if(fruit===3){ellipse(px+u*.17,py+u*.12,u*.09,u*.115,'#e9a648');ellipse(px+u*.20,py+u*.04,u*.03,u*.04,'#8ca55b');}
      if(world.wood_drop(x,z)){poly([[px-u*.15,py+u*.18],[px+u*.36,py+u*.04],[px+u*.39,py+u*.17],[px-u*.12,py+u*.27]],'#a77b54');ellipse(px-u*.12,py+u*.22,u*.06,u*.055,'#dfb982');}
      if(world.tree_drop(x,z)===1){poly([[px-u*.35,py+u*.1],[px-u*.31,py+u*.05],[px+u*.35,py-u*.1],[px+u*.39,py-u*.04]],'#805b40');ellipse(px-u*.25,py+u*.06,u*.05,u*.035,'#dfbf94');}
    } else if(n===9||n===10||n===11){
      for(const [dx,y,dz,w,h,d,color] of n===9?benchParts(world.bench_orientation()):n===10?lanternParts:fenceParts(world.fence_style_at(x,z))){
        const a=x+.5+dx-w/2,b=x+.5+dx+w/2,c=z+.5+dz-d/2,e=z+.5+dz+d/2;
        poly([p(a,e,y),p(b,e,y),p(b,e,y+h),p(a,e,y+h)],color);
        poly([p(b,c,y),p(b,e,y),p(b,e,y+h),p(b,c,y+h)],color);
        poly([p(a,c,y+h),p(b,c,y+h),p(b,e,y+h),p(a,e,y+h)],color);
      }
    } else if(n===8){
      const stage=world.orchard_stage(x,z),h=u*(.22+stage*.20);
      poly([[px-u*.045,py],[px+u*.045,py],[px+u*.028,py-h],[px-u*.028,py-h]],foliage.trunk);
      ellipse(px-u*.10,py-h*.78,u*.13*stage*.58,u*.075*stage*.58,foliage.left);
      ellipse(px+u*.11,py-h*.92,u*.14*stage*.58,u*.085*stage*.58,foliage.right);
    } else if(n===2){
      poly([[px-u*.37,py],[px-u*.44,py-u*.22],[px-u*.14,py-u*.46],[px+u*.22,py-u*.37],[px+u*.39,py-u*.16],[px+u*.27,py]],'#93a59c');
      poly([[px-u*.44,py-u*.22],[px-u*.14,py-u*.46],[px+u*.22,py-u*.37],[px,py-u*.22]],'#c0cfc2');
      if(world.rock_drop(x,z)){ellipse(px+u*.32,py+u*.13,u*.16,u*.09,'#65756e');poly([[px+u*.19,py+u*.09],[px+u*.24,py-u*.03],[px+u*.39,py-u*.02],[px+u*.46,py+u*.09]],'#b8c1b7');}
    } else if(n===3){
      ellipse(px,py-u*.09,u*.18,u*.11,'#f8d9bd');ellipse(px-u*.02,py-u*.1,u*.105,u*.08,'#e6b2a0');
    } else if(n===6&&world.resident_at(x,z)===2){
      // Mira Sedge: original amber hare with a muted lavender coat.
      ellipse(px-u*.12,py-u*.08,u*.10,u*.075,'#705745');ellipse(px+u*.12,py-u*.08,u*.10,u*.075,'#705745');
      ellipse(px,py-u*.38,u*.30,u*.34,'#9879a3');ellipse(px,py-u*.33,u*.19,u*.21,'#d2b5d3');
      ellipse(px-u*.15,py-u*1.05,u*.105,u*.33,'#d49a71');ellipse(px+u*.15,py-u*1.05,u*.105,u*.33,'#d49a71');
      ellipse(px-u*.15,py-u*1.06,u*.052,u*.24,'#f0bda5');ellipse(px+u*.15,py-u*1.06,u*.052,u*.24,'#f0bda5');
      ellipse(px,py-u*.76,u*.31,u*.29,'#dca47b');ellipse(px+u*.02,py-u*.65,u*.17,u*.11,'#f0c7a2');
      ellipse(px-u*.11,py-u*.80,u*.032,u*.04,'#433c3c');ellipse(px+u*.12,py-u*.80,u*.032,u*.04,'#433c3c');
      ellipse(px,py-u*.69,u*.035,u*.025,'#875f59');ellipse(px,py-u*.51,u*.28,u*.07,'#87a89a');
    } else if(n===6){
      // Alder Finch: independent cream-and-teal bird, saffron scarf, and crest.
      ellipse(px-u*.10,py-u*.09,u*.09,u*.075,'#69584c');
      ellipse(px+u*.10,py-u*.09,u*.09,u*.075,'#69584c');
      ellipse(px,py-u*.38,u*.28,u*.32,'#638d86');
      ellipse(px,py-u*.37,u*.20,u*.23,'#e7d3ac');
      ellipse(px,py-u*.76,u*.31,u*.30,'#f0e1c5');
      poly([[px-u*.14,py-u*1.01],[px-u*.09,py-u*1.16],[px+u*.05,py-u*1.03]],'#638d86');
      poly([[px+u*.02,py-u*.69],[px+u*.23,py-u*.63],[px+u*.02,py-u*.59]],'#c98542');
      ellipse(px-u*.13,py-u*.78,u*.031,u*.042,'#34433b');
      ellipse(px+u*.09,py-u*.78,u*.031,u*.042,'#34433b');
      ellipse(px,py-u*.50,u*.28,u*.075,'#d89b54');
      poly([[px-u*.2,py-u*.50],[px-u*.26,py-u*.27],[px-u*.11,py-u*.37]],'#d89b54');
    } else if(n===5){
      poly([[px-u*.22,py-u*.05],[px-u*.18,py-u*.10],[px+u*.26,py-u*.21],[px+u*.29,py-u*.15]],'#8b6246');
      poly([[px-u*.01,py-u*.13],[px+u*.03,py-u*.15],[px-u*.07,py-u*.28],[px-u*.11,py-u*.25]],'#a17953');
    } else if(n===7){
      const stage=world.garden_at(x,z);
      poly([p(x+.08,z+.12),p(x+.92,z+.12),p(x+.92,z+.88),p(x+.08,z+.88)],stage===3?'#68503e':'#96704e');
      for(const offset of [-.21,.21])ellipse(px+u*offset,py+u*.09,u*.06,u*.022,'#cfad78');
      if(stage>=2){
       poly([[px-u*.035,py],[px+u*.035,py],[px+u*.025,py-u*.44],[px-u*.025,py-u*.44]],'#456d49');
       ellipse(px-u*.11,py-u*.19,u*.14,u*.065,'#6e9f58');ellipse(px+u*.1,py-u*.29,u*.115,u*.06,'#7eae65');
      }
      if(stage===3){ellipse(px+u*.16,py-u*.10,u*.028,u*.045,'#9ccfda');ellipse(px-u*.2,py+u*.02,u*.026,u*.035,'#9ccfda');}
      if(stage===4){
       for(let i=0;i<5;i++){const t=i*Math.PI*2/5;ellipse(px+Math.cos(t)*u*.11,py-u*.45+Math.sin(t)*u*.10,u*.10,u*.10,cultivarColor(world.cultivar_at(x,z)));}
       ellipse(px,py-u*.45,u*.07,u*.07,'#e8b559');
      }
    } else if(n===4){
      poly([[px-u*.68,py],[px+u*.68,py],[px+u*.68,py-u*.94],[px-u*.68,py-u*.94]],'#f7dfb0');
      poly([[px-u*.86,py-u*.85],[px,py-u*1.55],[px+u*.86,py-u*.85]],roofPalette(world.roof_finish())[0]);
      poly([[px-u*.16,py],[px+u*.19,py],[px+u*.19,py-u*.58],[px-u*.16,py-u*.58]],'#678c7c');
      ellipse(px+u*.37,py-u*.56,u*.14,u*.15,light.window);
      const mx=px-u*.40,my=py-u*.34;
      ctx.fillStyle=MAILBOX_BODY;ctx.fillRect(mx-u*.15,my-u*.24,u*.30,u*.24);
      ctx.fillStyle=MAILBOX_CAP;ctx.fillRect(mx-u*.17,my-u*.26,u*.34,u*.055);
      ctx.fillStyle=MAILBOX_SLOT;ctx.fillRect(mx-u*.105,my-u*.175,u*.21,u*.035);
      ctx.fillStyle=MAILBOX_BRASS;ctx.fillRect(mx-u*.045,my-u*.09,u*.09,u*.035);
    }
  }
  function player(moving) {
    if(world.bench_resting()){const [x,z,fx,fz]=benchSeat(world),[px,py,s]=p(x,z,.22);drawExplorer(px,py,viewUnit(width,height)*s,fx,fz,false,true);return;}
    const [px,py,s]=p(world.x()/1000,world.z()/1000);
    const u=viewUnit(width,height)*s;drawExplorer(px,py,u,world.facing_x(),world.facing_z(),moving);if(world.can_equipped()){ellipse(px+u*.30,py-u*.25,u*.16,u*.14,'#76a6a4');poly([[px+u*.37,py-u*.26],[px+u*.58,py-u*.41],[px+u*.6,py-u*.35],[px+u*.42,py-u*.20]],'#76a6a4');ellipse(px+u*.28,py-u*.39,u*.09,u*.05,'#c6e0c7');}if(world.axe_equipped()){ctx.strokeStyle='#98704d';ctx.lineWidth=Math.max(2,u*.06);ctx.beginPath();ctx.moveTo(px+u*.26,py-u*.23);ctx.lineTo(px+u*.50,py-u*.84);ctx.stroke();poly([[px+u*.38,py-u*.93],[px+u*.69,py-u*.84],[px+u*.66,py-u*.69],[px+u*.41,py-u*.74]],'#a4b5af');}if(world.shovel_equipped()){ctx.strokeStyle='#98704d';ctx.lineWidth=Math.max(2,u*.06);ctx.beginPath();ctx.moveTo(px+u*.28,py-u*.9);ctx.lineTo(px+u*.48,py-u*.12);ctx.stroke();poly([[px+u*.41,py-u*.29],[px+u*.57,py-u*.32],[px+u*.64,py-u*.08],[px+u*.48,py]],'#90a39c');}if(world.net_equipped()){const aiming=!!world.net_aiming(),striking=!!netStrikeUntil,tipX=px+u*(striking?.76:aiming?.60:.46),tipY=py-u*(striking?.30:aiming?.73:1.02);ctx.strokeStyle='#98704d';ctx.lineWidth=Math.max(2,u*.055);ctx.beginPath();ctx.moveTo(px+u*.23,py-u*.20);ctx.lineTo(tipX-u*.04,tipY+u*.08);ctx.stroke();ellipse(tipX,tipY,u*.25,u*.18,'#dce6cc66');ctx.strokeStyle='#ddbd74';ctx.lineWidth=Math.max(2,u*.04);ctx.beginPath();ctx.ellipse(tipX,tipY,u*.25,u*.18,0,0,Math.PI*2);ctx.stroke();}
  }
  function drawExplorer(px,py,u,fx,fz,moving,seated=false){
    const [coat,boots,satchel,trim]=outfitPalette(world.wardrobe());
    const {skin,hair,eyes,style}=appearanceVisual(world,world.appearance_code());
    const bob=moving?Math.sin(phase)*u*.035:0;
    const back=fz<0,side=fx!==0&&fz===0,front=!back&&!side;
    ellipse(px,py+u*.05,u*.31,u*.12,'#315d4250');
    const stride=moving?Math.sin(phase)*u*.10:0;
    ellipse(px-u*.11+(side?stride:0),py-u*(seated?.01:.09)+(side?0:stride),u*.10,u*.13,boots);
    ellipse(px+u*.11-(side?stride:0),py-u*.09-(side?0:stride),u*.10,u*.13,boots);
    ellipse(px,py-u*.34+bob,side?u*.21:u*.27,u*.31,coat);
    ellipse(px-u*.24,py-u*.38+bob+(front?stride:0),u*.09,u*.18,skin);
    ellipse(px+u*.24,py-u*.38+bob-(front?stride:0),u*.09,u*.18,skin);
    ellipse(px,py-u*.76+bob,side?u*.27:u*.30,u*.30,skin);
    if(style===3)ellipse(px,py-u*1.10+bob,u*.14,u*.15,hair);
    if(back){
      ellipse(px,py-u*.81+bob,u*.32,u*.29,hair);
      ellipse(px-u*.12,py-u*.96+bob,u*.21,u*.15,hair);
      if(style===1)ellipse(px-u*.14,py-u*.98+bob,u*.20,u*.12,hair);
      else if(style===2)for(const dx of [-.20,0,.20])ellipse(px+u*dx,py-u*1.07+bob,u*.13,u*.13,hair);

      ellipse(px,py-u*.37+bob,u*.20,u*.25,satchel);
      ellipse(px,py-u*.45+bob,u*.13,u*.10,trim);
      ellipse(px,py-u*.36+bob,u*.035,u*.035,'#e4c78e');
    }else{
      ellipse(px-fx*u*.06,py-u*.94+bob,u*.31,u*.23,hair);
      ellipse(px-fx*u*.1,py-u*.88+bob,u*.19,u*.15,hair);
      if(style===1)ellipse(px-u*.14,py-u*.97+bob,u*.20,u*.12,hair);
      else if(style===2)for(const dx of [-.20,0,.20])ellipse(px+u*dx,py-u*1.07+bob,u*.13,u*.13,hair);

      if(side){
        ellipse(px+fx*u*.20,py-u*.74+bob,u*.027,u*.038,eyes);
        ellipse(px+fx*u*.26,py-u*.65+bob,u*.06,u*.038,skin);
        ellipse(px-fx*u*.20,py-u*.37+bob,u*.15,u*.22,satchel);
      }else{
        ellipse(px-u*.10+fx*u*.04,py-u*.75+bob,u*.025,u*.035,eyes);
        ellipse(px+u*.10+fx*u*.04,py-u*.75+bob,u*.025,u*.035,eyes);
        ellipse(px+fx*u*.04,py-u*.64+bob,u*.075,u*.037,'#c17a66');
        // Front-facing diagonal satchel strap.
        poly([[px-u*.18,py-u*.60+bob],[px-u*.10,py-u*.61+bob],[px+u*.20,py-u*.21+bob],[px+u*.12,py-u*.18+bob]],satchel);
      }
    }
  }
  function drawFishing(){
    if(!world.equipped())return;
    const [x,y,scale]=p(world.x()/1000,world.z()/1000),u=viewUnit(width,height)*scale;
    const fx=world.facing_x(),fz=world.facing_z();
    const tipX=x+(fx||.2)*u*.62,tipY=y-u*1.1+fz*u*.25;
    ctx.lineCap='round';ctx.strokeStyle='#835d3e';ctx.lineWidth=Math.max(1,u*.035);ctx.beginPath();ctx.moveTo(x+u*.2,y-u*.4);ctx.lineTo(tipX,tipY);ctx.stroke();
    const state=world.fishing_status();
    if(state!==1&&state!==2)return;
    const [bx,by,bs]=p(world.fishing_x()/1000,world.fishing_z()/1000);
    ctx.strokeStyle='#e4ebdf';ctx.lineWidth=1;ctx.beginPath();ctx.moveTo(tipX,tipY);ctx.quadraticCurveTo((tipX+bx)/2,Math.max(tipY,by)+u*.2,bx,by);ctx.stroke();
    const r=viewUnit(width,height)*bs*.1;
    ellipse(bx,by,r*(state===2?2.4:1.7),r*.55,'#e9f9f3');
    ellipse(bx,by-r*.6,r*.7,r*.7,state===2?'#bd553f':'#efae55');
    if(state===2){ctx.fillStyle='#ffe9a6';ctx.font='bold '+Math.max(12,u*.25)+'px system-ui';ctx.fillText('!',bx-r*.35,by-r*2.6);}
  }
  function draw(moving) {
    if(world.inside()){drawRoom(ctx,width,height,world,(px,py,u,fx,fz)=>drawExplorer(px,py,u,fx,fz,moving));return;}
    const light=lightPalette(world.clock_phase()),season=world.clock_season(),foliage=seasonalTree(season);
    const grad=ctx.createLinearGradient(0,0,0,height);grad.addColorStop(0,light.sky[0]);grad.addColorStop(.26,light.sky[1]);grad.addColorStop(1,light.sky[2]);ctx.fillStyle=grad;ctx.fillRect(0,0,width,height);
    const x0=Math.floor(cx)-12,x1=Math.floor(cx)+13,z0=Math.ceil(cz-VIEWS[viewIndex].far),z1=Math.floor(cz)+14;
    for(let z=z0;z<z1;z++)for(let x=x0;x<x1;x++){
      const n=ground(x,z);
      if(n===0)continue;
      const style=world.path_style(x,z),isPath=!!style,color=isPath?PATH_COLORS[style]:groundColor(n,x,z,season),hash=tileHash(x,z);
      poly([p(x,z),p(x+1.015,z),p(x+1.015,z+1.015),p(x,z+1.015)],color);
      if(style===2){for(const [a,b]of [[.5,0],[.5,.5]])poly([p(x+a-.015,z+b),p(x+a+.015,z+b),p(x+a+.015,z+b+.5),p(x+a-.015,z+b+.5)],'#858d88');poly([p(x,z+.48),p(x+1,z+.48),p(x+1,z+.52),p(x,z+.52)],'#858d88');}
      if(style===3||n===3){for(const o of [.24,.49,.74])poly([p(x,z+o),p(x+1,z+o),p(x+1,z+o+.028),p(x,z+o+.028)],'#8c6244');}
      if(world.hole_at(x,z)){const [hx,hy,hs]=p(x+.5,z+.5),hu=viewUnit(width,height)*hs;ellipse(hx,hy,hu*.43,hu*.29,'#98704e');ellipse(hx,hy+hu*.025,hu*.30,hu*.18,'#524638');}
      else if(world.buried_at(x,z)){const [hx,hy,hs]=p(x+.5,z+.5),hu=viewUnit(width,height)*hs;poly([[hx,hy-hu*.22],[hx+hu*.09,hy-hu*.06],[hx+hu*.23,hy],[hx+hu*.09,hy+hu*.06],[hx,hy+hu*.22],[hx-hu*.09,hy+hu*.06],[hx-hu*.23,hy],[hx-hu*.09,hy-hu*.06]],'#896e4e');}
      else if(!isPath&&n===2&&hash%4===0){
        const [a,b,s]=p(x+.18+(hash%53)/100,z+.18+((hash>>>8)%53)/100),u=viewUnit(width,height)*s;
        ctx.strokeStyle=foliage.blade;ctx.lineWidth=Math.max(.55,u*.018);ctx.lineCap='round';ctx.beginPath();
        ctx.moveTo(a,b);ctx.lineTo(a-u*.045,b-u*.075);ctx.moveTo(a,b);ctx.lineTo(a+u*.015,b-u*.11);ctx.moveTo(a,b);ctx.lineTo(a+u*.065,b-u*.065);ctx.stroke();
      }else if(n===1&&hash%7===0){
        const [a,b,s]=p(x+.3,z+.55),u=viewUnit(width,height)*s;
        ellipse(a,b,u*.035,u*.015,'#d5b986');ellipse(a+u*.11,b+u*.02,u*.022,u*.012,'#fff0ce');
      }
    }
    // Draw an original layered foam trim along the actual coast after ground tiles.
    for(const station of stations){
      if(station.x<x0||station.x>=x1||station.z<z0||station.z>=z1)continue;
      for(const [dx,dz,w,d,color] of trailMarkerParts){
        const x=station.x+.5+dx,z=station.z+.5+dz;
        poly([p(x-w/2,z-d/2,.03),p(x+w/2,z-d/2,.03),p(x+w/2,z+d/2,.03),p(x-w/2,z+d/2,.03)],color);
      }
    }
    for(let z=z0;z<z1;z++)for(let x=x0;x<x1;x++)if(ground(x,z)!==0){
      shoreEdges(x,z,ground,(x0,z0,x1,z1,dx,dz)=>{
        for(const [offset,color,weight]of [[.15,'#99d8d2',.16],[.055,'#d8f0da',.04]]){
          const a=p(x0+dx*offset,z0+dz*offset),b=p(x1+dx*offset,z1+dz*offset);
          ctx.strokeStyle=color;ctx.lineWidth=Math.max(.5,viewUnit(width,height)*(a[2]+b[2])*.5*weight);ctx.lineCap='round';ctx.beginPath();ctx.moveTo(a[0],a[1]);ctx.lineTo(b[0],b[1]);ctx.stroke();
        }
      });
    }
    const wz=world.z()/1000;
    for(let z=z0;z<z1;z++){
      for(let x=x0;x<x1;x++){const n=Math.floor(world.cell(x,z)/8);if(n!==0&&z+.5<=wz)feature(n,x,z,foliage,light);}
      if(Math.floor(wz)===z){player(moving);drawFishing();}
      for(let x=x0;x<x1;x++){const n=Math.floor(world.cell(x,z)/8);if(n!==0&&z+.5>wz)feature(n,x,z,foliage,light);}
    }
    if(light.tint){ctx.fillStyle=light.tint;ctx.fillRect(0,0,width,height);}
    if(light.lamp&&13>=x0&&13<x1&&13>=z0&&13<z1){
      const [hx,hy,s]=p(13.5,13.5),u=viewUnit(width,height)*s,r=u*.62;
      const glow=ctx.createRadialGradient(hx+u*.37,hy-u*.56,0,hx+u*.37,hy-u*.56,r);
      glow.addColorStop(0,'#ffe8a76b');glow.addColorStop(1,'#ffe8a700');
      ellipse(hx+u*.37,hy-u*.56,r,r,glow);
    }
    const [lx,lz,strength]=lanternLight(world,world.clock_phase());
    if(strength&&lx>=x0&&lx<x1&&lz>=z0&&lz<z1){
      const [gx,gy,gs]=p(lx,lz,1.2),r=viewUnit(width,height)*gs*.85;
      const glow=ctx.createRadialGradient(gx,gy,0,gx,gy,r);
      glow.addColorStop(0,'rgba(255,218,137,'+strength+')');glow.addColorStop(1,'rgba(255,218,137,0)');
      ellipse(gx,gy,r,r,glow);
    }
    drawWeather(ctx,world.clock_weather(),width,height);
  }
  const contextLabel=root.querySelector('#context-hint');
  const contextLines=['','F / Y · Pick up','E / A · Shake tree','F / Y · Pick up branch','Tree already gathered today','E / A · Inspect stone','E / A · Cottage workbench','E / A · Talk to Alder','E / A · Plant seed','E / A · Water seedling','Watered · Wait until 05:00','F / Y · Harvest dawnbell','E / A · Leave cottage','E / A · Rest','E / A · Stand up','E / A · Read a book','Walk to door or furniture','E / A · Cast rod','Watch for a bite','E / A · Reel in now','E / A · Water nearby beds','Face a garden bed','E / A · Shake for sunpear','F / Y · Pick up sunpear','Face open water from the beach','E / A · Dig a hole','E / A · Fill hole','Face empty grass','E / A · Excavate buried find','E / A · Kick soil into hole','E / A · Catch cedarwing beetle','Face a tree with an insect','E / A · Catch amber lantern moth','E / A · View collection cabinet','Young sunpear tree · growing','E / A · Lift young tree','E / A · Remove empty bed','Harvest flower before removing bed','E / A · Lay path','E / A · Erase path','Face clear grass','E / A · Replace path material','E / A · Turn bench · F / Y · Pick up cedar bench','E / A · Stand up or move away','E / A · Open home storage','E / A · Talk to Mira','E / A · Strike rock','F / Y · Pick up loose stone','Rock exhausted today','E / A · Chop for wood','F / Y · Pick up wood','Tree wood exhausted today','Face a mature tree','E / A · Switch lantern · F / Y · Pick up coastal lantern','E / A · Move adult sunpear tree','Eat a sunpear to move this tree','Let the tree rest before moving'];
  let lastContext=-1,lastFled=world.insect_fled_count(),lastFledDay=world.gameplay_day();
  function refreshContext(){
    const hint=world.context_hint();
    if(hint!==lastContext){cultivarButton.hidden=hint!==8;lastContext=hint;contextLabel.hidden=hint===0;contextLabel.textContent=contextLines[hint]||'';}
    if(hint!==6&&!craftButton.hidden){craftButton.hidden=true;sellOptions.hidden=true;enterButton.hidden=true;refreshRecipe();}
  }
  function capturePhoto(){
    if(!photoDialog.open)return;
    photoSave.removeAttribute('href');photoPreview.removeAttribute('src');const prior=viewIndex;
    try{
      viewIndex=Number(photoView.value);const source=gpuActive&&!world.inside()?gpuCanvas:canvas;
      if(source===gpuCanvas)gpu.draw(world,width,height,cx,cz,VIEWS[viewIndex],sceneRevision+gardenRevision,0,false);
      else draw(false);
      const png=photoData(source);photoPreview.src=png;photoSave.href=png;photoSave.download=photoFilename();photoStatus.textContent=source.width+' × '+source.height+' · '+(source===gpuCanvas?'3D':'Original')+' scene';
    }catch{photoStatus.textContent='Photo unavailable. Try the original view or refresh the photo.';}
    finally{viewIndex=prior;viewportRevision++;}
  }
  photoButton.addEventListener('click',()=>{if(paused||anyModal())return;clearInput();flush();photoView.value=String(viewIndex);photoView.disabled=!!world.inside();photoDialog.showModal();capturePhoto();});
  photoDialog.querySelector('button').addEventListener('click',()=>photoDialog.close());
  photoView.addEventListener('change',capturePhoto);
  photoView.addEventListener('keydown',event=>{if(event.key!=='Escape')event.stopPropagation();});
  root.querySelector('#retake-photo').addEventListener('click',capturePhoto);
  photoDialog.addEventListener('close',()=>{photoPreview.removeAttribute('src');photoSave.removeAttribute('href');clearInput();previous=performance.now();viewportRevision++;if(!paused)photoButton.focus();});
  function render(moving){
    const inside=world.inside();
    if(frameGate.dirty(inside?world.room_x():world.x(),inside?world.room_z():world.z(),cx,cz,inside?world.room_fx():world.facing_x(),inside?world.room_fz():world.facing_z(),viewIndex,moving?phase:0,world.collected_count(),viewportRevision+gardenRevision,world.clock_phase()+world.clock_season()*4+world.clock_weather()*16+world.gameplay_day()*64)){refreshContext();if(gpuActive&&!inside&&width>0&&height>0){try{gpuCanvas.hidden=false;gpu.draw(world,width,height,cx,cz,VIEWS[viewIndex],sceneRevision+gardenRevision,moving?phase:0,!!netStrikeUntil);return;}catch{stopGpu('3D rendering failed. Returned to the original view.');}}gpuCanvas.hidden=true;draw(moving);}
  }
  // Only gameplay dialogs allow controller activation. Portable backup/file and
  // photo operations may be closed by the controller but remain explicit pointer/keyboard actions.
  function controllerPanel(command){
    if(!command)return;
    const dialog=[ringDialog,appearanceDialog,mailDialog,pockets,journal,conversation,collection,saleTray,atlas,storageDialog,rugDialog,tableDialog,seatDialog,marketDialog,cultivarDialog,roofDialog,fenceDialog,backup,photoDialog].find(d=>d.open);
    if(!dialog)return;
    if(command==='close'){dialog.querySelector('button').click();return;}
    if(dialog===backup||dialog===photoDialog)return;
    if(dialog===atlas&&command!=='confirm'){
      const [dx,dz]={left:[-1,0],right:[1,0],up:[0,-1],down:[0,1]}[command]||[0,0];
      inspectAtlas(Math.max(0,Math.min(31,atlasSelection[0]+dx)),Math.max(0,Math.min(31,atlasSelection[1]+dz)));
      atlasCanvas.focus();return;
    }
    const controls=[...dialog.querySelectorAll('button:not(:disabled),input[type="checkbox"]:not(:disabled),summary')].filter(el=>!el.closest('[hidden]')&&el.getClientRects().length);
    const active=controls.indexOf(document.activeElement);
    if(command==='confirm'){
      if(active>=0)controls[active].click();return;
    }
    const direction=command==='up'||command==='left'?-1:1;
    if(controls.length)controls[Math.max(0,Math.min(controls.length-1,active+direction))].focus();
  }
  function frame(now){
    const elapsed=Math.max(0,Math.min(100,now-previous));previous=now;
    if(netStrikeUntil&&now>=netStrikeUntil){netStrikeUntil=0;viewportRevision++;}
    const gamepad=gate.read(paused&&!document.hasFocus()?null:standardPad(navigator.getGamepads?.()));
    const panelCommand=panelGate.read(gamepad,padProfile,anyModal());
    if(paused){
      if(panelCommand==='pause'&&document.hasFocus())setPaused(false);
      render(false);requestAnimationFrame(frame);return;
    }
    if(anyModal()){
      controllerPanel(panelCommand);acc=0;render(false);requestAnimationFrame(frame);return;
    }
    if(panelCommand){
      if(panelCommand==='pockets')togglePockets();
      else if(panelCommand==='journal')showJournal();
      else if(panelCommand==='atlas')atlasButton.click();
      else if(panelCommand==='tool-ring')showRing();
      else if(panelCommand==='pause')setPaused(true);
      render(false);requestAnimationFrame(frame);return;
    }
    const toolDirection=toolGate.read(gamepad);if(toolDirection)cycleTool(toolDirection);
    acc+=elapsed;
    const touch=[...pointers.values()].reduce((a,b)=>[a[0]+b[0],a[1]+b[1]],[0,0]);
    const [dx,dz,run]=inputVector(keys,touch,gamepad,padProfile);
    const actionPressed=!!rolePressed(gamepad,'interact',padProfile);
    if(!gamepad&&netAimSource==='gamepad')cancelNetAim();
    if(actionPressed&&!lastAction){if(world.net_equipped())beginNetAim('gamepad');else interact();}
    else if(gamepad&&!actionPressed&&lastAction)releaseNetAim('gamepad');
    lastAction=actionPressed;
    if(anyModal()){acc=0;render(false);requestAnimationFrame(frame);return;}
    if(rolePressed(gamepad,'pickup',padProfile)&&!lastPickup)pickup();
    lastPickup=!!rolePressed(gamepad,'pickup',padProfile);
    const cameraTilt=Math.abs(gamepad?.axes?.[3]??0)>.65;
    if(cameraTilt&&!lastCamera)cycleCamera();
    lastCamera=cameraTilt;
    while(acc>=1000/60){const inside=world.inside(),oldRest=world.room_resting(),oldBench=world.bench_resting(),oldX=inside?world.room_x():world.x(),oldZ=inside?world.room_z():world.z();world.step(dx,dz,run?1:0);acc-=1000/60;if(oldRest&&!world.room_resting()){viewportRevision++;message.textContent='You get back up.';}if(oldBench!==world.bench_resting()){viewportRevision++;message.textContent=world.bench_resting()?'You sit for a moment on the cedar bench.':'You get back up.';}
      moving=oldX!==(inside?world.room_x():world.x())||oldZ!==(inside?world.room_z():world.z());if(moving)phase+=run?.26:.18;}
    const fledDay=world.gameplay_day(),fled=world.insect_fled_count();
    if(fledDay!==lastFledDay){lastFledDay=fledDay;lastFled=0;}
    if(fled>lastFled){message.textContent='A cedarwing flew away! Walk slowly near trees.';sceneRevision++;viewportRevision++;persist();}
    lastFled=fled;
    const fishStatus=world.fishing_status();
    if(fishStatus!==lastFishing){
      if(fishStatus===2)message.textContent='A bite! Reel in now.';
      else if(fishStatus===3)message.textContent='The fish slipped away. Cast again.';
      else if(fishStatus===0&&lastFishing!==3)message.textContent='You brought the line back in.';
      lastFishing=fishStatus;viewportRevision++;
    }
    // Preserve stride across high refresh frame boundaries, but stop at obstacles.
    if(!dx&&!dz){phase=0;moving=false;}
    cx=follow(cx,world.x()/1000,elapsed);cz=follow(cz,world.z()/1000,elapsed);if(!minimap.hidden)mapUpdate();render(moving);requestAnimationFrame(frame);
  }
  requestAnimationFrame(frame);
  if('serviceWorker' in navigator){
    navigator.serviceWorker.register(root.dataset.base+'sw.js').catch(()=>{});
  }
}

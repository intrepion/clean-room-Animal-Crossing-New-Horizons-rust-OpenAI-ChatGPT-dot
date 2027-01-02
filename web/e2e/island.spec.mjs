import {atFinalTrailStation,atTrailGallery,atNorthlightPier,atFishingPennantGallery,atStorageUpgradeCounter,atMatureTransplantTree,beforeMiraPortrait,atMiraPortraitGallery} from "./fixtures.mjs";
import {readFile} from 'node:fs/promises';
import {islandAtShell,atWorkbenchWithTwigs,atShoreWithRod,atCounterWithGoods,atAlder,atAlderWithShell,besideBed,atGarden,atBloom,atTree,atFullWorkbench,atCanGarden,atShoreCaught,atFruitRecipient,atFlowerRecipient,atDigSite,atFossilSite,atCedarwing,atAmbermoth,besideCollection,atOrchardHole,atCustomFlowerHole,atLandscapeCounter,atLandscapeSite,atBenchSite,atPlacedBench,atExpansionCounter,atStorageChest,atGardenStorageChest,atWildlifeChest,atMiraCounter,atMira,atMiraWithShell,atMiraWithTwig,atRockSite,atStoneCounter,atAxeWorkbench,atWoodSite,atWoodCounter,atLanternWorkbench,atFurnishedExpansionCounter,atCultivarParent,atCareLastShell,atFenceSite,atCopperwakeCounter,atCopperwakeChest} from './fixtures.mjs';
import {test,expect} from '@playwright/test';
const path=process.env.PAGES==='1'?'/clean-room-Animal-Crossing-New-Horizons-rust-OpenAI-ChatGPT-dot/':'/';
test('world loads and renders; keyboard movement and interaction work',async({page})=>{
 const errors=[];page.on('pageerror',e=>errors.push(e.message));
 await page.goto(path);
 await expect(page.locator('#ready')).toHaveText('Island ready');
 const canvas=page.locator('#world');
 await expect(canvas).toBeVisible();
 await page.waitForTimeout(250);
 const before=await canvas.evaluate(c=>c.toDataURL());
 await page.keyboard.down('d');await page.waitForTimeout(550);await page.keyboard.up('d');
 await page.waitForTimeout(350);
 const after=await canvas.evaluate(c=>c.toDataURL());
 expect(after).not.toBe(before);
 await page.waitForTimeout(350);
 expect(await canvas.evaluate(c=>c.toDataURL())).not.toBe('');
 await page.keyboard.press('e');await expect(page.locator('#message')).not.toHaveText('Take a stroll to the shore and look for shells.');
 expect(errors).toEqual([]);
 if(process.env.DRIFTWILLOW_SCREENSHOT)await page.screenshot({path:process.env.DRIFTWILLOW_SCREENSHOT});
});
test('touch viewport fits and presents movement affordances',async({browser})=>{
 const context=await browser.newContext({viewport:{width:390,height:844},hasTouch:true,isMobile:true});
 const page=await context.newPage();await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await expect(page.getByRole('button',{name:'Move north'})).toBeVisible();
 await page.getByRole('button',{name:'Interact'}).tap();
 expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBeLessThanOrEqual(390);
 await context.close();
});
test('local save survives reload, and a corrupt save is preserved',async({page})=>{
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.down('d');await page.waitForTimeout(400);await page.keyboard.up('d');
 await page.getByRole('button',{name:'Save island'}).click();
 await expect(page.locator('#message')).toHaveText('Island saved on this device.');
 const key='driftwillow:island:v1';
 const saved=await page.evaluate(k=>localStorage.getItem(k),key);
 expect(saved).toMatch(/^[0-9a-f]{5974}$/);
 await page.reload();await expect(page.locator('#message')).toHaveText('Welcome back to your island.');
 expect(await page.evaluate(k=>localStorage.getItem(k),key)).toBe(saved);
 await page.evaluate(k=>localStorage.setItem(k,'damaged'),key);
 await page.reload();await expect(page.getByRole('button',{name:'Replace damaged save'})).toBeVisible();
 await page.keyboard.down('d');await page.waitForTimeout(1100);await page.keyboard.up('d');
 expect(await page.evaluate(k=>localStorage.getItem(k),key)).toBe('damaged');
 await page.getByRole('button',{name:'Replace damaged save'}).click();
 expect(await page.evaluate(k=>localStorage.getItem(k),key)).toMatch(/^[0-9a-f]{5974}$/);
});
test('service worker caches the exact app and reloads offline with saved state',async({page,context})=>{
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.getByRole('button',{name:'Save island'}).click();
 await page.waitForFunction(()=>navigator.serviceWorker.controller!==null);
 const cacheNames=await page.evaluate(()=>caches.keys());expect(cacheNames.filter(x=>x.startsWith('driftwillow:'))).toHaveLength(1);
 await context.setOffline(true);await page.reload();
 await expect(page.locator('#ready')).toHaveText('Island ready');
 await expect(page.locator('#message')).toHaveText('Welcome back to your island.');
 await page.keyboard.down('d');await page.waitForTimeout(250);await page.keyboard.up('d');
 await page.getByRole('button',{name:'Save island'}).click();
 await expect(page.locator('#message')).toHaveText('Island saved on this device.');
 await context.setOffline(false);
});
test('three camera modes change the canvas and leave saved world position unchanged',async({page})=>{
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 const camera=page.getByRole('button',{name:/Change camera view/});
 const canvas=page.locator('#world');
 await page.waitForTimeout(100);
 const before=await canvas.evaluate(c=>c.toDataURL());
 await page.keyboard.press('c');await expect(camera).toHaveText('View: Vista');
 await page.waitForTimeout(100);expect(await canvas.evaluate(c=>c.toDataURL())).not.toBe(before);
 await camera.click();await expect(camera).toHaveText('View: Overhead');
 await camera.click();await expect(camera).toHaveText('View: Island');
 await page.getByRole('button',{name:'Save island'}).click();
 const saved=await page.evaluate(()=>localStorage.getItem('driftwillow:island:v1'));
 expect(saved.slice(16,32)).toBe('7440000074400000');
});
test('focus loss pauses, clears held keys, and needs fresh input after resume',async({page})=>{
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 const key='driftwillow:island:v1';
 const save=()=>page.evaluate(k=>localStorage.getItem(k),key);
 await page.keyboard.down('d');await page.waitForTimeout(240);
 await page.evaluate(()=>window.dispatchEvent(new Event('blur')));
 const resume=page.getByRole('button',{name:'Resume island'});
 await expect(resume).toBeVisible();
 const paused=await save();
 await page.waitForTimeout(300);expect(await save()).toBe(paused);
 await resume.click();await expect(resume).not.toBeVisible();
 await page.keyboard.down('d');await page.waitForTimeout(250);
 await page.keyboard.up('d');
 await page.getByRole('button',{name:'Save island'}).click();
 expect((await save()).slice(16,32)).toBe(paused.slice(16,32));
 await page.keyboard.down('d');await page.waitForTimeout(300);await page.keyboard.up('d');
 await page.getByRole('button',{name:'Save island'}).click();
 expect((await save()).slice(16,32)).not.toBe(paused.slice(16,32));
 await page.keyboard.press('Escape');await expect(resume).toBeVisible();
 await page.keyboard.press('Escape');await expect(resume).not.toBeVisible();
});

test('pickup collects a nearby real shell and persists it; interact does not collect',async({page})=>{
 const saved=await islandAtShell();
 await page.addInitScript(value=>localStorage.setItem('driftwillow:island:v1',value),saved);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('e');
 await expect(page.locator('#shells')).toHaveText('0');
 await page.keyboard.press('f');await expect(page.locator('#shells')).toHaveText('1');
 const changed=await page.evaluate(()=>localStorage.getItem('driftwillow:island:v1'));
 expect(changed).not.toBe(saved);
 await page.getByRole('button',{name:/Pick up/}).click();
 await expect(page.locator('#shells')).toHaveText('1');
});
test('pockets show twenty bounded slots, reflect actual pickup, and stop movement while open',async({page})=>{
 const saved=await islandAtShell();
 await page.addInitScript(value=>localStorage.setItem('driftwillow:island:v1',value),saved);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('f');await expect(page.locator('#shells')).toHaveText('1');
 await page.keyboard.press('i');
 const pockets=page.getByRole('dialog',{name:'Pockets'});
 await expect(pockets).toBeVisible();
 await expect(pockets.locator('.pocket-slot')).toHaveCount(20);
 await expect(pockets.locator('.occupied')).toHaveAttribute('aria-label','Slot 1: 1 shell');
 await expect(page.locator('#pocket-total')).toHaveText('1 / 20 slots · 1 shell');
 const key='driftwillow:island:v1';
 const before=await page.evaluate(k=>localStorage.getItem(k),key);
 await page.keyboard.down('d');await page.waitForTimeout(300);await page.keyboard.up('d');
 await page.keyboard.press('Escape');await expect(pockets).not.toBeVisible();
 await page.getByRole('button',{name:'Save island'}).click();
 expect((await page.evaluate(k=>localStorage.getItem(k),key)).slice(16,32)).toBe(before.slice(16,32));
});
test('minimap updates with real movement and toggles independently of camera',async({page})=>{
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 const map=page.locator('#minimap'),canvas=map.locator('canvas');
 await expect(map).toBeVisible();await expect(map.locator('figcaption')).toHaveText('You are in C3');
 const before=await canvas.evaluate(c=>c.toDataURL());
 await page.keyboard.down('a');await expect(map.locator('figcaption')).toHaveText('You are in B3');await page.keyboard.up('a');
 await expect(map.locator('figcaption')).toHaveText('You are in B3');
 expect(await canvas.evaluate(c=>c.toDataURL())).not.toBe(before);
 await page.keyboard.press('m');await expect(map).not.toBeVisible();
 await page.getByRole('button',{name:'Map',exact:true}).click();await expect(map).toBeVisible();
});
test('facing direction persists after walking north, release, save, and reload',async({page})=>{
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.down('w');await page.waitForTimeout(300);await page.keyboard.up('w');
 await page.getByRole('button',{name:'Save island'}).click();
 const read=()=>page.evaluate(()=>localStorage.getItem('driftwillow:island:v1'));
 const saved=await read();expect(saved.slice(32,36)).toBe('00ff');
 await page.reload();await expect(page.locator('#message')).toHaveText('Welcome back to your island.');
 await page.getByRole('button',{name:'Save island'}).click();
 expect((await read()).slice(32,36)).toBe('00ff');
});
test('idle and paused world canvas do not repaint; movement, camera, and resize invalidate',async({page})=>{
 await page.addInitScript(()=>{
  const real=CanvasRenderingContext2D.prototype.fillRect;window.worldPaints=0;
  CanvasRenderingContext2D.prototype.fillRect=function(...args){if(this.canvas.id==='world')window.worldPaints++;return real.apply(this,args);};
 });
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 const paints=()=>page.evaluate(()=>window.worldPaints);
 await expect.poll(paints).toBeGreaterThan(0);
 await page.waitForTimeout(100);const idle=await paints();
 await page.waitForTimeout(500);expect(await paints()).toBe(idle);
 await page.keyboard.down('d');await expect.poll(paints).toBeGreaterThan(idle);await page.keyboard.up('d');
 await page.keyboard.press('Escape');await expect(page.getByRole('button',{name:'Resume island'})).toBeVisible();
 await page.waitForTimeout(100);const paused=await paints();await page.waitForTimeout(300);expect(await paints()).toBe(paused);
 await page.setViewportSize({width:900,height:600});await expect.poll(paints).toBeGreaterThan(paused);
 await page.keyboard.press('Escape');const resumed=await paints();
 await page.keyboard.press('c');await expect.poll(paints).toBeGreaterThan(resumed);
});
test('starter twig pickup populates the correct pocket kind and survives page reload',async({page})=>{
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 // Move west toward the known starter twig, then collect within reach.
 await page.keyboard.down('a');await page.waitForTimeout(380);await page.keyboard.up('a');
 await page.keyboard.press('f');await expect(page.locator('#twigs')).toHaveText('1');
 await expect(page.locator('#shells')).toHaveText('0');
 await page.keyboard.press('i');await expect(page.locator('.occupied')).toHaveAttribute('aria-label','Slot 1: 1 twig');
 await page.keyboard.press('Escape');await page.reload();
 await expect(page.locator('#twigs')).toHaveText('1');
});
test('craft twig rod at cottage workbench, consume five twigs once, and persist tool',async({page})=>{
 const save=await atWorkbenchWithTwigs();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await expect(page.locator('#twigs')).toHaveText('5');
 await page.keyboard.press('e');const button=page.getByRole('button',{name:/Craft twig rod/});await expect(button).toBeVisible();
 await button.click();await expect(page.locator('#twigs')).toHaveText('0');await expect(page.locator('#message')).toHaveText('Your twig rod is ready!');
 await button.click();await expect(page.locator('#message')).toHaveText('You already have a twig rod.');
 await page.keyboard.press('i');await expect(page.locator('.occupied')).toHaveAttribute('aria-label','Slot 1: 1 twig rod');await page.keyboard.press('Escape');
 await page.reload();await expect(page.locator('#twigs')).toHaveText('0');
 await page.keyboard.press('i');await expect(page.locator('.occupied')).toHaveAttribute('aria-label','Slot 1: 1 twig rod');
});

test('equip crafted rod at shore, observe bite, retain fish and restore',async({page})=>{
 await page.clock.setFixedTime(new Date(2027,0,1,12,0));
 const save=await atShoreWithRod();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.getByRole('button',{name:'Equip rod'}).click();
 await expect(page.getByRole('button',{name:'Stow rod'})).toBeVisible();
 await page.keyboard.press('e');await expect(page.locator('#message')).toHaveText('Cast out. Watch for a bite.');
 await expect(page.locator('#message')).toHaveText('A bite! Reel in now.');
 await page.keyboard.press('e');await expect(page.locator('#message')).toHaveText('You caught a coastal silverfin!');
 await expect(page.locator('#fish-count')).toHaveText('1');await page.keyboard.press('r');await expect(page.getByRole('button',{name:'Equip rod'})).toBeVisible();
 await page.reload();await expect(page.locator('#fish-count')).toHaveText('1');await page.keyboard.press('i');await expect(page.locator('.occupied')).toHaveCount(2);await expect(page.getByLabel('Slot 2: 1 silverfin')).toBeVisible();await page.keyboard.press('Escape');
 await page.keyboard.press('j');await expect(page.locator('#journal-name')).toHaveText('Coastal silverfin');await expect(page.locator('#journal-count')).toHaveText('Caught: 1 · In pockets: 1');await expect(page.locator('#journal-art')).toBeVisible();
});
test('island clock uses browser local time across midnight',async({page})=>{
 await page.clock.install({time:new Date(2027,5,30,23,59,58)});
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await expect(page.locator('#island-clock')).toHaveText('Jun 30, 2027 · 23:59 · Summer · Night');
 await page.clock.fastForward(3000);
 await expect(page.locator('#island-clock')).toHaveText('Jul 1, 2027 · 00:00 · Summer · Night');
});
test('real clock transition changes sky and cottage lighting without moving the avatar',async({page})=>{
 await page.clock.install({time:new Date(2027,5,3,17,59,58)});
 await page.goto(path);await expect(page.locator('#island-clock')).toContainText('Day');
 const canvas=page.locator('#world');await page.clock.runFor(200);
 const before=await canvas.evaluate(c=>c.toDataURL());
 await page.clock.fastForward(3000);await expect(page.locator('#island-clock')).toContainText('Dusk');
 await page.clock.runFor(200);
 expect(await canvas.evaluate(c=>c.toDataURL())).not.toBe(before);
 await page.getByRole('button',{name:'Save island'}).click();
 expect((await page.evaluate(()=>localStorage.getItem('driftwillow:island:v1'))).slice(16,32)).toBe('7440000074400000');
});
test('seasonal terrain changes at a calendar boundary, preserving inventory and position',async({page})=>{
 await page.clock.install({time:new Date(2027,1,28,12,0,0)});
 await page.goto(path);await expect(page.locator('#island-clock')).toContainText('Winter');
 const canvas=page.locator('#world');await page.clock.runFor(150);
 const winter=await canvas.evaluate(c=>c.toDataURL());
 await page.clock.setSystemTime(new Date(2027,2,1,12,0,0));await page.clock.runFor(1500);
 await expect(page.locator('#island-clock')).toContainText('Spring');
 expect(await canvas.evaluate(c=>c.toDataURL())).not.toBe(winter);
 await expect(page.locator('#shells')).toHaveText('0');
});
test('simulated island weather changes deterministically across forecast intervals',async({page})=>{
 await page.clock.install({time:new Date(2027,0,1,0,0)});
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 const label=page.locator('#island-weather'),first=await label.textContent(),seen=new Set([first]);
 for(let n=1;n<=12;n++){
  await page.clock.setSystemTime(new Date(2027,0,1,n*3,0));await page.clock.runFor(1050);
  seen.add(await label.textContent());if(seen.size>1)break;
 }
 expect(seen.size).toBeGreaterThan(1);expect([...seen]).not.toContain('Rain');
 const state=await label.textContent();await page.reload();await expect(label).toHaveText(state);
});

test('undiscovered journal entry hides original fish art and pauses controls',async({page})=>{
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('j');const dialog=page.getByRole('dialog',{name:'Nature journal'});
 await expect(dialog).toBeVisible();await expect(page.locator('#journal-total')).toHaveText('0 / 3 species discovered');await expect(page.locator('#journal-art')).not.toBeVisible();
 await page.keyboard.down('d');await page.waitForTimeout(200);await page.keyboard.up('d');
 await page.keyboard.press('Escape');await page.getByRole('button',{name:'Save island'}).click();
 expect((await page.evaluate(()=>localStorage.getItem('driftwillow:island:v1'))).slice(16,32)).toBe('7440000074400000');
});

test('cottage drop-off sells collected shells and caught fish once, preserving coins and journal',async({page})=>{
 const saved=await atCounterWithGoods();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},saved);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await expect(page.locator('#shells')).toHaveText('1');await expect(page.locator('#fish-count')).toHaveText('1');
 await page.keyboard.press('e');await page.getByRole('button',{name:'Sell shell · 40'}).click();await expect(page.locator('#balance')).toHaveText('40');
 await page.getByRole('button',{name:'Sell silverfin · 120'}).click();await expect(page.locator('#balance')).toHaveText('160');
 await page.getByRole('button',{name:'Sell silverfin · 120'}).click();await expect(page.locator('#balance')).toHaveText('160');
 await page.reload();await expect(page.locator('#balance')).toHaveText('160');await expect(page.locator('#shells')).toHaveText('0');await expect(page.locator('#fish-count')).toHaveText('0');
 await page.keyboard.press('j');await expect(page.locator('#journal-count')).toHaveText('Caught: 1 · In pockets: 0');
});
test('compact touch notes retain feedback and expose all actions on demand',async({browser})=>{
 const context=await browser.newContext({viewport:{width:390,height:844},hasTouch:true,isMobile:true});
 const page=await context.newPage();await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 const toggle=page.getByRole('button',{name:'Show notes'});
 await expect(toggle).toBeVisible();await expect(toggle).toHaveAttribute('aria-expanded','false');
 await expect(page.getByRole('button',{name:'Save island'})).not.toBeVisible();
 await page.getByRole('button',{name:/Pick up/}).tap();await expect(page.locator('#message')).toHaveText('There is nothing loose within reach.');
 await toggle.tap();await expect(page.getByRole('button',{name:'Save island'})).toBeVisible();await expect(page.getByRole('button',{name:'Hide notes'})).toHaveAttribute('aria-expanded','true');
 await page.getByRole('button',{name:'Save island'}).tap();await expect(page.locator('#message')).toHaveText('Island saved on this device.');
 await page.getByRole('button',{name:'Hide notes'}).tap();await expect(page.locator('#message')).toBeVisible();await context.close();
});

test('real DW06 sold and retained shells survive offline 05:00 refresh, pickup and same-day reload',async({page,context})=>{
 const old=(await readFile(new URL('../tests/fixtures/v0.22-sold-retained.hex',import.meta.url),'utf8')).trim();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},old);
 await page.clock.install({time:new Date(2027,0,1,4,59,58)});
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await expect(page.locator('#shells')).toHaveText('1');await expect(page.locator('#balance')).toHaveText('40');
 await page.keyboard.press('f');await expect(page.locator('#shells')).toHaveText('1');
 await page.waitForFunction(()=>navigator.serviceWorker.controller!==null);
 await context.setOffline(true);
 await page.clock.fastForward(3000);await expect(page.locator('#message')).toContainText('new island day');
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await expect(page.locator('#shells')).toHaveText('1');
 await page.keyboard.press('f');await expect(page.locator('#shells')).toHaveText('2');
 await page.reload();await expect(page.locator('#shells')).toHaveText('2');await expect(page.locator('#balance')).toHaveText('40');
 await page.keyboard.press('f');await expect(page.locator('#shells')).toHaveText('2');
 await page.keyboard.press('j');await expect(page.locator('#journal-count')).toHaveText('Caught: 1 · In pockets: 1');
 await context.setOffline(false);
});
test('portable backup downloads, validates malformed input, and requires explicit restore',async({page})=>{
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.getByRole('button',{name:'Backup',exact:true}).click();
 const dialog=page.getByRole('dialog',{name:'Island backup'});await expect(dialog).toBeVisible();
 const downloaded=page.waitForEvent('download');await page.getByRole('button',{name:'Download island'}).click();const file=await downloaded;
 const raw=await readFile(await file.path());
 expect(file.suggestedFilename()).toBe('driftwillow-island.driftwillow');expect(raw.toString().trim()).toMatch(/^[0-9a-f]{5974}$/);
 await page.locator('#backup-input').setInputFiles({name:'bad.driftwillow',mimeType:'text/plain',buffer:Buffer.from('damaged')});
 await expect(page.locator('#backup-status')).toContainText('Invalid backup');await expect(page.getByRole('button',{name:'Replace current island'})).toBeDisabled();
 await page.getByRole('button',{name:'Close backup'}).click();
 await page.keyboard.down('d');await page.waitForTimeout(300);await page.keyboard.up('d');
 await page.getByRole('button',{name:'Save island'}).click();
 const before=await page.evaluate(()=>localStorage.getItem('driftwillow:island:v1'));expect(before.slice(16,32)).not.toBe('7440000074400000');
 await page.getByRole('button',{name:'Backup',exact:true}).click();
 await page.locator('#backup-input').setInputFiles({name:'island.driftwillow',mimeType:'text/plain',buffer:raw});
 const install=page.getByRole('button',{name:'Replace current island'});
 await expect(install).toBeEnabled();
 expect(await page.evaluate(()=>localStorage.getItem('driftwillow:island:v1'))).toBe(before);
 await install.click();await expect(dialog).not.toBeVisible();
 expect((await page.evaluate(()=>localStorage.getItem('driftwillow:island:v1'))).slice(16,32)).toBe('7440000074400000');
});
test('cross-client developed backup review cancels safely and accepts CRLF envelope',async({page})=>{
 const fixture=(await readFile(new URL('../tests/fixtures/dw54-developed-interchange.hex',import.meta.url),'utf8')).trim();
 await page.clock.install({time:new Date(2027,0,10,5,0)});
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.getByRole('button',{name:'Save island'}).click();
 const before=await page.evaluate(()=>localStorage.getItem('driftwillow:island:v1'));
 await page.getByRole('button',{name:'Backup',exact:true}).click();
 const input=page.locator('#backup-input'),install=page.getByRole('button',{name:'Replace current island'});
 await input.setInputFiles({name:'boundary.driftwillow',mimeType:'text/plain',buffer:Buffer.from('a'.repeat(8192)+'\r\n')});
 await expect(page.locator('#backup-status')).toContainText('Invalid backup');await expect(install).toBeDisabled();
 await input.setInputFiles({name:'oversize.driftwillow',mimeType:'text/plain',buffer:Buffer.from('a'.repeat(8195))});
 await expect(page.locator('#backup-status')).toContainText('No valid bounded backup');
 await input.setInputFiles({name:'mobile.driftwillow',mimeType:'text/plain',buffer:Buffer.from(fixture)});
 await expect(install).toBeEnabled();
 expect(await page.evaluate(()=>localStorage.getItem('driftwillow:island:v1'))).toBe(before);
 await page.getByRole('button',{name:'Close backup'}).click();
 expect(await page.evaluate(()=>localStorage.getItem('driftwillow:island:v1'))).toBe(before);
 await page.getByRole('button',{name:'Backup',exact:true}).click();
 await input.setInputFiles({name:'desktop.driftwillow',mimeType:'text/plain',buffer:Buffer.from(fixture+'\r\n')});
 await expect(install).toBeEnabled();await install.click();
 await expect(page.getByRole('dialog',{name:'Island backup'})).not.toBeVisible();
 await expect(page.locator('#balance')).toHaveText('80');
 await expect(page.locator('#shells')).toHaveText('1');
});
test('first original resident is reachable, talks in a modal, and reacts to daily context',async({page})=>{
 const save=await atAlder();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.install({time:new Date(2027,5,1,12,0)});
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('e');const talk=page.getByRole('dialog',{name:'Alder Finch'});await expect(talk).toBeVisible();
 const first=await page.locator('#resident-dialogue').textContent();expect(first.length).toBeGreaterThan(20);
 await page.keyboard.down('d');await page.clock.runFor(400);await page.keyboard.up('d');
 await page.getByRole('button',{name:'See you around!'}).click();
 await page.getByRole('button',{name:'Save island'}).click();const stored=await page.evaluate(()=>localStorage.getItem('driftwillow:island:v1'));
 expect(stored.slice(16,32)).toBe(save.slice(16,32));
});

test('daily Alder greeting is saved once, and the 05:00 return gains one new point',async({page})=>{
 const save=await atAlder();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.install({time:new Date(2027,5,1,4,59,58)});
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('e');await expect(page.locator('#resident-friendship')).toHaveText('Friendship: 1 / 100');
 await page.getByRole('button',{name:'See you around!'}).click();await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('e');await expect(page.locator('#resident-greeting')).toHaveText('You have already greeted Alder today.');
 await page.getByRole('button',{name:'See you around!'}).click();await page.clock.fastForward(3000);
 await page.keyboard.press('e');await expect(page.locator('#resident-friendship')).toHaveText('Friendship: 2 / 100');
 await page.getByRole('button',{name:'See you around!'}).click();await page.clock.setSystemTime(new Date(2027,5,1,4,0));await page.clock.runFor(1500);
 await page.keyboard.press('e');await expect(page.locator('#resident-friendship')).toHaveText('Friendship: 2 / 100');
});

test('explicit shell gift raises friendship once and preserves coin ledger through reload',async({page})=>{
 const save=await atAlderWithShell();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await expect(page.locator('#shells')).toHaveText('1');
 await page.keyboard.press('e');await expect(page.locator('#resident-friendship')).toHaveText('Friendship: 1 / 100');
 await page.getByRole('button',{name:'Give a shell'}).click();await expect(page.locator('#resident-friendship')).toHaveText('Friendship: 3 / 100');
 await page.getByRole('button',{name:'Give a shell'}).click();await expect(page.locator('#gift-feedback')).toContainText('One gift is plenty');
 await page.getByRole('button',{name:'See you around!'}).click();await page.reload();
 await expect(page.locator('#shells')).toHaveText('0');await expect(page.locator('#balance')).toHaveText('0');
 await page.keyboard.press('e');await expect(page.locator('#resident-friendship')).toHaveText('Friendship: 3 / 100');
});

test('night fishing discovers distinct moonstripe and persists pockets and journal',async({page})=>{
 const save=await atShoreWithRod();
 await page.clock.setFixedTime(new Date(2027,0,1,22,0));
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.getByRole('button',{name:'Equip rod'}).click();
 await page.keyboard.press('e');await expect(page.locator('#message')).toHaveText('Cast out. Watch for a bite.');
 await expect(page.locator('#message')).toHaveText('A bite! Reel in now.');
 await page.keyboard.press('e');await expect(page.locator('#message')).toHaveText('You caught a moonstripe!');
 await expect(page.locator('#fish-count')).toHaveText('1');
 await page.reload();await expect(page.locator('#fish-count')).toHaveText('1');
 await page.keyboard.press('i');await expect(page.getByLabel('Slot 2: 1 moonstripe')).toBeVisible();await page.keyboard.press('Escape');
 await page.keyboard.press('j');await expect(page.locator('#journal-total')).toHaveText('1 / 3 species discovered');await expect(page.locator('#moonstripe-name')).toHaveText('Moonstripe');await expect(page.locator('#moonstripe-count')).toHaveText('Caught: 1 · In pockets: 1');await expect(page.locator('#moonstripe-art')).toBeVisible();await expect(page.locator('#journal-art')).not.toBeVisible();
});

test('moonstripe sale uses its own ledger and preserves discovery',async({page})=>{
 const save=await atCounterWithGoods(true);
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('e');await page.getByRole('button',{name:'Sell silverfin · 120'}).click();await expect(page.locator('#balance')).toHaveText('0');
 await page.getByRole('button',{name:'Sell moonstripe · 180'}).click();await expect(page.locator('#balance')).toHaveText('180');await expect(page.locator('#fish-count')).toHaveText('0');
 await page.getByRole('button',{name:'Sell moonstripe · 180'}).click();await expect(page.locator('#balance')).toHaveText('180');
 await page.reload();await expect(page.locator('#balance')).toHaveText('180');
 await page.keyboard.press('j');await expect(page.locator('#moonstripe-count')).toHaveText('Caught: 1 · In pockets: 0');
});

test('cottage interior has separate movement, doorway exit, and unchanged outdoor save',async({page})=>{
 const save=await atWorkbenchWithTwigs();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('e');await expect(page.getByRole('button',{name:'Enter cottage'})).toBeVisible();
 await page.keyboard.press('e');await expect(page.locator('#scene-label')).toBeVisible();
 const canvas=page.locator('canvas').first();const entry=await canvas.evaluate(c=>c.toDataURL());
 await expect(page.locator('#minimap')).toBeHidden();await expect(page.locator('#camera')).toBeDisabled();
 await page.keyboard.down('w');await page.waitForTimeout(550);await page.keyboard.up('w');
 await expect.poll(()=>canvas.evaluate(c=>c.toDataURL())).not.toBe(entry);
 await page.keyboard.press('e');await expect(page.locator('#message')).toHaveText('Walk to the marked door to leave.');
 await page.keyboard.down('s');await page.waitForTimeout(850);await page.keyboard.up('s');await page.keyboard.press('e');
 await expect(page.locator('#scene-label')).not.toBeVisible();await expect(page.locator('#minimap')).toBeVisible();
 await page.getByRole('button',{name:'Save island'}).click();
 expect((await page.evaluate(()=>localStorage.getItem('driftwillow:island:v1'))).slice(16,36)).toBe(save.slice(16,36));
 await page.keyboard.press('e');await page.getByRole('button',{name:'Enter cottage'}).click();await expect(page.locator('#scene-label')).toBeVisible();
 await page.reload();await expect(page.locator('#scene-label')).toBeVisible();await expect(page.locator('#twigs')).toHaveText('5');
 await page.keyboard.press('e');await expect(page.locator('#scene-label')).not.toBeVisible();
});

test('indoor save restores exact position and facing after an offline reload',async({page,context})=>{
 const save=await atWorkbenchWithTwigs();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.evaluate(()=>navigator.serviceWorker.ready);await expect.poll(()=>page.evaluate(()=>!!navigator.serviceWorker.controller)).toBe(true);
 await page.keyboard.press('e');await page.keyboard.press('e');await expect(page.locator('#scene-label')).toBeVisible();
 await page.keyboard.down('w');await page.waitForTimeout(500);await page.keyboard.up('w');await page.getByRole('button',{name:'Save island'}).click();
 const saved=await page.evaluate(()=>localStorage.getItem('driftwillow:island:v1'));
 const interior=saved.slice(402,424);expect(interior.slice(0,2)).toBe('01');
 await context.setOffline(true);await page.reload();await expect(page.locator('#scene-label')).toBeVisible();
 await page.getByRole('button',{name:'Save island'}).click();
 expect((await page.evaluate(()=>localStorage.getItem('driftwillow:island:v1'))).slice(402,424)).toBe(interior);
 await page.keyboard.press('e');await expect(page.locator('#message')).toHaveText('Walk to the marked door to leave.');
});

test('cottage furniture arrangement redraws and survives an offline-style reload',async({page})=>{
 const save=await atWorkbenchWithTwigs();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('e');await page.keyboard.press('e');await expect(page.locator('#scene-label')).toBeVisible();
 const canvas=page.locator('canvas').first(),before=await canvas.evaluate(c=>c.toDataURL());
 await page.getByRole('button',{name:'Furniture: By the walls'}).click();await expect(page.getByRole('button',{name:'Furniture: Framed window'})).toBeVisible();
 await expect.poll(()=>canvas.evaluate(c=>c.toDataURL())).not.toBe(before);await page.reload();
 await expect(page.getByRole('button',{name:'Furniture: Framed window'})).toBeVisible();
 await page.keyboard.press('e');await expect(page.locator('#scene-label')).not.toBeVisible();
 await page.keyboard.press('e');await page.keyboard.press('e');await expect(page.getByRole('button',{name:'Furniture: Framed window'})).toBeVisible();
});

test('resting on a bed renders a resting avatar and movement stands up',async({page})=>{
 const save=await besideBed();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 const canvas=page.locator('#world'),before=await canvas.evaluate(c=>c.toDataURL());
 await page.keyboard.press('e');await expect(page.locator('#message')).toContainText('quiet rest');
 await expect.poll(()=>canvas.evaluate(c=>c.toDataURL())).not.toBe(before);
 await page.keyboard.down('s');await page.waitForTimeout(180);await page.keyboard.up('s');await expect(page.locator('#message')).toHaveText('You get back up.');
 await page.reload();await expect(page.locator('#scene-label')).toBeVisible();
});

test('garden plants and waters a dawnbell, then blooms only after the next 05:00',async({page})=>{
 const save=await atGarden();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.install({time:new Date(2027,5,4,4,59,58)});
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('e');await expect(page.locator('#message')).toContainText('seed is planted');
 await page.keyboard.press('e');await expect(page.locator('#message')).toContainText('Watered!');
 await page.keyboard.press('e');await expect(page.locator('#message')).toHaveText('Already watered today.');
 await page.clock.fastForward(3000);
 await page.keyboard.press('e');await expect(page.locator('#message')).toContainText('in bloom');
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('e');await expect(page.locator('#message')).toContainText('in bloom');
});

test('harvested dawnbell is kept in pockets and cannot be picked twice',async({page})=>{
 const save=await atBloom();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('f');await expect(page.locator('#message')).toHaveText('You picked a dawnbell!');
 await page.keyboard.press('f');await expect(page.locator('#message')).not.toHaveText('You picked a dawnbell!');
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('i');await expect(page.getByLabel('Slot 1: 1 dawnbell')).toBeVisible();
});
test('flower sale rewards 60 coins and does not sell twice',async({page})=>{
 const save=await atBloom(true);
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('e');await page.getByRole('button',{name:'Sell dawnbell · 60'}).click();
 await expect(page.locator('#balance')).toHaveText('60');
 await page.getByRole('button',{name:'Sell dawnbell · 60'}).click();await expect(page.locator('#balance')).toHaveText('60');
 await page.reload();await expect(page.locator('#balance')).toHaveText('60');
});

test('tree shaking drops a renewable branch, persists it, and limits harvesting per day',async({page})=>{
 const save=await atTree();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.install({time:new Date(2027,5,1,4,59,55)});
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('e');await expect(page.locator('#message')).toHaveText('A branch dropped! Use Pick up.');
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('e');await expect(page.locator('#message')).toHaveText('A branch is lying at the base.');
 await page.keyboard.press('f');await expect(page.locator('#twigs')).toHaveText('1');
 await page.keyboard.press('e');await expect(page.locator('#message')).toContainText('already gathered');
 await page.clock.fastForward(6000);await page.keyboard.press('e');await expect(page.locator('#message')).toContainText('branch dropped');
 await page.keyboard.press('f');await expect(page.locator('#twigs')).toHaveText('2');
});

test('rain naturally waters planted dawnbells and persists the observed moisture',async({page})=>{
 const save=await atGarden();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.install({time:new Date(2027,5,2,6,0,0)});
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await expect(page.locator('#island-weather')).toHaveText('Rain');
 await page.keyboard.press('e');await expect(page.locator('#message')).toContainText('seed is planted');
 await page.clock.fastForward(1500);await expect(page.locator('#message')).toHaveText('Rain watered 1 garden bed.');
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('e');await expect(page.locator('#message')).toHaveText('Already watered today.');
 await page.clock.setSystemTime(new Date(2027,5,3,5,0));await page.clock.runFor(1500);
 await page.keyboard.press('e');await expect(page.locator('#message')).toContainText('in bloom');
});

test('workbench previews capacity and craft never consumes materials when pockets are full',async({page})=>{
 const save=await atFullWorkbench();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('e');await expect(page.locator('#recipe-status')).toContainText('make room');
 await page.getByRole('button',{name:/Craft twig rod/}).click();await expect(page.locator('#message')).toContainText('Make room');
 await expect(page.locator('#twigs')).toHaveText('6');
 for(let i=0;i<10;i++)await page.getByRole('button',{name:'Sell shell · 40'}).click();
 await expect(page.locator('#recipe-status')).toContainText('ready');
 await page.getByRole('button',{name:/Craft twig rod/}).click();await expect(page.locator('#twigs')).toHaveText('1');
 await page.reload();await expect(page.locator('#twigs')).toHaveText('1');await expect(page.locator('#rod')).toBeVisible();
});

test('craft a watering can, preserve ownership, and water adjacent seedlings with one action',async({page})=>{
 const save=await atCanGarden();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,5,4,12,0));
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('t');await expect(page.getByRole('button',{name:'Stow watering can'})).toBeVisible();
 await page.keyboard.press('e');await expect(page.locator('#message')).toHaveText('Watered 2 garden beds.');
 await page.keyboard.press('e');await expect(page.locator('#message')).toContainText('unwatered sprouts');
 await page.reload();await expect(page.getByRole('button',{name:'Equip watering can'})).toBeVisible();
 await expect(page.locator('#twigs')).toHaveText('2');await page.keyboard.press('i');await expect(page.getByLabel('Slot 2: 1 watering can')).toBeVisible();
});
test('workbench crafts watering can with explicit three-twig receipt',async({page})=>{
 const save=await atWorkbenchWithTwigs();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('e');await expect(page.locator('#can-recipe-status')).toContainText('ready');
 await page.getByRole('button',{name:/Craft watering can/}).click();await expect(page.locator('#twigs')).toHaveText('2');await expect(page.locator('#message')).toContainText('watering can is ready');
 await page.getByRole('button',{name:/Craft watering can/}).click();await expect(page.locator('#twigs')).toHaveText('2');
});

test('context controls follow actual facing, hide stale workbench buttons, and update garden actions',async({page})=>{
 const save=await atWorkbenchWithTwigs();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await expect(page.locator('#context-hint')).toContainText('Cottage workbench');
 await page.keyboard.press('e');await expect(page.getByRole('button',{name:/Craft twig rod/})).toBeVisible();
 await page.keyboard.down('s');await page.waitForTimeout(300);await page.keyboard.up('s');
 await expect(page.getByRole('button',{name:/Craft twig rod/})).toBeHidden();
 await expect(page.locator('#context-hint')).not.toHaveText('E / A · Cottage workbench');
});
test('garden hint tells players how to plant, water, and wait',async({page})=>{
 const save=await atGarden();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,5,4,12,0));await page.goto(path);
 await expect(page.locator('#context-hint')).toContainText('Plant seed');await page.keyboard.press('e');
 await expect(page.locator('#context-hint')).toContainText('Water seedling');await page.keyboard.press('e');
 await expect(page.locator('#context-hint')).toContainText('Wait until 05:00');
});

test('keyboard and standard controller d-pad cycle owned tools once per fresh press',async({page})=>{
 const save=await atCanGarden();
 await page.addInitScript(value=>{
  if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);
  window.__dwPad=new Array(16).fill(false);
  Object.defineProperty(navigator,'getGamepads',{value:()=>[{id:'test standard gamepad',mapping:'standard',index:0,axes:[0,0,0,0],buttons:window.__dwPad.map(pressed=>({pressed}))}]});
 },save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('q');await expect(page.locator('#cycle-tool')).toContainText('Watering can');
 await page.keyboard.press('q');await expect(page.locator('#cycle-tool')).toContainText('Hands');
 await page.waitForTimeout(100);
 await page.evaluate(()=>window.__dwPad[15]=true);await expect(page.locator('#cycle-tool')).toContainText('Watering can');
 await page.waitForTimeout(120);await expect(page.locator('#cycle-tool')).toContainText('Watering can');
 await page.evaluate(()=>window.dispatchEvent(new Event('blur')));await page.getByRole('button',{name:'Resume island'}).click();
 await page.waitForTimeout(100);await expect(page.locator('#cycle-tool')).toContainText('Watering can');
 await page.evaluate(()=>window.__dwPad[15]=false);await page.waitForTimeout(100);
 await page.evaluate(()=>window.__dwPad[14]=true);await expect(page.locator('#cycle-tool')).toContainText('Hands');
});

test('return a silverfin to the sea from pockets without losing its journal or earning coins',async({page})=>{
 const save=await atShoreCaught();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('i');await page.getByRole('button',{name:'Release silverfin'}).click();
 await expect(page.locator('#release-status')).toContainText('Released!');await expect(page.getByRole('button',{name:'Release silverfin'})).toBeDisabled();
 await page.keyboard.press('Escape');await expect(page.locator('#balance')).toHaveText('0');
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('j');await expect(page.locator('#journal-count')).toHaveText('Caught: 1 · In pockets: 0');
});
test('fish release refuses inland and leaves inventory intact',async({page})=>{
 const save=await atCounterWithGoods();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('i');
 await page.getByRole('button',{name:'Release silverfin'}).click();await expect(page.locator('#release-status')).toContainText('Face the sea');
 await expect(page.locator('#pocket-total')).toContainText('1 silverfin');
});

test('sunpear trees drop fruit, preserve it across reload, and regrow after three forward days',async({page})=>{
 const save=await atTree(true);
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.install({time:new Date(2027,0,30,5,0)});
 await page.goto(path);await expect(page.locator('#context-hint')).toContainText('Shake for sunpear');
 await page.keyboard.press('e');await expect(page.locator('#message')).toContainText('sunpear dropped');
 await page.reload();await expect(page.locator('#context-hint')).toContainText('Pick up sunpear');
 await page.keyboard.press('f');await expect(page.locator('#message')).toHaveText('You picked a sunpear!');
 await page.clock.setSystemTime(new Date(2027,1,1,5,0));await page.clock.runFor(1500);
 await expect(page.locator('#context-hint')).not.toContainText('Shake for sunpear');
 await page.clock.setSystemTime(new Date(2027,1,2,5,0));await page.clock.runFor(1500);
 await expect(page.locator('#context-hint')).toContainText('Shake for sunpear');
 await page.keyboard.press('e');await page.keyboard.press('f');await page.keyboard.press('i');
 await expect(page.getByLabel('Slot 1: 2 sunpears')).toBeVisible();
});

test('sunpear sale is worth 100 coins and cannot be repeated',async({page})=>{
 const save=await atFruitRecipient();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('e');await page.getByRole('button',{name:'Sell sunpear · 100'}).click();await expect(page.locator('#balance')).toHaveText('100');
 await page.getByRole('button',{name:'Sell sunpear · 100'}).click();await expect(page.locator('#balance')).toHaveText('100');
 await page.reload();await expect(page.locator('#balance')).toHaveText('100');
});
test('sunpear gift raises friendship and shares the daily shell-gift limit',async({page})=>{
 const save=await atFruitRecipient(true);
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('e');
 await page.getByRole('button',{name:'Give a sunpear'}).click();await expect(page.locator('#resident-friendship')).toHaveText('Friendship: 4 / 100');
 await page.getByRole('button',{name:'Give a shell'}).click();await expect(page.locator('#gift-feedback')).toContainText('One gift is plenty');
 await page.getByRole('button',{name:'See you around!'}).click();await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('e');await expect(page.locator('#resident-friendship')).toHaveText('Friendship: 4 / 100');await expect(page.locator('#balance')).toHaveText('0');
});

test('optional 3D renderer draws the same controllable island and reuses static geometry on walking',async({page})=>{
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.getByRole('button',{name:'3D preview'}).click();
 const canvas=page.locator('#world-3d');await expect(canvas).toBeVisible();await expect(canvas).toHaveAttribute('data-renderer','webgl2');await expect(canvas).toHaveAttribute('data-draw-calls','2');
 const initial=await canvas.screenshot(),uploads=await canvas.getAttribute('data-geometry-uploads');
 await page.keyboard.down('d');await page.waitForTimeout(400);await page.keyboard.up('d');await page.waitForTimeout(150);
 expect(await canvas.screenshot()).not.toEqual(initial);expect(await canvas.getAttribute('data-geometry-uploads')).toBe(uploads);
 await page.getByRole('button',{name:'Use original view'}).click();await expect(canvas).toBeHidden();await expect(page.locator('#world')).toBeVisible();
});
test('3D preview has an original-view fallback if WebGL2 is unavailable',async({page})=>{
 await page.addInitScript(()=>{const original=HTMLCanvasElement.prototype.getContext;HTMLCanvasElement.prototype.getContext=function(type,...args){return type==='webgl2'?null:original.call(this,type,...args);};});
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.getByRole('button',{name:'3D preview'}).click();await expect(page.locator('#message')).toContainText('unavailable');
 await expect(page.locator('#world-3d')).toBeHidden();await expect(page.locator('#world')).toBeVisible();
});

test('3D fishing shows held tool and bobber without rebuilding island geometry',async({page})=>{
 const save=await atShoreWithRod();
 await page.addInitScript(value=>{
  if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);
  const original=HTMLCanvasElement.prototype.getContext;
  HTMLCanvasElement.prototype.getContext=function(type,opts){return original.call(this,type,type==='webgl2'?{...opts,preserveDrawingBuffer:true}:opts);};
 },save);
 await page.clock.setFixedTime(new Date(2027,0,1,12,0));
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.getByRole('button',{name:'3D preview'}).click();const canvas=page.locator('#world-3d');await expect(canvas).toHaveAttribute('data-draw-calls','2');
 const colors=await canvas.evaluate(c=>{const gl=c.getContext('webgl2'),p=new Uint8Array(4),s=new Set();for(let y=1;y<12;y++)for(let x=1;x<12;x++){gl.readPixels(Math.floor(x*c.width/12),Math.floor(y*c.height/12),1,1,gl.RGBA,gl.UNSIGNED_BYTE,p);s.add(p.join(','));}return s.size;});
 expect(colors).toBeGreaterThan(3);
 const uploads=await canvas.getAttribute('data-geometry-uploads');
 await page.keyboard.press('r');await expect(canvas).toHaveAttribute('data-actor-uploads','2');
 await page.keyboard.press('e');await expect(canvas).toHaveAttribute('data-draw-calls','3');expect(Number(await canvas.getAttribute('data-line-vertices'))).toBeGreaterThan(0);
 await expect(page.locator('#message')).toHaveText('A bite! Reel in now.');
 await page.keyboard.press('e');await expect(canvas).toHaveAttribute('data-draw-calls','2');await expect(page.locator('#fish-count')).toHaveText('1');
 expect(await canvas.getAttribute('data-geometry-uploads')).toBe(uploads);
});

test('3D daylight and weather change without uploading static geometry',async({page})=>{
 await page.clock.install({time:new Date(2027,0,1,12,0)});
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.getByRole('button',{name:'3D preview'}).click();
 const c=page.locator('#world-3d');await expect(c).toHaveAttribute('data-renderer','webgl2');
 const before=await c.screenshot(),uploads=await c.getAttribute('data-geometry-uploads');
 const initial=Number(await c.getAttribute('data-ambient'));
 await page.clock.setSystemTime(new Date(2027,0,1,23,0));await page.clock.runFor(1200);
 expect(Number(await c.getAttribute('data-ambient'))).toBeLessThan(initial);
 expect(await c.screenshot()).not.toEqual(before);
 expect(await c.getAttribute('data-geometry-uploads')).toBe(uploads);
 expect(['Clear','Cloudy','Rain','Snow'][Number(await c.getAttribute('data-weather'))]).toBe(await page.locator('#island-weather').textContent());
});

test('rod guidance reflects the same shoreline and facing requirement as casting',async({page})=>{
 const save=await atShoreWithRod();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('r');await expect(page.locator('#context-hint')).toContainText('Cast rod');
 await page.keyboard.down('w');await page.waitForTimeout(100);await page.keyboard.up('w');await expect(page.locator('#context-hint')).toHaveText('Face open water from the beach');
 await page.keyboard.press('e');await expect(page.locator('#message')).toHaveText('Stand on the beach or pier and face open water.');
 await page.keyboard.down('s');await page.waitForTimeout(100);await page.keyboard.up('s');await expect(page.locator('#context-hint')).toContainText('Cast rod');
});

test('home-grown dawnbell gift raises friendship without coins and persists',async({page})=>{
 const save=await atFlowerRecipient();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,2,12,0));
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('e');await page.getByRole('button',{name:'Give a dawnbell'}).click();
 await expect(page.locator('#gift-feedback')).toContainText('brighten my kitchen');
 await expect(page.locator('#resident-friendship')).toHaveText('Friendship: 5 / 100');
 await page.getByRole('button',{name:'Give a sunpear'}).click();await expect(page.locator('#gift-feedback')).toContainText('One gift is plenty');
 await page.keyboard.press('Escape');await expect(page.locator('#balance')).toHaveText('0');
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('e');await expect(page.locator('#resident-friendship')).toHaveText('Friendship: 5 / 100');
 await page.getByRole('button',{name:'Give a dawnbell'}).click();await expect(page.locator('#gift-feedback')).toContainText('One gift is plenty');
 await page.keyboard.press('Escape');await page.keyboard.press('i');await expect(page.locator('.occupied')).toHaveCount(0);
});

test('field guide reveals original finds and remembers gifted dawnbells',async({page})=>{
 const save=await atFlowerRecipient();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,2,12,0));
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('j');await expect(page.locator('#field-total')).toHaveText('1 / 6 kinds discovered');
 await expect(page.locator('#field-flower-art')).toBeVisible();await expect(page.locator('#field-flower-count')).toHaveText('Collected: 1 · In pockets: 1');
 await expect(page.locator('#field-fruit-art')).toBeHidden();await expect(page.locator('#field-shell-art')).toBeHidden();
 await page.keyboard.press('Escape');await page.keyboard.press('e');await page.getByRole('button',{name:'Give a dawnbell'}).click();
 await page.keyboard.press('Escape');await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('j');
 await expect(page.locator('#field-total')).toHaveText('1 / 6 kinds discovered');await expect(page.locator('#field-flower-count')).toHaveText('Collected: 1 · In pockets: 0');
});

test('real WebGL context loss preserves island and permits an explicit restored 3D retry',async({page})=>{
 const save=await atWorkbenchWithTwigs();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,1,12,0));
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.getByRole('button',{name:/Change camera view/}).click();
 await page.getByRole('button',{name:'3D preview'}).click();const c=page.locator('#world-3d');await expect(c).toHaveAttribute('data-renderer','webgl2');
 await page.getByRole('button',{name:'Save island'}).click();
 const before=await page.evaluate(()=>localStorage.getItem('driftwillow:island:v1'));
 await c.evaluate(el=>{const gl=el.getContext('webgl2'),ext=gl.getExtension('WEBGL_lose_context');if(!ext)throw Error('Test GPU must support simulated loss');window.__driftTestLoss=ext;ext.loseContext();});
 await expect(c).toBeHidden();await expect(page.locator('#world')).toBeVisible();
 await expect(page.getByRole('button',{name:'3D recovering…'})).toBeDisabled();
 await expect(page.locator('#twigs')).toHaveText('5');await expect(page.locator('#camera')).toContainText('Vista');
 expect(await page.evaluate(()=>localStorage.getItem('driftwillow:island:v1'))).toBe(before);
 await page.keyboard.down('s');await page.waitForTimeout(200);await page.keyboard.up('s');
 await page.getByRole('button',{name:'Save island'}).click();
 const moved=await page.evaluate(()=>localStorage.getItem('driftwillow:island:v1'));expect(moved).not.toBe(before);
 await page.evaluate(()=>window.__driftTestLoss.restoreContext());
 await expect(page.getByRole('button',{name:'3D preview'})).toBeEnabled();
 await page.getByRole('button',{name:'3D preview'}).click();await expect(c).toBeVisible();await expect(c).toHaveAttribute('data-geometry-uploads','1');
 await expect(page.locator('#twigs')).toHaveText('5');await expect(page.locator('#camera')).toContainText('Vista');
 expect(await page.evaluate(()=>localStorage.getItem('driftwillow:island:v1'))).toBe(moved);
});

test('workbench crafts twig shovel for four twigs and preserves a single tool slot',async({page})=>{
 const save=await atWorkbenchWithTwigs();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('e');await expect(page.locator('#shovel-recipe-status')).toContainText('ready · 4 twigs');
 await page.getByRole('button',{name:'Craft twig shovel (4 twigs)'}).click();await expect(page.locator('#twigs')).toHaveText('1');
 await page.keyboard.press('g');await expect(page.getByRole('button',{name:'Stow shovel'})).toBeVisible();
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await expect(page.getByRole('button',{name:'Equip shovel'})).toBeVisible();
 await page.keyboard.press('i');await expect(page.getByLabel('Slot 2: 1 twig shovel')).toBeVisible();
});
test('dig a grass hole, restore it, fill it, and clear holes next island day',async({page})=>{
 const save=await atDigSite();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.install({time:new Date(2027,0,1,12,0)});
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('g');await expect(page.locator('#context-hint')).toContainText('Dig a hole');
 await page.keyboard.press('e');await expect(page.locator('#context-hint')).toContainText('Fill hole');
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('g');await expect(page.locator('#context-hint')).toContainText('Fill hole');
 await page.keyboard.press('e');await expect(page.locator('#message')).toHaveText('Filled the hole.');
 await page.keyboard.press('e');await expect(page.locator('#context-hint')).toContainText('Fill hole');
 await page.clock.setSystemTime(new Date(2027,0,2,5,0));await page.clock.runFor(1200);
 await expect(page.locator('#context-hint')).toContainText('Dig a hole');
});

test('visible buried fossil excavates exactly once even after fill and reload',async({page})=>{
 const save=await atFossilSite();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,1,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('g');await expect(page.locator('#context-hint')).toContainText('Excavate buried find');
 await page.keyboard.press('e');await expect(page.locator('#message')).toHaveText('You excavated a fossil!');
 await page.keyboard.press('e');await expect(page.locator('#context-hint')).toContainText('Dig a hole');
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('g');
 await expect(page.locator('#context-hint')).toContainText('Dig a hole');await page.keyboard.press('e');
 await expect(page.locator('#message')).toHaveText('Dug a hole. Interact again to fill it.');
 await page.keyboard.press('i');await expect(page.getByLabel('Slot 3: 1 fossil')).toBeVisible();
});
test('excavated fossil sells once for 250 coins and remains absent after reload',async({page})=>{
 const save=await atFossilSite(true);
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,1,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('e');await page.getByRole('button',{name:'Sell fossil · 250'}).click();await expect(page.locator('#balance')).toHaveText('250');
 await page.getByRole('button',{name:'Sell fossil · 250'}).click();await expect(page.locator('#message')).toContainText('none of that item');
 await page.reload();await expect(page.locator('#balance')).toHaveText('250');await page.keyboard.press('i');await expect(page.getByLabel(/1 fossil/)).toHaveCount(0);
});

test('first fossil can be donated without coins, persists in the field guide, and cannot be sold',async({page})=>{
 const save=await atFossilSite(true);
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,1,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('e');await page.getByRole('button',{name:'Donate fossil'}).click();await expect(page.locator('#message')).toContainText('now in the island collection');
 await page.getByRole('button',{name:'Donate fossil'}).click();await expect(page.locator('#message')).toContainText('already in the collection');
 await page.getByRole('button',{name:'Sell fossil · 250'}).click();await expect(page.locator('#balance')).toHaveText('0');
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('j');
 await expect(page.locator('#field-fossil-name')).toHaveText('Spiral imprint fossil');await expect(page.locator('#field-fossil-art')).toBeVisible();
 await expect(page.locator('#field-fossil-count')).toHaveText('Collected: 1 · In pockets: 0');await expect(page.locator('#fossil-exhibit')).toHaveText('Island collection: on display');
});

test('stowing the shovel lets the explorer kick soil into a blocking hole',async({page})=>{
 const save=await atDigSite();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,1,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('g');await page.keyboard.press('e');await expect(page.locator('#context-hint')).toContainText('Fill hole');
 await page.keyboard.press('g');await expect(page.locator('#context-hint')).toContainText('Kick soil into hole');
 await page.keyboard.press('e');await expect(page.locator('#message')).toHaveText('Kicked soil back into the hole.');
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('g');await expect(page.locator('#context-hint')).toContainText('Dig a hole');
});

test('craft a twig net, equip with N, and preserve ownership in pockets',async({page})=>{
 const save=await atWorkbenchWithTwigs();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('e');await expect(page.locator('#net-recipe-status')).toContainText('ready · 5 twigs');
 await page.getByRole('button',{name:'Craft twig net (5 twigs)'}).click();await expect(page.locator('#twigs')).toHaveText('0');
 await page.keyboard.press('n');await expect(page.getByRole('button',{name:'Stow net'})).toBeVisible();
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await expect(page.getByRole('button',{name:'Equip net'})).toBeVisible();
 await page.keyboard.press('i');await expect(page.getByLabel('Slot 1: 1 twig net')).toBeVisible();
});
test('catch the facing cedarwing only once, retain it across reload, and sell it at the cottage',async({page})=>{
 const save=await atCedarwing();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,1,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('n');await expect(page.locator('#context-hint')).toContainText('Catch cedarwing');
 await page.keyboard.press('e');await expect(page.locator('#message')).toHaveText('Caught a cedarwing beetle!');
 await page.keyboard.press('e');await expect(page.locator('#message')).toHaveText('No beetle in reach.');
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('n');
 await expect(page.locator('#context-hint')).toContainText('Face a tree with an insect');await page.keyboard.press('i');await expect(page.getByLabel('Slot 2: 1 cedarwing')).toBeVisible();
});
test('sell a captured cedarwing once for 140 island coins',async({page})=>{
 const save=await atCedarwing(true);
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,1,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('e');await page.getByRole('button',{name:'Sell cedarwing · 140'}).click();await expect(page.locator('#balance')).toHaveText('140');
 await page.getByRole('button',{name:'Sell cedarwing · 140'}).click();await expect(page.locator('#message')).toContainText('none of that item');
 await page.reload();await expect(page.locator('#balance')).toHaveText('140');
});

test('cedarwing donation populates the persistent wildlife exhibit with no coins',async({page})=>{
 const save=await atCedarwing(true);
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,1,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('e');await page.getByRole('button',{name:'Donate cedarwing'}).click();await expect(page.locator('#message')).toContainText('now in the island collection');
 await page.getByRole('button',{name:'Donate cedarwing'}).click();await expect(page.locator('#message')).toContainText('already in the collection');
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await expect(page.locator('#balance')).toHaveText('0');
 await page.keyboard.press('j');await expect(page.locator('#field-insect-art')).toBeVisible();await expect(page.locator('#field-insect-count')).toHaveText('Collected: 1 · In pockets: 0');await expect(page.locator('#insect-exhibit')).toHaveText('Island collection: on display');
});
test('release a cedarwing outdoors and retain the lifetime nature entry',async({page})=>{
 const save=await atCedarwing(true);
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,1,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('i');await page.getByRole('button',{name:'Release cedarwing'}).click();await expect(page.locator('#release-insect-status')).toHaveText('Released! Your journal is unchanged.');
 await expect(page.getByLabel(/Slot .*1 cedarwing/)).toHaveCount(0);
 await page.keyboard.press('Escape');await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await expect(page.locator('#balance')).toHaveText('0');
 await page.keyboard.press('j');await expect(page.locator('#field-insect-count')).toHaveText('Collected: 1 · In pockets: 0');await expect(page.locator('#insect-exhibit')).toHaveText('Island collection: not donated');
});

test('running near a cedarwing frightens it and persists the empty perch without a capture',async({page})=>{
 const save=await atCedarwing();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,1,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('n');await expect(page.locator('#context-hint')).toContainText('Catch cedarwing');
 // Running in any available direction will scare a nearby beetle; pick
 // the direction opposite its saved facing vector so terrain cannot block.
 const bytes=Uint8Array.from(save.match(/../g),v=>parseInt(v,16)),fx=(bytes[16]<<24)>>24,fz=(bytes[17]<<24)>>24;
 const away=fx===1?'a':fx===-1?'d':fz===1?'w':'s';
 await page.keyboard.down('Shift');await page.keyboard.down(away);await page.waitForTimeout(100);await page.keyboard.up(away);await page.keyboard.up('Shift');
 await expect(page.locator('#message')).toContainText('cedarwing flew away');
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('j');
 await expect(page.locator('#field-insect-count')).toHaveText('Not yet discovered');
});

test('hold and release a net swing, with pause cancellation and no stale catch',async({page})=>{
 const save=await atCedarwing();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,1,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('n');await page.keyboard.down('e');await expect(page.locator('#action')).toHaveAttribute('data-net-aiming','true');
 await expect(page.locator('#message')).toContainText('Net raised');
 await page.keyboard.press('Escape');await page.keyboard.up('e');await expect(page.locator('#action')).toHaveAttribute('data-net-aiming','false');
 await page.getByRole('button',{name:'Resume island'}).click();
 await expect(page.locator('#context-hint')).toContainText('Catch cedarwing');
 await page.keyboard.down('e');await expect(page.locator('#action')).toHaveAttribute('data-net-aiming','true');
 await page.keyboard.up('e');await expect(page.locator('#message')).toHaveText('Caught a cedarwing beetle!');
 await expect(page.locator('#action')).toHaveAttribute('data-net-aiming','false');
});

test('gamepad net brace requires a fresh release, disconnect cancels without a catch',async({page})=>{
 const save=await atCedarwing();
 await page.addInitScript(value=>{
  if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);
  window.__dwConnected=true;window.__dwPad=new Array(16).fill(false);
  localStorage.setItem('driftwillow:controller-profile','standard');
  Object.defineProperty(navigator,'getGamepads',{value:()=>window.__dwConnected?[{id:'test standard pad',mapping:'standard',index:0,axes:[0,0,0,0],buttons:window.__dwPad.map(pressed=>({pressed}))}]:[]});
 },save);
 await page.clock.setFixedTime(new Date(2027,0,1,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('n');await page.waitForTimeout(100);await page.evaluate(()=>window.__dwPad[0]=true);
 await expect(page.locator('#action')).toHaveAttribute('data-net-aiming','true');
 await page.evaluate(()=>window.__dwConnected=false);await expect(page.locator('#action')).toHaveAttribute('data-net-aiming','false');
 await page.evaluate(()=>window.__dwConnected=true);await page.waitForTimeout(150);
 await expect(page.locator('#action')).toHaveAttribute('data-net-aiming','false');await expect(page.locator('#context-hint')).toContainText('Catch cedarwing');
 await page.evaluate(()=>window.__dwPad[0]=false);await page.waitForTimeout(100);await page.evaluate(()=>window.__dwPad[0]=true);
 await expect(page.locator('#action')).toHaveAttribute('data-net-aiming','true');await page.evaluate(()=>window.__dwPad[0]=false);
 await expect(page.locator('#message')).toHaveText('Caught a cedarwing beetle!');
});
test('3D net brace and strike have separate bounded actor updates',async({page})=>{
 const save=await atCedarwing();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.install({time:new Date(2027,0,1,12,0)});await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.getByRole('button',{name:'3D preview'}).click();const c=page.locator('#world-3d');await expect(c).toHaveAttribute('data-renderer','webgl2');
 await page.clock.pauseAt(new Date(await page.evaluate(()=>Date.now())+5000));
 await page.keyboard.press('n');await page.clock.runFor(100);const uploads=Number(await c.getAttribute('data-actor-uploads'));
 await page.keyboard.down('e');await page.clock.runFor(100);await expect(c).toHaveAttribute('data-actor-uploads',String(uploads+1));
 await page.keyboard.up('e');await page.clock.runFor(60);await expect(c).toHaveAttribute('data-actor-uploads',String(uploads+2));await expect(page.locator('#message')).toHaveText('Caught a cedarwing beetle!');
 await page.clock.runFor(250);await expect(c).toHaveAttribute('data-actor-uploads',String(uploads+3));await page.clock.runFor(250);
 await expect(c).toHaveAttribute('data-actor-uploads',String(uploads+3));
});

test('warm-season amber lantern moth has its own capture, journal and trade identity',async({page})=>{
 const save=await atAmbermoth();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,6,1,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('n');await expect(page.locator('#context-hint')).toContainText('Catch amber lantern moth');
 await page.keyboard.press('e');await expect(page.locator('#message')).toHaveText('Caught an amber lantern moth!');
 await page.keyboard.press('j');await expect(page.locator('#field-moth-count')).toHaveText('Collected: 1 · In pockets: 1');await expect(page.locator('#field-insect-count')).toHaveText('Not yet discovered');
 await page.keyboard.press('Escape');await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('i');
 await expect(page.getByLabel('Slot 2: 1 amber moth')).toBeVisible();
});
test('amber lantern moth sells for 210 coins independently of cedarwings',async({page})=>{
 const save=await atAmbermoth(true);
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,6,1,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('e');await page.getByRole('button',{name:'Sell cedarwing · 140'}).click();await expect(page.locator('#balance')).toHaveText('0');
 await page.getByRole('button',{name:'Sell amber moth · 210'}).click();await expect(page.locator('#balance')).toHaveText('210');
 await page.reload();await expect(page.locator('#balance')).toHaveText('210');
});

test('amber lantern moth donation is independent of the cedarwing exhibit',async({page})=>{
 const save=await atAmbermoth(true);
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,6,1,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('e');await page.getByRole('button',{name:'Donate amber moth'}).click();await expect(page.locator('#message')).toContainText('now in the island collection');
 await page.getByRole('button',{name:'Donate amber moth'}).click();await expect(page.locator('#message')).toContainText('already in the collection');
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await expect(page.locator('#balance')).toHaveText('0');
 await page.keyboard.press('j');await expect(page.locator('#moth-exhibit')).toHaveText('Island collection: on display');await expect(page.locator('#insect-exhibit')).toHaveText('Island collection: not donated');
});
test('amber moth release preserves its discovery without granting currency',async({page})=>{
 const save=await atAmbermoth(true);
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,6,1,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('i');await page.getByRole('button',{name:'Release amber moth'}).click();await expect(page.locator('#release-insect-status')).toHaveText('Released! Your journal is unchanged.');
 await page.keyboard.press('Escape');await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('j');
 await expect(page.locator('#field-moth-count')).toHaveText('Collected: 1 · In pockets: 0');await expect(page.locator('#moth-exhibit')).toHaveText('Island collection: not donated');
});

for(const [night,name,exhibit,other]of [[false,'silverfin','silverfin-exhibit','moonstripe-exhibit'],[true,'moonstripe','moonstripe-exhibit','silverfin-exhibit']]){
 test('donate '+name+' permanently without currency or affecting the other fish exhibit',async({page})=>{
  const save=await atCounterWithGoods(night);
  await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
  await page.clock.setFixedTime(new Date(2027,0,1,night?22:12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
  await page.keyboard.press('e');await page.getByRole('button',{name:'Donate '+name}).click();await expect(page.locator('#message')).toContainText('now in the island collection');
  await page.getByRole('button',{name:'Donate '+name}).click();await expect(page.locator('#message')).toContainText('already in the collection');
  await page.getByRole('button',{name:new RegExp('Sell '+name+' ·')}).click();await expect(page.locator('#balance')).toHaveText('0');
  await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('j');
  await expect(page.locator('#'+exhibit)).toHaveText('Island collection: on display');await expect(page.locator('#'+other)).toHaveText('Island collection: not donated');
 });
}

test('collection cabinet displays only donated specimens and empty spaces',async({page})=>{
 const save=await besideCollection();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await expect(page.locator('#context-hint')).toContainText('View collection cabinet');
 await page.keyboard.press('e');const cabinet=page.getByRole('dialog',{name:'Island collection cabinet'});await expect(cabinet).toBeVisible();await expect(page.locator('#collection-total')).toHaveText('1 / 6 exhibits donated');
 await expect(cabinet.getByRole('img',{name:'Original coastal silverfin illustration'})).toBeVisible();await expect(cabinet.locator('.empty-exhibit')).toHaveCount(5);
 await page.keyboard.press('Escape');await expect(cabinet).toBeHidden();await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('e');
 await expect(page.locator('#collection-total')).toHaveText('1 / 6 exhibits donated');
});
test('empty collection can be reviewed from cottage counter',async({page})=>{
 const save=await atWorkbenchWithTwigs();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('e');
 await page.getByRole('button',{name:'View island collection'}).click();await expect(page.locator('#collection-total')).toHaveText('0 / 6 exhibits donated');await expect(page.locator('.empty-exhibit')).toHaveCount(6);
});

test('review a mixed inventory sale and confirm only selected finds',async({page})=>{
 const save=await atCounterWithGoods(false);
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,1,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('e');
 await page.getByRole('button',{name:'Review bulk sale'}).click();await expect(page.getByRole('button',{name:'Confirm selected sale'})).toBeDisabled();
 await page.getByLabel('Silverfin · 1').check();await expect(page.locator('#sale-total')).toHaveText('120 island coins');await expect(page.locator('#balance')).toHaveText('0');
 await page.getByRole('button',{name:'Confirm selected sale'}).click();await expect(page.locator('#balance')).toHaveText('120');await expect(page.locator('#shells')).toHaveText('1');
 await page.getByRole('button',{name:'Review bulk sale'}).click();await page.getByLabel('Shells · 1').check();await expect(page.locator('#sale-total')).toHaveText('40 island coins');
 await page.getByRole('button',{name:'Confirm selected sale'}).click();await expect(page.locator('#balance')).toHaveText('160');
 await page.reload();await expect(page.locator('#balance')).toHaveText('160');await page.keyboard.press('i');await expect(page.getByLabel('Slot 1: 1 twig rod')).toBeVisible();
});

test('plant a sunpear from pockets, preserve sapling on reload, harvest after three days',async({page})=>{
 const save=await atOrchardHole();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.install({time:new Date(2027,0,1,12,0)});await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('i');await page.getByRole('button',{name:'Plant sunpear'}).click();await expect(page.locator('#plant-status')).toContainText('Sunpear planted');
 await page.keyboard.press('Escape');await expect(page.locator('#context-hint')).toContainText('Young sunpear tree');
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await expect(page.locator('#context-hint')).toContainText('Young sunpear tree');
 await page.clock.setSystemTime(new Date(2027,0,3,5,0));await page.clock.runFor(1200);await expect(page.locator('#context-hint')).toContainText('Young sunpear tree');
 await page.clock.setSystemTime(new Date(2027,0,4,5,0));await page.clock.runFor(1200);await expect(page.locator('#context-hint')).toContainText('Shake for sunpear');
 await page.keyboard.press('e');await expect(page.locator('#message')).toContainText('sunpear dropped');await page.keyboard.press('f');await expect(page.locator('#message')).toHaveText('You picked a sunpear!');
});

test('lift a young sunpear with a shovel and replant it without using another fruit',async({page})=>{
 const save=await atOrchardHole();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.install({time:new Date(2027,0,1,12,0)});await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('i');await page.getByRole('button',{name:'Plant sunpear'}).click();await page.keyboard.press('Escape');
 await page.clock.setSystemTime(new Date(2027,0,2,5,0));await page.clock.runFor(1200);
 await page.keyboard.press('g');await expect(page.locator('#context-hint')).toContainText('Lift young tree');
 await page.keyboard.press('e');await expect(page.locator('#message')).toContainText('Lifted the young sunpear');
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('i');await expect(page.getByLabel(/1 potted sapling/)).toBeVisible();
 await page.getByRole('button',{name:'Replant sapling'}).click();await expect(page.locator('#plant-status')).toContainText('original growth stage');await page.keyboard.press('Escape');
 await page.clock.setSystemTime(new Date(2027,0,4,5,0));await page.clock.runFor(1200);await expect(page.locator('#context-hint')).toContainText('Shake for sunpear');
});

test('plant a custom dawnbell bed anywhere valid and harvest after watering',async({page})=>{
 const save=await atCustomFlowerHole();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.install({time:new Date(2027,0,2,12,0)});await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('i');await page.getByRole('button',{name:'Plant dawnbell bed'}).click();await expect(page.locator('#plant-status')).toContainText('Planted a dawnbell bed');
 await page.keyboard.press('Escape');await expect(page.locator('#context-hint')).toContainText('Water seedling');
 await page.keyboard.press('e');await expect(page.locator('#context-hint')).toContainText('Wait until 05:00');
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await page.clock.setSystemTime(new Date(2027,0,3,5,0));await page.clock.runFor(1200);
 await expect(page.locator('#context-hint')).toContainText('Harvest dawnbell');await page.keyboard.press('f');await expect(page.locator('#message')).toHaveText('You picked a dawnbell!');
 await expect(page.locator('#context-hint')).toContainText('Plant seed');
});

test('shovel cannot remove a living custom bed but clears it after harvest',async({page})=>{
 const save=await atCustomFlowerHole();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.install({time:new Date(2027,0,2,12,0)});await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('i');await page.getByRole('button',{name:'Plant dawnbell bed'}).click();await page.keyboard.press('Escape');
 await page.keyboard.press('g');await expect(page.locator('#context-hint')).toContainText('Harvest flower before removing bed');await page.keyboard.press('e');await expect(page.locator('#message')).toContainText('Harvest the living flower');
 await page.keyboard.press('g');await page.keyboard.press('e');await page.clock.setSystemTime(new Date(2027,0,3,5,0));await page.clock.runFor(1200);
 await page.keyboard.press('f');await page.keyboard.press('g');await expect(page.locator('#context-hint')).toContainText('Remove empty bed');await page.keyboard.press('e');await expect(page.locator('#message')).toHaveText('Removed the empty flower bed.');
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('g');await expect(page.locator('#context-hint')).toContainText('Dig a hole');
});

test('buy a landscape permit with genuinely earned coins exactly once',async({page})=>{
 const save=await atLandscapeCounter();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,1,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await expect(page.locator('#balance')).toHaveText('340');
 await page.keyboard.press('e');await page.getByRole('button',{name:'Landscape permit · 300'}).click();await expect(page.locator('#balance')).toHaveText('40');
 await page.getByRole('button',{name:'Landscape permit owned'}).click();await expect(page.locator('#balance')).toHaveText('40');
 await page.reload();await expect(page.locator('#balance')).toHaveText('40');await expect(page.getByRole('button',{name:'Landscape paths · P'})).toBeVisible();
});
test('lay and erase a persistent packed-earth path in landscape mode',async({page})=>{
 const save=await atLandscapeSite();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('p');
 await expect(page.locator('#context-hint')).toContainText('Lay path');await page.keyboard.press('e');await expect(page.locator('#context-hint')).toContainText('Erase path');
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('p');await expect(page.locator('#context-hint')).toContainText('Erase path');
 await page.keyboard.press('e');await expect(page.locator('#message')).toHaveText('Restored grass.');
});

test('replace packed earth with flagstone and boardwalk, then erase the selected tile',async({page})=>{
 const save=await atLandscapeSite();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('p');await page.keyboard.press('e');
 await page.keyboard.press('k');await expect(page.locator('#path-material')).toContainText('Flagstone');await expect(page.locator('#context-hint')).toContainText('Replace path material');
 await page.keyboard.press('e');await expect(page.locator('#context-hint')).toContainText('Erase path');
 await page.getByRole('button',{name:/Material: Flagstone/}).click();await expect(page.locator('#path-material')).toContainText('Boardwalk');await page.keyboard.press('e');
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('p');
 await expect(page.locator('#context-hint')).toContainText('Replace path material');await page.keyboard.press('k');await page.keyboard.press('k');
 await expect(page.locator('#context-hint')).toContainText('Erase path');await page.keyboard.press('e');await expect(page.locator('#message')).toHaveText('Restored grass.');
});

test('north-up minimap updates path edits once and preserves the cached terrain while walking',async({page})=>{
 const save=await atLandscapeSite();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,1,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 const map=page.locator('#minimap canvas');await expect(map).toHaveAttribute('data-terrain-builds','1');await page.keyboard.press('p');await page.keyboard.press('e');
 await expect(map).toHaveAttribute('data-path-tiles','1');await expect(map).toHaveAttribute('data-terrain-builds','2');
 await expect(page.locator('#landscape-map-summary')).toContainText('1 path tile');await page.keyboard.press('p');
 await page.keyboard.down('s');await page.waitForTimeout(250);await page.keyboard.up('s');await expect(map).toHaveAttribute('data-terrain-builds','2');
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await expect(map).toHaveAttribute('data-path-tiles','1');
});
test('island atlas identifies landmarks and pauses movement until closed',async({page})=>{
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.getByRole('button',{name:'Save island'}).click();
 const before=await page.evaluate(()=>localStorage.getItem('driftwillow:island:v1'));
 await page.getByRole('button',{name:'Island atlas',exact:true}).click();
 const dialog=page.getByRole('dialog',{name:'Island atlas'}),canvas=dialog.locator('canvas');
 await expect(dialog).toBeVisible();await expect(dialog.locator('figcaption')).toHaveText('You are in C3');
 await canvas.click({position:{x:5,y:5}});await expect(dialog.locator('#atlas-detail')).toHaveText('A1 · Open sea');
 await canvas.press('ArrowRight');await expect(dialog.locator('#atlas-detail')).toHaveText('A1 · Open sea');
 const b=await canvas.boundingBox();await canvas.click({position:{x:b.width*13.5/32,y:b.height*13.5/32}});await expect(dialog.locator('#atlas-detail')).toHaveText('B2 · Your cottage');
 await page.keyboard.down('d');await page.waitForTimeout(120);await page.keyboard.up('d');await page.keyboard.press('Escape');await expect(dialog).not.toBeVisible();
 await page.getByRole('button',{name:'Save island'}).click();
 expect((await page.evaluate(()=>localStorage.getItem('driftwillow:island:v1'))).slice(16,32)).toBe(before.slice(16,32));
});

test('purchase a cedar bench once with earned coins and preserve its pocket slot',async({page})=>{
 const save=await atLandscapeCounter();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('e');
 await page.getByRole('button',{name:'Cedar bench · 200'}).click();await expect(page.locator('#balance')).toHaveText('140');
 await page.getByRole('button',{name:'Cedar bench owned'}).click();await expect(page.locator('#balance')).toHaveText('140');
 await page.keyboard.press('i');await expect(page.getByRole('dialog',{name:'Pockets'}).locator('.occupied')).not.toHaveCount(0);
 await expect(page.locator('#pocket-total')).toContainText('Cedar bench');await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('i');await expect(page.locator('#pocket-total')).toContainText('Cedar bench');
});
test('place cedar bench from pockets, show it on atlas, and preserve it after reload',async({page})=>{
 const save=await atBenchSite();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('i');
 await page.getByRole('button',{name:'Place cedar bench'}).click();await expect(page.locator('#bench-status')).toHaveText('Cedar bench placed on the island.');
 await expect(page.locator('#pocket-total')).not.toContainText('Cedar bench');await page.keyboard.press('Escape');
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await page.getByRole('button',{name:'Island atlas',exact:true}).click();
 const canvas=page.getByRole('dialog',{name:'Island atlas'}).locator('canvas'),b=await canvas.boundingBox();
 await canvas.click({position:{x:b.width*16.5/32,y:b.height*15.5/32}});await expect(page.locator('#atlas-detail')).toContainText('Cedar bench');
});

test('pick up a placed cedar bench while facing it, without refund or duplication',async({page})=>{
 const save=await atPlacedBench();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await expect(page.locator('#context-hint')).toContainText('Pick up cedar bench');await page.keyboard.press('f');
 await expect(page.locator('#message')).toHaveText('Cedar bench returned to pockets.');await expect(page.locator('#balance')).toHaveText('140');
 await page.keyboard.press('i');await expect(page.locator('#pocket-total')).toContainText('Cedar bench');
 await page.getByRole('button',{name:'Place cedar bench'}).click();await expect(page.locator('#bench-status')).toContainText('placed');
 await page.keyboard.press('Escape');await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await expect(page.locator('#context-hint')).toContainText('Pick up cedar bench');
 await page.keyboard.press('f');await page.keyboard.press('i');await expect(page.locator('[aria-label*="1 cedar bench"]')).toHaveCount(1);
});

test('turn cedar bench through four directions with exact reload and atlas orientation',async({page})=>{
 const save=await atPlacedBench();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await expect(page.locator('#context-hint')).toContainText('Turn bench');
 for(const direction of ['west','north','east','south','west']){await page.keyboard.press('e');await expect(page.locator('#message')).toContainText(direction);}
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await page.getByRole('button',{name:'Island atlas',exact:true}).click();
 const canvas=page.getByRole('dialog',{name:'Island atlas'}).locator('canvas'),b=await canvas.boundingBox();await canvas.click({position:{x:b.width*16.5/32,y:b.height*15.5/32}});await expect(page.locator('#atlas-detail')).toContainText('Cedar bench facing west');
});

test('walk into the front of a bench to sit, then stand by walking away',async({page})=>{
 const save=await atPlacedBench();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.down('w');await expect(page.locator('#context-hint')).toContainText('Stand up or move away');await page.keyboard.up('w');
 await expect(page.locator('#message')).toContainText('sit for a moment');await page.keyboard.down('s');await expect(page.locator('#message')).toHaveText('You get back up.');await page.keyboard.up('s');
});

test('earned cottage expansion gives actual larger floor space and a new exit anchor',async({page})=>{
 const save=await atExpansionCounter();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,1,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await expect(page.locator('#balance')).toHaveText('580');
 await page.keyboard.press('e');await page.getByRole('button',{name:'Expand cottage · 500'}).click();await expect(page.locator('#balance')).toHaveText('80');
 await page.getByRole('button',{name:'Cottage expanded'}).click();await expect(page.locator('#balance')).toHaveText('80');
 await page.getByRole('button',{name:'Enter cottage'}).click();await expect(page.locator('#scene-label')).toContainText('8 × 7');await expect(page.locator('#context-hint')).toContainText('Leave cottage');
 await page.keyboard.down('d');await page.waitForTimeout(850);await page.keyboard.up('d');await page.getByRole('button',{name:'Save island'}).click();
 await page.reload();await expect(page.locator('#scene-label')).toContainText('8 × 7');await expect(page.locator('#balance')).toHaveText('80');
 const raw=await page.evaluate(()=>localStorage.getItem('driftwillow:island:v1'));const bytes=Buffer.from(raw,'hex');
 // Room-coordinate fields are verified separately through the shared engine ABI.
 await expect(page.locator('#context-hint')).not.toContainText('Leave cottage');
 expect(bytes.subarray(0,4).toString()).toBe('DW73');
});
test('3D bench seating changes the actor without rebuilding static terrain',async({page})=>{
 const save=await atPlacedBench();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await page.getByRole('button',{name:'3D preview'}).click();
 const canvas=page.locator('canvas[data-renderer="webgl2"]');await expect(canvas).toHaveAttribute('data-seated','false');
 const uploads=await canvas.getAttribute('data-geometry-uploads'),actors=Number(await canvas.getAttribute('data-actor-uploads'));
 await page.keyboard.down('w');await expect(canvas).toHaveAttribute('data-seated','true');await page.keyboard.up('w');
 await expect(canvas).toHaveAttribute('data-geometry-uploads',uploads);expect(Number(await canvas.getAttribute('data-actor-uploads'))).toBe(actors+1);
 await page.keyboard.press('e');await expect(canvas).toHaveAttribute('data-seated','false');await expect(canvas).toHaveAttribute('data-geometry-uploads',uploads);
});

test('home chest stores and withdraws real harvested shells across reload',async({page})=>{
 const save=await atStorageChest();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await expect(page.locator('#context-hint')).toContainText('Open home storage');
 await page.keyboard.press('e');const dialog=page.getByRole('dialog',{name:'Home storage'});
 await expect(dialog).toBeVisible();await expect(dialog.locator('#storage-shells')).toHaveText('Pockets: 1 · Chest: 0');
 await dialog.getByRole('button',{name:'Store 10 shells'}).click();await expect(dialog.locator('#storage-feedback')).toContainText('Not enough');
 await dialog.getByRole('button',{name:'Store 1 shell',exact:true}).click();await expect(dialog.locator('#storage-shells')).toHaveText('Pockets: 0 · Chest: 1');
 await expect(dialog.locator('#storage-capacity')).toHaveText('1 / 100 items stored');await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('e');await expect(dialog.locator('#storage-shells')).toHaveText('Pockets: 0 · Chest: 1');await dialog.getByRole('button',{name:'Take 1 shell',exact:true}).click();
 await expect(dialog.locator('#storage-shells')).toHaveText('Pockets: 1 · Chest: 0');await page.keyboard.press('Escape');await expect(dialog).toBeHidden();await expect(page.locator('#balance')).toHaveText('80');
});

test('garden chest retains harvested dawnbells and sunpears across reload',async({page})=>{
 const save=await atGardenStorageChest();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,2,5,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('e');const dialog=page.getByRole('dialog',{name:'Home storage'});
 await expect(dialog.locator('#storage-flowers')).toHaveText('Pockets: 1 · Chest: 0');await expect(dialog.locator('#storage-fruit')).toHaveText('Pockets: 1 · Chest: 0');
 await dialog.getByRole('button',{name:'Store 1 dawnbell',exact:true}).click();await dialog.getByRole('button',{name:'Store 1 sunpear',exact:true}).click();await expect(dialog.locator('#storage-capacity')).toHaveText('2 / 100 items stored');
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('e');await expect(dialog.locator('#storage-flowers')).toHaveText('Pockets: 0 · Chest: 1');await expect(dialog.locator('#storage-fruit')).toHaveText('Pockets: 0 · Chest: 1');
 await dialog.getByRole('button',{name:'Take 1 dawnbell',exact:true}).click();await dialog.getByRole('button',{name:'Take 1 sunpear',exact:true}).click();await expect(dialog.locator('#storage-capacity')).toHaveText('0 / 100 items stored');
});

test('wildlife storage keeps each fish species separate through reload',async({page})=>{
 const save=await atWildlifeChest();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,1,22,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('e');const dialog=page.getByRole('dialog',{name:'Home storage'});
 await dialog.getByText('Wildlife and fossils',{exact:true}).click();await expect(dialog.locator('#storage-fish')).toHaveText('Pockets: 1 · Chest: 0');await expect(dialog.locator('#storage-moonstripe')).toHaveText('Pockets: 1 · Chest: 0');
 await dialog.getByRole('button',{name:'Store 1 silverfin',exact:true}).click();await dialog.getByRole('button',{name:'Store 1 moonstripe',exact:true}).click();await expect(dialog.locator('#storage-capacity')).toHaveText('2 / 100 items stored');await page.reload();
 await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('e');await dialog.getByText('Wildlife and fossils',{exact:true}).click();await expect(dialog.locator('#storage-fish')).toHaveText('Pockets: 0 · Chest: 1');await expect(dialog.locator('#storage-moonstripe')).toHaveText('Pockets: 0 · Chest: 1');
 await dialog.getByRole('button',{name:'Take 1 silverfin',exact:true}).click();await expect(dialog.locator('#storage-capacity')).toHaveText('1 / 100 items stored');
});

test('purchase and cycle original home decor palettes with visual redraw and persistence',async({page})=>{
 const save=await atExpansionCounter();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('e');await page.getByRole('button',{name:'Home decor kit · 180'}).click();await expect(page.locator('#balance')).toHaveText('400');
 await page.getByRole('button',{name:'Home decor kit owned'}).click();await expect(page.locator('#balance')).toHaveText('400');await page.getByRole('button',{name:'Enter cottage'}).click();
 const canvas=page.locator('canvas').first(),before=await canvas.evaluate(c=>c.toDataURL());await page.getByRole('button',{name:'Wallpaper: Original'}).click();await expect(page.getByRole('button',{name:'Wallpaper: Sea glass'})).toBeVisible();
 await expect.poll(()=>canvas.evaluate(c=>c.toDataURL())).not.toBe(before);await page.getByRole('button',{name:'Wallpaper: Sea glass'}).click();await expect(page.getByRole('button',{name:'Wallpaper: Evening ochre'})).toBeVisible();
 await page.reload();await expect(page.getByRole('button',{name:'Wallpaper: Evening ochre'})).toBeVisible();await expect(page.locator('#balance')).toHaveText('400');
});

test('invite a second original neighbor after cottage expansion and locate her on atlas',async({page})=>{
 const save=await atMiraCounter();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('e');await page.getByRole('button',{name:'Invite Mira Sedge'}).click();await expect(page.locator('#message')).toContainText('Mira Sedge has arrived');
 await page.getByRole('button',{name:'Mira lives here'}).click();await expect(page.locator('#balance')).toHaveText('80');await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.getByRole('button',{name:'Island atlas',exact:true}).click();const canvas=page.getByRole('dialog',{name:'Island atlas'}).locator('canvas'),b=await canvas.boundingBox();
 await canvas.click({position:{x:b.width*20.5/32,y:b.height*14.5/32}});await expect(page.locator('#atlas-detail')).toContainText('Mira Sedge');
});
test('Mira has independent daily friendship, contextual dialogue, and reload history',async({page})=>{
 const save=await atMira();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,1,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await expect(page.locator('#context-hint')).toContainText('Talk to Mira');
 await page.keyboard.press('e');const dialog=page.getByRole('dialog',{name:'Mira Sedge'});await expect(dialog).toBeVisible();await expect(dialog.locator('#resident-friendship')).toHaveText('Friendship: 1 / 100');await expect(dialog.getByRole('button',{name:'Give a shell'})).toBeVisible();
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('e');await expect(dialog.locator('#resident-greeting')).toContainText('already greeted Mira');await expect(dialog.locator('#resident-friendship')).toHaveText('Friendship: 1 / 100');
});

test('Mira accepts a real daily gift with independent friendship and no duplicate',async({page})=>{
 const save=await atMiraWithShell();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,1,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('e');
 const dialog=page.getByRole('dialog',{name:'Mira Sedge'});await expect(dialog.locator('#resident-friendship')).toHaveText('Friendship: 1 / 100');
 await dialog.getByRole('button',{name:'Give a shell'}).click();await expect(dialog.locator('#gift-feedback')).toContainText('Mira:');await expect(dialog.locator('#resident-friendship')).toHaveText('Friendship: 3 / 100');
 await dialog.getByRole('button',{name:'Give a shell'}).click();await expect(dialog.locator('#gift-feedback')).toContainText('One gift');await expect(dialog.locator('#resident-friendship')).toHaveText('Friendship: 3 / 100');
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('e');await expect(dialog.locator('#resident-friendship')).toHaveText('Friendship: 3 / 100');await dialog.getByRole('button',{name:'Give a shell'}).click();await expect(dialog.locator('#gift-feedback')).toContainText('One gift');
});

test('Mira offers an optional daily shell errand with explicit acceptance and one reward',async({page})=>{
 const save=await atMiraWithShell();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,1,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('e');const dialog=page.getByRole('dialog',{name:'Mira Sedge'});
 await expect(dialog.locator('#mira-errand-description')).toContainText('Reward: 100');await dialog.getByRole('button',{name:'Accept shell errand'}).click();await expect(dialog.getByRole('button',{name:'Deliver shell'})).toBeVisible();
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('e');await expect(dialog.getByRole('button',{name:'Deliver shell'})).toBeVisible();await dialog.getByRole('button',{name:'Deliver shell'}).click();
 await expect(dialog.locator('#mira-errand-description')).toContainText('Completed: 1');await expect(dialog.locator('#mira-errand-feedback')).toContainText('100 island coins');await expect(dialog.getByRole('button',{name:'Deliver shell'})).toBeHidden();
 await page.keyboard.press('Escape');await expect(page.locator('#balance')).toHaveText('180');await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('e');await expect(dialog.locator('#mira-errand-description')).toContainText('Completed: 1');await expect(dialog.getByRole('button',{name:'Accept shell errand'})).toBeHidden();
});

test('daily twig errand uses gathered twig, pays 80 coins, and persists its accepted kind',async({page})=>{
 const save=await atMiraWithTwig();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,2,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('e');const dialog=page.getByRole('dialog',{name:'Mira Sedge'});await expect(dialog.locator('#mira-errand-description')).toContainText('Reward: 80');await dialog.getByRole('button',{name:'Accept twig errand'}).click();await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('e');await dialog.getByRole('button',{name:'Deliver twig'}).click();await expect(dialog.locator('#mira-errand-feedback')).toContainText('80 island coins');await page.keyboard.press('Escape');await expect(page.locator('#balance')).toHaveText('160');await expect(page.locator('#twigs')).toHaveText('0');
});

test('strike a rock with shovel, pick up loose stones, and renew only the next island day',async({page})=>{
 const save=await atRockSite();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,1,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('g');await expect(page.locator('#context-hint')).toContainText('Strike rock');
 await page.keyboard.press('e');await expect(page.locator('#context-hint')).toContainText('Pick up loose stone');await page.keyboard.press('e');await expect(page.locator('#message')).toContainText('Pick up the loose stone');
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await expect(page.locator('#context-hint')).toContainText('Pick up loose stone');await page.keyboard.press('f');await expect(page.locator('#message')).toHaveText('You picked up a stone!');await page.keyboard.press('g');
 for(let i=0;i<2;i++){await page.keyboard.press('e');await page.keyboard.press('f');}
 await expect(page.locator('#context-hint')).toContainText('Rock exhausted today');await page.keyboard.press('e');await expect(page.locator('#message')).toContainText('exhausted');await page.keyboard.press('i');await expect(page.locator('#pocket-total')).toContainText('3 stones');await page.keyboard.press('Escape');
 await page.clock.setFixedTime(new Date(2027,0,2,5,0));await expect(page.locator('#context-hint')).toContainText('Strike rock',{timeout:5000});
});

test('sell genuine gathered stone individually and in reviewed sale without duplication',async({page})=>{
 const save=await atStoneCounter();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('e');await page.getByRole('button',{name:'Sell stone · 25'}).click();await expect(page.locator('#balance')).toHaveText('25');
 await page.getByRole('button',{name:'Review bulk sale'}).click();const sale=page.getByRole('dialog',{name:'Select finds to sell'});await sale.getByLabel('Stones · 1').check();await expect(sale.locator('#sale-total')).toHaveText('25 island coins');await sale.getByRole('button',{name:'Confirm selected sale'}).click();await expect(page.locator('#balance')).toHaveText('50');
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('e');await page.getByRole('button',{name:'Sell stone · 25'}).click();await expect(page.locator('#message')).toContainText('no stone');await expect(page.locator('#balance')).toHaveText('50');
});

test('craft a stone axe from three real twigs and two stones',async({page})=>{
 const save=await atAxeWorkbench();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('e');
 await expect(page.locator('#axe-recipe-status')).toContainText('ready');await page.getByRole('button',{name:'Craft stone axe'}).click();await expect(page.locator('#message')).toContainText('stone axe is ready');await page.keyboard.press('i');await expect(page.locator('#pocket-total')).toContainText('Stone axe');await expect(page.locator('#pocket-total')).not.toContainText('2 stones');
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await expect(page.getByRole('button',{name:'Equip stone axe · V'})).toBeVisible();
});
test('stone axe releases wood three times, without felling a tree',async({page})=>{
 const save=await atWoodSite();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,1,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('v');await expect(page.locator('#context-hint')).toContainText('Pick up wood');await page.keyboard.press('f');await expect(page.locator('#message')).toContainText('picked up a piece of wood');
 for(let i=0;i<2;i++){await page.keyboard.press('e');await page.keyboard.press('f');}
 await expect(page.locator('#context-hint')).toContainText('Tree wood exhausted today');await page.keyboard.press('i');await expect(page.locator('#pocket-total')).toContainText('3 wood');
});

test('wood sales use harvested inventory and both transaction routes',async({page})=>{
 const save=await atWoodCounter();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('e');await page.getByRole('button',{name:'Sell wood · 30'}).click();await expect(page.locator('#balance')).toHaveText('30');
 await page.getByRole('button',{name:'Review bulk sale'}).click();const sale=page.getByRole('dialog',{name:'Select finds to sell'});await sale.getByLabel('Wood · 1').check();await expect(sale.locator('#sale-total')).toHaveText('30 island coins');await sale.getByRole('button',{name:'Confirm selected sale'}).click();await expect(page.locator('#balance')).toHaveText('60');
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('e');await page.getByRole('button',{name:'Sell wood · 30'}).click();await expect(page.locator('#message')).toContainText('no wood');await expect(page.locator('#balance')).toHaveText('60');
});

test('craft coastal lantern from harvested wood and stone at the workbench',async({page})=>{
 const save=await atLanternWorkbench();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('e');await expect(page.locator('#lantern-recipe-status')).toContainText('ready');await page.getByRole('button',{name:'Craft coastal lantern'}).click();await expect(page.locator('#message')).toContainText('lantern is ready');
 await page.keyboard.press('i');await expect(page.locator('#pocket-total')).toContainText('Coastal lantern');await expect(page.locator('#pocket-total')).not.toContainText('3 wood');await expect(page.locator('#pocket-total')).not.toContainText('1 stone');
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('i');await expect(page.locator('#pocket-total')).toContainText('Coastal lantern');
});
test('place coastal lantern then retrieve it after reload',async({page})=>{
 const save=await atLanternWorkbench(true);await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('i');await page.getByRole('button',{name:'Place coastal lantern'}).click();await expect(page.locator('#lantern-status')).toContainText('placed');await page.keyboard.press('Escape');
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await expect(page.locator('#context-hint')).toContainText('Pick up coastal lantern');await page.keyboard.press('f');await expect(page.locator('#message')).toContainText('returned to pockets');await page.keyboard.press('i');await expect(page.locator('#pocket-total')).toContainText('Coastal lantern');
});

test('switch the coastal lantern on at night with persistent light in both renderers',async({page})=>{
 const save=await atLanternWorkbench(true);await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,1,22,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('i');await page.getByRole('button',{name:'Place coastal lantern'}).click();await page.keyboard.press('Escape');
 const c=page.locator('#world');const before=await c.evaluate(e=>e.toDataURL());await page.keyboard.press('e');await expect(page.locator('#message')).toContainText('glows warmly');await expect.poll(()=>c.evaluate(e=>e.toDataURL())).not.toBe(before);
 await page.getByRole('button',{name:'3D preview'}).click();const gl=page.locator('#world-3d');await expect(gl).toHaveAttribute('data-lantern-light','0.85');const uploads=await gl.getAttribute('data-geometry-uploads');
 await page.keyboard.press('e');await expect(gl).toHaveAttribute('data-lantern-light','0');await expect(gl).toHaveAttribute('data-geometry-uploads',uploads);await page.keyboard.press('e');await expect(gl).toHaveAttribute('data-lantern-light','0.85');
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('e');await expect(page.locator('#message')).toContainText('switched off');
});

test('search the island landmark directory and locate actual furniture without moving',async({page})=>{
 const save=await atLanternWorkbench(true);await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('i');await page.getByRole('button',{name:'Place coastal lantern'}).click();await page.keyboard.press('Escape');await page.keyboard.press('e');await page.getByRole('button',{name:'Island atlas',exact:true}).click();
 const atlas=page.getByRole('dialog',{name:'Island atlas'});await atlas.getByRole('searchbox').pressSequentially('lantern');await expect(atlas.locator('#landmark-list li')).toHaveCount(1);await atlas.getByRole('button',{name:'Locate Coastal lantern'}).click();await expect(atlas.locator('#atlas-detail')).toContainText('Coastal lantern · lit');
 await atlas.getByRole('searchbox').fill('unknown place');await expect(atlas.locator('#landmark-empty')).toBeVisible();await atlas.getByRole('searchbox').fill('cottage');await atlas.getByRole('button',{name:'Locate Your cottage'}).click();await expect(atlas.locator('#atlas-detail')).toContainText('Your cottage');
});

test('island milestones show real lifetime progress after timber sale and reload',async({page})=>{
 const save=await atWoodCounter();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('e');await page.getByRole('button',{name:'Sell wood · 30'}).click();await page.keyboard.press('j');const journal=page.getByRole('dialog',{name:'Nature journal'});await expect(journal.locator('#milestone-list li')).toHaveCount(15);await expect(journal.locator('#milestone-list li').filter({hasText:'Timber tender'})).toContainText('2 / 5');
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('j');await expect(journal.locator('#milestone-list li').filter({hasText:'Timber tender'})).toContainText('2 / 5');
});

test('claim an earned island stamp once and preserve it after reload',async({page})=>{
 const save=await atExpansionCounter();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('e');await page.getByRole('button',{name:'Expand cottage · 500'}).click();await page.keyboard.press('j');
 const journal=page.getByRole('dialog',{name:'Nature journal'});const row=journal.locator('#milestone-list li').filter({hasText:'Room to grow'});await expect(row).toContainText('Complete');await row.getByRole('button',{name:/Claim stamp/}).click();await expect(row).toContainText('Claimed');await expect(journal.locator('#island-stamps')).toHaveText('1 island stamp');await expect(row.getByRole('button')).toHaveCount(0);
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('j');await expect(journal.locator('#island-stamps')).toHaveText('1 island stamp');await expect(row).toContainText('Claimed');
});

test('redeem a wardrobe with one island stamp and preserve visual outfit in both views',async({page})=>{
 const save=await atExpansionCounter();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('e');await page.getByRole('button',{name:'Wardrobe · 1 stamp'}).click();await expect(page.locator('#message')).toContainText('claim one island stamp');
 await page.keyboard.press('j');const journal=page.getByRole('dialog',{name:'Nature journal'});await journal.locator('#milestone-list li').filter({hasText:'Patient angler'}).getByRole('button',{name:/Claim stamp/}).click();await expect(journal.locator('#island-stamps')).toHaveText('1 island stamp');await page.keyboard.press('Escape');
 await page.getByRole('button',{name:'Wardrobe · 1 stamp'}).click();await expect(page.getByRole('button',{name:'Wardrobe owned'})).toBeVisible();await expect(page.locator('#balance')).toHaveText('580');
 await page.keyboard.press('j');await expect(journal.locator('#island-stamps')).toHaveText('0 island stamps');await page.keyboard.press('Escape');await page.getByRole('button',{name:'Enter cottage'}).click();
 const canvas=page.locator('#world'),before=await canvas.evaluate(c=>c.toDataURL());await page.getByRole('button',{name:'Outfit: Original'}).click();await expect(page.getByRole('button',{name:'Outfit: Kelp green'})).toBeVisible();await expect.poll(()=>canvas.evaluate(c=>c.toDataURL())).not.toBe(before);
 await page.reload();await expect(page.getByRole('button',{name:'Outfit: Kelp green'})).toBeVisible();await page.keyboard.press('e');await page.getByRole('button',{name:'3D preview'}).click();await expect(page.locator('#world-3d')).toHaveAttribute('data-outfit','2');
});

test('redeem two island stamps for thirty persistent pocket slots',async({page})=>{
 const save=await atExpansionCounter();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('e');await page.getByRole('button',{name:'Pocket upgrade · 2 stamps'}).click();await expect(page.locator('#message')).toContainText('two unspent');
 await page.getByRole('button',{name:'Expand cottage · 500'}).click();await page.keyboard.press('j');const journal=page.getByRole('dialog',{name:'Nature journal'});for(const title of ['Patient angler','Room to grow'])await journal.locator('#milestone-list li').filter({hasText:title}).getByRole('button',{name:/Claim stamp/}).click();await expect(journal.locator('#island-stamps')).toHaveText('2 island stamps');await page.keyboard.press('Escape');
 await page.getByRole('button',{name:'Pocket upgrade · 2 stamps'}).click();await expect(page.locator('#message')).toContainText('thirty slots');await page.getByRole('button',{name:'Pocket upgrade owned'}).click();await expect(page.locator('#message')).toContainText('already expanded');
 await page.keyboard.press('i');await expect(page.getByRole('list',{name:'Thirty pocket slots'}).locator('li')).toHaveCount(30);await expect(page.locator('#pocket-total')).toContainText('/ 30 slots');await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('i');await expect(page.getByRole('list',{name:'Thirty pocket slots'}).locator('li')).toHaveCount(30);
 await page.keyboard.press('Escape');await page.keyboard.press('j');await expect(journal.locator('#island-stamps')).toHaveText('0 island stamps');
});

test('photo mode previews game-only PNG framing and exports without moving or saving over the island',async({page})=>{
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await page.getByRole('button',{name:'Save island'}).click();const saved=await page.evaluate(()=>localStorage.getItem('driftwillow:island:v1'));
 await page.getByRole('button',{name:'Photo mode'}).click();const dialog=page.getByRole('dialog',{name:'Photo mode'}),image=dialog.locator('#photo-preview');
 await expect(image).toHaveAttribute('src',/^data:image\/png;base64,/);const first=await image.getAttribute('src');await dialog.getByLabel('Framing').selectOption('2');await expect.poll(()=>image.getAttribute('src')).not.toBe(first);
 await page.keyboard.down('w');await page.waitForTimeout(300);await page.keyboard.up('w');await dialog.getByRole('button',{name:'Refresh photo'}).click();await expect(image).toHaveAttribute('src',/^data:image\/png;base64,/);const dl=page.waitForEvent('download');await dialog.getByRole('link',{name:'Download PNG'}).click();const file=await dl;expect(file.suggestedFilename()).toMatch(/^driftwillow-\d{8}-\d{6}\.png$/);const bytes=await readFile(await file.path());expect(bytes.subarray(0,8).toString('hex')).toBe('89504e470d0a1a0a');expect(bytes.length).toBeGreaterThan(2000);
 await page.keyboard.press('Escape');await page.getByRole('button',{name:'Save island'}).click();const after=await page.evaluate(()=>localStorage.getItem('driftwillow:island:v1'));expect(after.slice(16,36)).toBe(saved.slice(16,36));
});
test('photo mode captures the actually drawn WebGL scene without a blank buffer',async({page})=>{
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await page.getByRole('button',{name:'3D preview'}).click();await expect(page.locator('#world-3d')).toHaveAttribute('data-renderer','webgl2');await page.getByRole('button',{name:'Photo mode'}).click();const dialog=page.getByRole('dialog',{name:'Photo mode'});await expect(dialog.locator('#photo-status')).toContainText('3D scene');
 const colors=await dialog.locator('#photo-preview').evaluate(async img=>{await img.decode();const c=document.createElement('canvas');c.width=c.height=32;const ctx=c.getContext('2d');ctx.drawImage(img,0,0,32,32);const data=ctx.getImageData(0,0,32,32).data;return new Set(Array.from({length:1024},(_,i)=>[data[i*4],data[i*4+1],data[i*4+2]].join(','))).size;});expect(colors).toBeGreaterThan(20);
 await page.keyboard.press('Escape');await expect(page.locator('#world-3d')).toBeVisible();
});

async function frontAndResume(page){
 await page.bringToFront();
 const resume=page.getByRole('button',{name:'Resume island',exact:true});
 if(await resume.isVisible())await resume.click();
}
test('same-profile stale tab cannot overwrite a claimed or spent stamp and can export its draft',async({page,context})=>{
 const key='driftwillow:island:v1',save=await atExpansionCounter();
 await page.addInitScript(({key,save})=>{if(!localStorage.getItem(key))localStorage.setItem(key,save);},{key,save});
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await expect(page.locator('#save-status')).toHaveAttribute('data-state','writer');
 const b=await context.newPage();await b.goto(path);await expect(b.locator('#ready')).toHaveText('Island ready');await expect(b.locator('#save-status')).toHaveAttribute('data-state','busy');
 await frontAndResume(page);await page.keyboard.press('j');await page.locator('#milestone-list li').filter({hasText:'Patient angler'}).getByRole('button',{name:/Claim stamp/}).click();await page.keyboard.press('Escape');await page.keyboard.press('e');await page.getByRole('button',{name:'Wardrobe · 1 stamp'}).click();await expect(page.getByRole('button',{name:'Wardrobe owned'})).toBeVisible();await page.getByRole('button',{name:'Save island',exact:true}).click();
 const written=await page.evaluate(k=>localStorage.getItem(k),key);await expect(b.locator('#save-status')).toHaveAttribute('data-state','conflict');
 await frontAndResume(b);await b.keyboard.press('j');await b.locator('#milestone-list li').filter({hasText:'Patient angler'}).getByRole('button',{name:/Claim stamp/}).click();await b.keyboard.press('Escape');await b.getByRole('button',{name:'Save island',exact:true}).click();await expect(b.locator('#message')).toContainText('newer island save');
 await b.getByRole('button',{name:'Backup',exact:true}).click();const download=b.waitForEvent('download');await b.getByRole('button',{name:'Download island'}).click();const draft=(await readFile(await (await download).path(),'utf8')).trim();expect(draft).not.toBe(written);
 await b.close();expect(await page.evaluate(k=>localStorage.getItem(k),key)).toBe(written);
 const third=await context.newPage();await third.goto(path);await expect(third.locator('#ready')).toHaveText('Island ready');await third.keyboard.press('e');await expect(third.getByRole('button',{name:'Wardrobe owned'})).toBeVisible();expect(await third.evaluate(k=>localStorage.getItem(k),key)).toBe(written);await third.close();
});
test('same-profile reviewed backup cannot replace a newer valid save from the other tab',async({page,context})=>{
 const key='driftwillow:island:v1',save=await atExpansionCounter();await page.addInitScript(({key,save})=>{if(!localStorage.getItem(key))localStorage.setItem(key,save);},{key,save});
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 const stale=await context.newPage();await stale.goto(path);await expect(stale.locator('#ready')).toHaveText('Island ready');await stale.getByRole('button',{name:'Backup',exact:true}).click();
 const other=await islandAtShell();await stale.locator('#backup-input').setInputFiles({name:'island.driftwillow',mimeType:'text/plain',buffer:Buffer.from(other)});await expect(stale.getByRole('button',{name:'Replace current island'})).toBeEnabled();
 await frontAndResume(page);await page.keyboard.press('e');await page.getByRole('button',{name:'Expand cottage · 500'}).click();await page.getByRole('button',{name:'Save island',exact:true}).click();const written=await page.evaluate(k=>localStorage.getItem(k),key);
 await frontAndResume(stale);await stale.getByRole('button',{name:'Replace current island'}).click();await expect(stale.locator('#backup-status')).toContainText('newer island save');expect(await stale.evaluate(k=>localStorage.getItem(k),key)).toBe(written);await expect(stale.locator('#balance')).toHaveText('580');await stale.close();
 await page.reload();await expect(page.locator('#balance')).toHaveText('80');expect(await page.evaluate(k=>localStorage.getItem(k),key)).toBe(written);
});

test('Switch-style profile uses physical top pockets and left pickup and persists Xbox choice',async({page})=>{
 const save=await islandAtShell();await page.addInitScript(value=>{
  if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);
  window.__profileButtons=Array(16).fill(false);
  Object.defineProperty(navigator,'getGamepads',{value:()=>[{id:'profile positional pad',mapping:'standard',index:0,axes:[0,0,0,0],buttons:window.__profileButtons.map(pressed=>({pressed}))}]});
 },save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 const profile=page.getByLabel('Controller layout');await expect(profile).toHaveValue('switch');
 await page.waitForTimeout(100);
 await page.evaluate(()=>window.__profileButtons[3]=true);
 const pockets=page.getByRole('dialog',{name:'Pockets'});await expect(pockets).toBeVisible();
 await page.evaluate(()=>window.__profileButtons[3]=false);await page.waitForTimeout(100);
 await page.evaluate(()=>window.__profileButtons[3]=true);await expect(pockets).not.toBeVisible();
 await page.evaluate(()=>window.__profileButtons[3]=false);await page.waitForTimeout(100);
 await page.evaluate(()=>window.__profileButtons[2]=true);await expect(page.locator('#shells')).toHaveText('1');
 await page.evaluate(()=>window.__profileButtons[2]=false);
 await profile.selectOption('standard');await expect(page.locator('#controller-profile-hint')).toContainText('Bottom interact');
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await expect(profile).toHaveValue('standard');
});

test('switching controller layout cancels a held net and requires neutral and a fresh press',async({page})=>{
 const save=await atCedarwing();
 await page.addInitScript(value=>{
  if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);
  window.__profileNet=Array(16).fill(false);
  Object.defineProperty(navigator,'getGamepads',{value:()=>[{id:'profile positional pad',mapping:'standard',index:0,axes:[0,0,0,0],buttons:window.__profileNet.map(pressed=>({pressed}))}]});
 },save);
 await page.clock.setFixedTime(new Date(2027,0,1,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('n');await page.waitForTimeout(100);
 await page.evaluate(()=>window.__profileNet[1]=true);
 await expect(page.locator('#action')).toHaveAttribute('data-net-aiming','true');
 await page.getByLabel('Controller layout').selectOption('standard');
 await expect(page.locator('#action')).toHaveAttribute('data-net-aiming','false');
 await page.evaluate(()=>window.__profileNet[0]=true);await page.waitForTimeout(120);
 await expect(page.locator('#action')).toHaveAttribute('data-net-aiming','false');
 await page.evaluate(()=>window.__profileNet.fill(false));await page.waitForTimeout(100);
 await page.evaluate(()=>window.__profileNet[0]=true);
 await expect(page.locator('#action')).toHaveAttribute('data-net-aiming','true');
 await page.evaluate(()=>window.__profileNet[0]=false);
 await expect(page.locator('#message')).toContainText('Caught a cedarwing');
});


test('controller opens atlas and journal, inspects without motion, and pauses/resumes on fresh input',async({page})=>{
 await page.addInitScript(()=>{
  window.__panelButtons=Array(16).fill(false);
  Object.defineProperty(navigator,'getGamepads',{value:()=>[{id:'panel pad',mapping:'standard',index:0,axes:[0,0,0,0],buttons:window.__panelButtons.map(pressed=>({pressed}))}]});
 });
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 const press=async n=>{await page.evaluate(i=>window.__panelButtons[i]=true,n);};
 const release=async()=>{await page.evaluate(()=>window.__panelButtons.fill(false));await page.waitForTimeout(120);};
 await release();await press(12);
 const atlas=page.getByRole('dialog',{name:'Island atlas'});await expect(atlas).toBeVisible();
 const map=atlas.locator('canvas');const before=await map.evaluate(c=>c.toDataURL());
 await page.waitForTimeout(150);expect(await map.evaluate(c=>c.toDataURL())).toBe(before);
 await release();await press(15);await expect.poll(()=>map.evaluate(c=>c.toDataURL())).not.toBe(before);
 await release();await press(0);await expect(atlas).not.toBeVisible();
 await release();await press(8);const journal=page.getByRole('dialog',{name:'Nature journal'});await expect(journal).toBeVisible();
 await release();await press(0);await expect(journal).not.toBeVisible();
 await release();await press(9);await expect(page.locator('#pause-screen')).toBeVisible();
 await page.waitForTimeout(160);await expect(page.locator('#pause-screen')).toBeVisible();
 await release();await press(9);await expect(page.locator('#pause-screen')).not.toBeVisible();
});

test('controller navigates focus and places a real bench once from pockets',async({page})=>{
 const save=await atBenchSite();
 await page.addInitScript(value=>{
   if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);
   window.__menuButtons=Array(16).fill(false);
   Object.defineProperty(navigator,'getGamepads',{value:()=>[{id:'menu pad',mapping:'standard',index:0,axes:[0,0,0,0],buttons:window.__menuButtons.map(pressed=>({pressed}))}]});
 },save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 const release=async()=>{await page.evaluate(()=>window.__menuButtons.fill(false));await page.waitForTimeout(120);};
 const press=async n=>{await page.evaluate(i=>window.__menuButtons[i]=true,n);};
 await release();await press(3);
 const pocket=page.getByRole('dialog',{name:'Pockets'});await expect(pocket).toBeVisible();
 await release();await press(13);
 await expect(pocket.getByRole('button',{name:'Equip twig rod from pockets'})).toBeFocused();
 await release();await press(13);
 await expect(page.getByRole('button',{name:'Place cedar bench'})).toBeFocused();
 await release();await press(1);await expect(page.locator('#bench-status')).toHaveText('Cedar bench placed on the island.');
 await page.waitForTimeout(160);await expect(page.locator('#bench-status')).toHaveText('Cedar bench placed on the island.');
 await release();await press(0);await expect(pocket).not.toBeVisible();
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('i');await expect(page.getByRole('button',{name:'Place cedar bench'})).not.toBeVisible();
});


test('pockets equip and stow a real carried tool without changing inventory',async({page})=>{
 const save=await atShoreWithRod();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('i');const pockets=page.getByRole('dialog',{name:'Pockets'});
 await expect(pockets.locator('.occupied')).toHaveCount(1);
 const equip=pockets.getByRole('button',{name:'Equip twig rod from pockets'});
 await equip.click();
 const stow=pockets.getByRole('button',{name:'Stow twig rod from pockets'});
 await expect(stow).toBeFocused();await expect(stow).toHaveAttribute('aria-pressed','true');
 await stow.click();await expect(equip).toBeFocused();await expect(equip).toHaveAttribute('aria-pressed','false');
 await expect(pockets.locator('.occupied')).toHaveCount(1);
 await equip.click();await page.keyboard.press('Escape');
 await expect(page.getByRole('button',{name:'Stow rod',exact:true})).toBeVisible();
 await page.keyboard.press('e');await expect(page.locator('#message')).toContainText('Cast out');
});

test('focus loss closes atlas and photo dialogs before resuming',async({page})=>{
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.locator('#atlas-open').click();await expect(page.getByRole('dialog',{name:'Island atlas'})).toBeVisible();
 await page.evaluate(()=>window.dispatchEvent(new Event('blur')));
 await expect(page.getByRole('dialog',{name:'Island atlas'})).not.toBeVisible();await expect(page.locator('#pause-screen')).toBeVisible();
 await page.getByRole('button',{name:'Resume island'}).click();
 await page.getByRole('button',{name:'Photo mode',exact:true}).click();await expect(page.getByRole('dialog',{name:'Photo mode'})).toBeVisible();
 await page.evaluate(()=>window.dispatchEvent(new Event('blur')));
 await expect(page.getByRole('dialog',{name:'Photo mode'})).not.toBeVisible();await expect(page.locator('#pause-screen')).toBeVisible();
 await page.getByRole('button',{name:'Resume island'}).click();await expect(page.locator('#pause-screen')).not.toBeVisible();
});

test('buy the original woven rug once, change pattern indoors, and preserve it after reload',async({page})=>{
 const save=await atExpansionCounter();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,1,12,0));
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await expect(page.locator('#balance')).toHaveText('580');
 await page.keyboard.press('e');
 await page.getByRole('button',{name:'Woven rug · 80'}).click();
 await expect(page.locator('#balance')).toHaveText('500');
 await page.getByRole('button',{name:'Woven rug owned'}).click();
 await expect(page.locator('#balance')).toHaveText('500');
 await page.getByRole('button',{name:'Enter cottage'}).click();
 await expect(page.getByRole('button',{name:'Rug: Tidegrass'})).toBeVisible();
 const canvas=page.locator('#world');
 const before=await canvas.evaluate(c=>c.toDataURL());
 await page.getByRole('button',{name:'Rug: Tidegrass'}).click();
 await expect(page.getByRole('button',{name:'Rug: Sunset'})).toBeVisible();
 await expect.poll(()=>canvas.evaluate(c=>c.toDataURL())).not.toBe(before);
 await page.getByRole('button',{name:'Rug: Sunset'}).click();
 await expect(page.getByRole('button',{name:'Rug: Storm'})).toBeVisible();
 await page.getByRole('button',{name:'Save island'}).click();
 await page.reload();
 await expect(page.locator('#ready')).toHaveText('Island ready');
 await expect(page.getByRole('button',{name:'Rug: Storm'})).toBeVisible();
 await expect(page.locator('#balance')).toHaveText('500');
});

test('preview rug relocation and rotation, cancel without mutation, apply and stow persistently',async({page})=>{
 const save=await atExpansionCounter();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,1,12,0));await page.goto(path);
 await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('e');await page.getByRole('button',{name:'Woven rug · 80'}).click();
 await page.getByRole('button',{name:'Enter cottage'}).click();await page.getByRole('button',{name:'Save island'}).click();
 const before=await page.evaluate(()=>localStorage.getItem('driftwillow:island:v1'));
 const canvas=page.locator('#world');const view=await canvas.evaluate(c=>c.toDataURL());
 await page.getByRole('button',{name:'Arrange rug'}).click();
 const dialog=page.getByRole('dialog',{name:'Arrange woven rug'});
 await expect(dialog).toBeVisible();await expect(page.locator('#rug-grid span[data-covered="true"]')).toHaveCount(12);
 await page.getByRole('button',{name:'Rotate rug'}).click();
 await expect(page.locator('#rug-placement-status')).toContainText('Rotated');
 await page.keyboard.press('Escape');await expect(dialog).not.toBeVisible();
 expect(await page.evaluate(()=>localStorage.getItem('driftwillow:island:v1'))).toBe(before);
 await page.getByRole('button',{name:'Arrange rug'}).click();
 await page.getByRole('button',{name:'Rotate rug'}).click();await page.getByRole('button',{name:'Apply rug arrangement'}).click();
 await expect(dialog).not.toBeVisible();await expect.poll(()=>canvas.evaluate(c=>c.toDataURL())).not.toBe(view);
 await page.reload();await page.getByRole('button',{name:'Arrange rug'}).click();await expect(page.locator('#rug-placement-status')).toContainText('Rotated');
 await page.getByRole('button',{name:'Stow rug'}).click();await expect(page.locator('#rug-grid span[data-covered="true"]')).toHaveCount(0);
 await page.getByRole('button',{name:'Apply rug arrangement'}).click();await page.reload();
 await page.getByRole('button',{name:'Arrange rug'}).click();await expect(page.locator('#rug-placement-status')).toHaveText('Rug stowed');
 await page.getByRole('button',{name:'Center rug'}).click();await page.getByRole('button',{name:'Apply rug arrangement'}).click();
 await expect(page.locator('#balance')).toHaveText('500');
});

test('solid cedar side table purchase, reviewed placement, door protection and reload',async({page})=>{
 const save=await atExpansionCounter();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,1,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('e');await page.getByRole('button',{name:'Cedar side table · 120'}).click();await expect(page.locator('#balance')).toHaveText('460');
 await page.getByRole('button',{name:'Cedar side table owned'}).click();await expect(page.locator('#balance')).toHaveText('460');
 await page.getByRole('button',{name:'Enter cottage'}).click();await page.getByRole('button',{name:'Save island'}).click();
 const baseline=await page.evaluate(()=>localStorage.getItem('driftwillow:island:v1'));
 const view=await page.locator('#world').evaluate(c=>c.toDataURL());
 await page.getByRole('button',{name:'Arrange side table'}).click();
 const dialog=page.getByRole('dialog',{name:'Arrange cedar side table'});
 await expect(dialog.getByRole('button',{name:'Column 1, row 5 blocked'})).toBeDisabled();
 await expect(dialog.getByRole('button',{name:'Column 1, row 1 blocked'})).toBeDisabled();
 await dialog.getByRole('button',{name:'Column 4, row 3',exact:true}).click();await page.keyboard.press('Escape');
 expect(await page.evaluate(()=>localStorage.getItem('driftwillow:island:v1'))).toBe(baseline);
 await page.getByRole('button',{name:'Arrange side table'}).click();
 await dialog.getByRole('button',{name:'Column 4, row 3',exact:true}).click();
 await dialog.getByRole('button',{name:'Apply side table arrangement'}).click();await expect(dialog).not.toBeVisible();
 await expect.poll(()=>page.locator('#world').evaluate(c=>c.toDataURL())).not.toBe(view);
 await page.reload();await page.getByRole('button',{name:'Arrange side table'}).click();
 await expect(page.locator('#table-placement-status')).toHaveText('Column 4, row 3');
 await dialog.getByRole('button',{name:'Stow side table'}).click();await dialog.getByRole('button',{name:'Apply side table arrangement'}).click();
 await page.reload();await page.getByRole('button',{name:'Arrange side table'}).click();
 await expect(page.locator('#table-placement-status')).toHaveText('Side table stowed');await expect(page.locator('#balance')).toHaveText('460');
});

test('cottage expansion stows obstructing furniture and saves owned item',async({page})=>{
 const save=await atFurnishedExpansionCounter();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,1,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('e');await page.getByRole('button',{name:'Expand cottage · 500'}).click();
 await expect(page.locator('#message')).toContainText('Your cedar side table was put away safely');
 await expect(page.locator('#balance')).toHaveText('0');await page.getByRole('button',{name:'Enter cottage'}).click();
 await page.reload();await page.getByRole('button',{name:'Arrange side table'}).click();
 await expect(page.locator('#table-placement-status')).toHaveText('Side table stowed');
 const dialog=page.getByRole('dialog',{name:'Arrange cedar side table'});
 await expect(dialog.getByRole('button',{name:'Column 5, row 1 blocked'})).toBeDisabled();
 await dialog.getByRole('button',{name:'Column 4, row 3',exact:true}).click();
 await dialog.getByRole('button',{name:'Apply side table arrangement'}).click();
 await expect(page.locator('#balance')).toHaveText('0');
});

test('window seat purchase, two-tile rotation preview, cancellation and exact reload',async({page})=>{
 const save=await atExpansionCounter();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,1,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('e');await page.getByRole('button',{name:'Window seat · 160'}).click();await expect(page.locator('#balance')).toHaveText('420');
 await page.getByRole('button',{name:'Enter cottage'}).click();await page.getByRole('button',{name:'Save island'}).click();
 const baseline=await page.evaluate(()=>localStorage.getItem('driftwillow:island:v1'));
 const view=await page.locator('#world').evaluate(c=>c.toDataURL());
 const arrange=page.getByRole('button',{name:'Arrange window seat'}),dialog=page.getByRole('dialog',{name:'Arrange window seat'});
 await arrange.click();await expect(dialog.getByRole('button',{name:'Column 6, row 1 blocked'})).toBeDisabled();
 await dialog.getByRole('button',{name:'Column 3, row 3',exact:true}).click();await expect(page.locator('#seat-grid button[data-selected="true"]')).toHaveCount(2);
 await page.keyboard.press('Escape');expect(await page.evaluate(()=>localStorage.getItem('driftwillow:island:v1'))).toBe(baseline);
 await arrange.click();await dialog.getByRole('button',{name:'Column 3, row 2',exact:true}).click();
 await dialog.getByRole('button',{name:'Rotate seat'}).click();await expect(page.locator('#seat-status')).toContainText('vertical');await expect(page.locator('#seat-grid button[data-selected="true"]')).toHaveCount(2);
 await dialog.getByRole('button',{name:'Apply window seat arrangement'}).click();await expect(dialog).not.toBeVisible();await expect.poll(()=>page.locator('#world').evaluate(c=>c.toDataURL())).not.toBe(view);
 await page.reload();await arrange.click();await expect(page.locator('#seat-status')).toHaveText('Column 3, row 2 · vertical');
 await dialog.getByRole('button',{name:'Stow window seat'}).click();await dialog.getByRole('button',{name:'Apply window seat arrangement'}).click();await page.reload();await arrange.click();
 await expect(page.locator('#seat-status')).toContainText('Window seat stowed');await expect(page.locator('#balance')).toHaveText('420');
});

test('weekly saltroot market purchase, stale review, sale, offline spoilage and reload',async({page})=>{
 const save=await atExpansionCounter();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,3,5,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('e');await page.getByRole('button',{name:'Saltroot market',exact:true}).click();
 const dialog=page.getByRole('dialog',{name:'Saltroot market'}),quote=page.locator('#market-quote'),status=page.locator('#market-status');
 await expect(quote).toContainText('Buy ·');
 const price=Number((await quote.innerText()).match(/(\d+) island coins/)[1]);await page.getByLabel('Baskets to trade').fill('3');
 await expect(page.locator('#market-total')).toHaveText('Total cost: '+3*price+' island coins');
 await dialog.getByRole('button',{name:'Confirm purchase'}).click();await expect(status).toContainText('Purchased 3 baskets');
 await expect(page.locator('#market-held')).toHaveText('3');await expect(page.locator('#balance')).toHaveText(String(580-3*price));
 await dialog.getByText('Lifetime market record').click();
 await expect(dialog.locator('#market-bought')).toHaveText('3');
 await expect(dialog.locator('#market-spent')).toHaveText(String(3*price));
 await expect(dialog.locator('#market-net')).toHaveText(String(-3*price));
 await page.keyboard.press('Escape');await page.reload();await expect(page.locator('#market-held')).toHaveText('3');
 await page.clock.setFixedTime(new Date(2027,0,4,8,0));await page.waitForTimeout(1100);
 await page.keyboard.press('e');await page.getByRole('button',{name:'Saltroot market',exact:true}).click();await expect(quote).toContainText('Sell ·');
 const beforeSale=await page.locator('#balance').innerText();await page.clock.setFixedTime(new Date(2027,0,4,12,0));await page.waitForTimeout(1100);
 await dialog.getByRole('button',{name:'Confirm sale'}).click();await expect(status).toContainText('Quote changed');
 await expect(page.locator('#balance')).toHaveText(beforeSale);await expect(page.locator('#market-held')).toHaveText('3');
 await dialog.getByRole('button',{name:'Review current quote'}).click();const resale=Number((await quote.innerText()).match(/(\d+) island coins/)[1]);
 await dialog.getByRole('button',{name:'Confirm sale'}).click();await expect(status).toContainText('Sold 1 basket');
 await expect(page.locator('#balance')).toHaveText(String(Number(beforeSale)+resale));await expect(page.locator('#market-held')).toHaveText('2');
 await page.keyboard.press('Escape');await page.clock.setFixedTime(new Date(2027,0,10,5,0));await expect(page.locator('#market-held')).toHaveText('0');
 await page.reload();await expect(page.locator('#market-held')).toHaveText('0');await page.keyboard.press('e');await page.getByRole('button',{name:'Saltroot market',exact:true}).click();await expect(page.locator('#market-stock')).toContainText('2 spoiled');
 await expect(dialog.locator('#market-bought')).toHaveText('3');
 await expect(dialog.locator('#market-sold')).toHaveText('1');
 await expect(dialog.locator('#market-earned')).toHaveText(String(resale));
 await expect(dialog.locator('#market-net')).toHaveText(String(resale-3*price));
});

test('choose cream seeds, water, discover a hybrid on a forward day and unlock after flowering',async({page})=>{
 const save=await atCultivarParent();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,1,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 const choose=page.getByRole('button',{name:'Choose dawnbell seeds'}),dialog=page.getByRole('dialog',{name:'Choose dawnbell seeds'});
 await choose.click();await expect(dialog.locator('#cultivar-target')).toHaveText('Garden bed: column 18, row 18.');await expect(dialog.getByRole('button',{name:'Discover Violet dawnbell'})).toBeDisabled();
 await expect(dialog.getByRole('button',{name:'Discover Seaglass dawnbell'})).toBeDisabled();
 await dialog.getByRole('button',{name:'Plant Cream dawnbell'}).click();await expect(page.locator('#message')).toContainText('Cream dawnbell planted');
 await page.keyboard.press('e');await expect(page.locator('#context-hint')).toContainText('Watered');
 await page.clock.setFixedTime(new Date(2027,0,2,5,0));await expect(page.locator('#context-hint')).toContainText('Harvest');
 await page.keyboard.down('a');await page.waitForTimeout(550);await page.keyboard.up('a');await page.keyboard.down('s');await page.waitForTimeout(70);await page.keyboard.up('s');
 await expect(page.locator('#context-hint')).toContainText('Water seedling');await page.keyboard.press('e');await expect(page.locator('#context-hint')).toContainText('Watered');
 await page.clock.setFixedTime(new Date(2027,0,3,5,0));await expect(page.locator('#context-hint')).toContainText('Harvest');
 await page.getByRole('button',{name:'Save island'}).click();
 const snapshot=await page.evaluate(()=>localStorage.getItem('driftwillow:island:v1'));
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const {restoreSnapshot}=await import('../src/save.js');expect(restoreSnapshot(w,snapshot)).toBe(true);
 const hybrid=w.cultivar_at(15,17);expect([2,3]).toContain(hybrid);expect(w.cultivar_mask()&(1<<hybrid)).not.toBe(0);
 await page.keyboard.press('f');await choose.click();
 await expect(dialog.getByRole('button',{name:'Plant '+(hybrid===2?'Violet':'Seaglass')+' dawnbell'})).toBeEnabled();
 await dialog.getByRole('button',{name:'Close seed selection'}).click();
 await page.getByRole('button',{name:'Nature journal'}).click();
 await expect(page.locator('#cultivar-journal-total')).toHaveText('3 / 4 strains available');
 await expect(page.locator('#cultivar-journal-list li').filter({hasText:hybrid===2?'Violet dawnbell':'Seaglass dawnbell'})).toContainText('Discovered · seeds available');
 await page.getByRole('button',{name:'Close journal'}).click();await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.getByRole('button',{name:'Nature journal'}).click();await expect(page.locator('#cultivar-journal-total')).toHaveText('3 / 4 strains available');
});

test('nature journal shows two starter seeds and two locked hybrids for a new island',async({page})=>{
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.getByRole('button',{name:'Nature journal'}).click();
 await expect(page.locator('#cultivar-journal-total')).toHaveText('2 / 4 strains available');
 await expect(page.locator('#cultivar-journal-list li').filter({hasText:'Starter seeds'})).toHaveCount(2);
 await expect(page.locator('#cultivar-journal-list li').filter({hasText:'Not yet discovered'})).toHaveCount(2);
});

test('expanded cottage roof shows original finish choices, applies free paint, and preserves both views and reload',async({page})=>{
 const save=await atExpansionCounter();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,1,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('e');const open=page.getByRole('button',{name:'Customize cottage roof'});await expect(open).toBeHidden();
 await page.getByRole('button',{name:'Expand cottage · 500'}).click();await expect(open).toBeVisible();
 await open.click();const dialog=page.getByRole('dialog',{name:'Customize cottage roof'});await expect(dialog.getByRole('button',{name:'Apply roof finish'})).toBeDisabled();
 await dialog.getByRole('button',{name:'Juniper'}).click();await expect(dialog.locator('#roof-review')).toHaveText('Clay → Juniper · no additional cost');
 await dialog.getByRole('button',{name:'Close roof customization'}).click();
 await open.click();await expect(dialog.getByRole('button',{name:'Clay'})).toHaveAttribute('aria-pressed','true');
 await dialog.getByRole('button',{name:'Juniper'}).click();
 const before=await page.locator('#world').evaluate(c=>c.toDataURL());await dialog.getByRole('button',{name:'Apply roof finish'}).click();
 await expect(page.locator('#message')).toContainText('Juniper cottage roof applied');await expect.poll(()=>page.locator('#world').evaluate(c=>c.toDataURL())).not.toBe(before);
 await expect(page.locator('#balance')).toHaveText('80');
 await page.getByRole('button',{name:'3D preview'}).click();const gpu=page.locator('#world-3d');await expect(gpu).toHaveAttribute('data-renderer','webgl2');
 await open.click();await dialog.getByRole('button',{name:'Seaglass'}).click();await dialog.getByRole('button',{name:'Apply roof finish'}).click();
 await expect(page.locator('#message')).toContainText('Seaglass cottage roof applied');
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('e');await open.click();
 await expect(dialog.getByRole('button',{name:'Seaglass'})).toHaveAttribute('aria-pressed','true');await expect(page.locator('#balance')).toHaveText('80');
});

test('daily care board recognizes real actions, claims once, and starts new goals at 5 AM',async({page})=>{
 const save=await atCareLastShell();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,1,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 const journal=page.getByRole('dialog',{name:'Nature journal'}),shortcut=page.locator('#care-shortcut');
 await expect(shortcut).toHaveText('Daily care · 2/3 goals');await shortcut.click();
 await expect(journal.locator('#care-tasks li').filter({hasText:'Collect two shells'})).toContainText('1 / 2');
 await expect(journal.getByRole('button',{name:'Claim 40 island coins'})).toBeDisabled();await page.keyboard.press('Escape');
 await page.keyboard.press('f');await expect(shortcut).toHaveText('Daily care · claim ready');await shortcut.click();
 await expect(journal.locator('#care-tasks li').filter({hasText:'Collect two shells'})).toContainText('2 / 2');
 await journal.getByRole('button',{name:'Claim 40 island coins'}).click();
 await expect(journal.locator('#care-feedback')).toContainText('40 coins earned');await expect(page.locator('#balance')).toHaveText('40');
 await expect(shortcut).toHaveText('Daily care · reward claimed');
 await expect(journal.getByRole('button',{name:'Reward claimed'})).toBeDisabled();
 await page.keyboard.press('Escape');await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('j');
 await expect(journal.getByRole('button',{name:'Reward claimed'})).toBeDisabled();await expect(journal.locator('#care-total')).toHaveText('1 daily reward earned');
 await page.keyboard.press('Escape');await page.clock.setFixedTime(new Date(2027,0,2,4,59));await page.waitForTimeout(1100);await page.keyboard.press('j');
 await expect(journal.getByRole('button',{name:'Reward claimed'})).toBeDisabled();await page.keyboard.press('Escape');
 await page.clock.setFixedTime(new Date(2027,0,2,5,0));await page.waitForTimeout(1100);await page.keyboard.press('j');
 await expect(journal.locator('#care-date')).toContainText('2027-01-02');await expect(journal.locator('#care-tasks li').filter({hasText:'Collect two shells'})).toContainText('0 / 2');
 await expect(journal.getByRole('button',{name:'Claim 40 island coins'})).toBeDisabled();await expect(page.locator('#balance')).toHaveText('40');
});

test('open daily board refreshes at 5 AM instead of paying an expired unclaimed reward',async({page})=>{
 const save=await atCareLastShell();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,2,4,59));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('f');await page.keyboard.press('j');
 const journal=page.getByRole('dialog',{name:'Nature journal'}),claim=journal.getByRole('button',{name:'Claim 40 island coins'});
 await expect(claim).toBeEnabled();await expect(journal.locator('#care-date')).toContainText('2027-01-01');
 await page.clock.setFixedTime(new Date(2027,0,2,5,0));
 await expect(journal.locator('#care-date')).toContainText('2027-01-02');
 await expect(claim).toBeDisabled();await expect(page.locator('#balance')).toHaveText('0');
 await expect(journal.locator('#care-total')).toHaveText('0 daily rewards earned');
});

test('cedar fence kit costs 100 coins once and unlocks reusable segments',async({page})=>{
 const save=await atExpansionCounter();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('e');
 await page.getByRole('button',{name:'Cedar fence kit · 100'}).click();await expect(page.locator('#balance')).toHaveText('480');
 await page.getByRole('button',{name:'Cedar fence kit owned'}).click();await expect(page.locator('#balance')).toHaveText('480');
 await page.reload();await expect(page.getByRole('button',{name:'Arrange cedar fence'})).toBeVisible();
});
test('cedar fence arrangement reviews direction and preserves placed and lifted segments',async({page})=>{
 const save=await atFenceSite();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,1,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 const open=page.getByRole('button',{name:'Arrange cedar fence'}),dialog=page.getByRole('dialog',{name:'Arrange cedar fence'}),apply=dialog.getByRole('button',{name:'Apply fence arrangement'});
 await open.click();await expect(dialog.locator('#fence-stock')).toHaveText('8 / 8 segments available');
 await dialog.getByRole('button',{name:'East–west fence'}).click();await expect(apply).toBeEnabled();
 await dialog.getByRole('button',{name:'Close fence review'}).click();await open.click();await expect(dialog.locator('#fence-stock')).toHaveText('8 / 8 segments available');
 await dialog.getByRole('button',{name:'East–west fence'}).click();await apply.click();await expect(page.locator('#message')).toContainText('Cedar fence placed');
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await open.click();await expect(dialog.locator('#fence-stock')).toHaveText('7 / 8 segments available');
 await dialog.getByRole('button',{name:'North–south fence'}).click();await apply.click();await open.click();await expect(dialog.getByRole('button',{name:'North–south fence'})).toHaveAttribute('aria-pressed','true');
 await dialog.getByRole('button',{name:'Lift fence'}).click();await apply.click();await open.click();await expect(dialog.locator('#fence-stock')).toHaveText('8 / 8 segments available');await expect(page.locator('#balance')).toHaveText('480');
});

test('a real summer-dawn cast discovers copperwake, then releases it without losing journal discovery',async({page})=>{
 const save=await atShoreWithRod();await page.clock.setFixedTime(new Date(2027,5,1,5,30));
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await page.getByRole('button',{name:'Equip rod'}).click();
 await page.keyboard.press('e');await expect(page.locator('#message')).toHaveText('A bite! Reel in now.');await page.keyboard.press('e');await expect(page.locator('#message')).toHaveText('You caught a copperwake!');
 await expect(page.locator('#fish-count')).toHaveText('1');await page.keyboard.press('i');
 await expect(page.getByLabel('Slot 2: 1 copperwake')).toBeVisible();await page.getByRole('button',{name:'Release copperwake'}).click();await expect(page.locator('#release-status')).toContainText('Released!');
 await page.keyboard.press('Escape');await page.reload();await expect(page.locator('#fish-count')).toHaveText('0');await page.keyboard.press('j');
 await expect(page.locator('#journal-total')).toHaveText('1 / 3 species discovered');await expect(page.locator('#copperwake-art')).toBeVisible();await expect(page.locator('#copperwake-count')).toHaveText('Caught: 1 · In pockets: 0');
});
test('copperwake unique exhibit and sale ledger persist independently',async({page})=>{
 const save=await atCopperwakeCounter();await page.clock.setFixedTime(new Date(2027,5,1,5,30));
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('e');await page.getByRole('button',{name:'Donate copperwake'}).click();
 await expect(page.locator('#balance')).toHaveText('0');await page.getByRole('button',{name:'Sell copperwake · 260'}).click();
 await expect(page.locator('#balance')).toHaveText('260');await expect(page.locator('#fish-count')).toHaveText('0');await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('e');await page.getByRole('button',{name:'View island collection'}).click();await expect(page.locator('#collection-total')).toHaveText('1 / 6 exhibits donated');
 await expect(page.getByRole('img',{name:'Original copperwake illustration'})).toBeVisible();
});

test('copperwake home chest transfer conserves caught fish and persists independently',async({page})=>{
 const save=await atCopperwakeChest();await page.clock.setFixedTime(new Date(2027,5,1,5,30));
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('e');
 const chest=page.getByRole('dialog',{name:'Home storage'});
 await chest.getByRole('button',{name:'Store 1 copperwake',exact:true}).click();await expect(chest.locator('#storage-copperwake')).toHaveText('Pockets: 0 · Chest: 1');
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('e');await expect(chest.locator('#storage-copperwake')).toHaveText('Pockets: 0 · Chest: 1');
 await chest.getByRole('button',{name:'Take 1 copperwake',exact:true}).click();await expect(chest.locator('#storage-copperwake')).toHaveText('Pockets: 1 · Chest: 0');
});

test('a side table cannot enclose the window seat and the safe arrangement survives reload',async({page})=>{
 const save=await atExpansionCounter();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,1,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('e');await page.getByRole('button',{name:'Window seat · 160'}).click();await page.getByRole('button',{name:'Cedar side table · 120'}).click();
 await expect(page.locator('#balance')).toHaveText('300');
 await page.getByRole('button',{name:'Enter cottage'}).click();await page.locator('#arrange-cottage').click();
 await expect(page.locator('#arrange-cottage')).toHaveText('Furniture: Framed window');
 const seat=page.getByRole('dialog',{name:'Arrange window seat'});
 await page.getByRole('button',{name:'Arrange window seat'}).click();await seat.getByRole('button',{name:'Rotate seat'}).click();
 await seat.getByRole('button',{name:'Column 1, row 1',exact:true}).click();
 await seat.getByRole('button',{name:'Apply window seat arrangement'}).click();
 await page.getByRole('button',{name:'Arrange side table'}).click();
 const table=page.getByRole('dialog',{name:'Arrange cedar side table'});
 await expect(table.getByRole('button',{name:'Column 1, row 3 blocked'})).toBeDisabled();
 await table.getByRole('button',{name:'Column 4, row 3',exact:true}).click();
 await table.getByRole('button',{name:'Apply side table arrangement'}).click();
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.getByRole('button',{name:'Arrange side table'}).click();
 await expect(table.getByRole('button',{name:'Column 1, row 3 blocked'})).toBeDisabled();
 await expect(page.locator('#table-placement-status')).toHaveText('Column 4, row 3');
 await page.keyboard.press('Escape');await page.getByRole('button',{name:'Arrange window seat'}).click();
 await expect(page.locator('#seat-status')).toHaveText('Column 1, row 1 · vertical');
 await expect(page.locator('#balance')).toHaveText('300');
});

test('legacy enclosed seat snapshot loads intact and guides safe recovery',async({page})=>{
 const save=(await readFile(new URL('../tests/fixtures/legacy-corner-seat.hex',import.meta.url),'utf8')).trim();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,1,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 const seat=page.getByRole('dialog',{name:'Arrange window seat'});
 await page.getByRole('button',{name:'Arrange window seat'}).click();
 await seat.getByRole('button',{name:'Stow window seat'}).click();
 await expect(page.locator('#seat-status')).toHaveText('Move or stow the side table first.');
 await expect(seat.getByRole('button',{name:'Apply window seat arrangement'})).toBeDisabled();
 await page.keyboard.press('Escape');
 await page.getByRole('button',{name:'Arrange side table'}).click();
 await expect(page.locator('#table-placement-status')).toHaveText('This position blocks access.');
 await page.getByRole('button',{name:'Stow side table'}).click();await page.getByRole('button',{name:'Apply side table arrangement'}).click();
 await page.reload();await page.getByRole('button',{name:'Arrange window seat'}).click();
 await expect(page.locator('#seat-status')).toHaveText('Column 1, row 1 · vertical');
 await seat.getByRole('button',{name:'Stow window seat'}).click();await seat.getByRole('button',{name:'Apply window seat arrangement'}).click();
 await expect(page.locator('#balance')).toHaveText('300');
});

test('original island mail arrives only at forward dawn, read state and archive survive reload',async({page})=>{
 const save=(await readFile(new URL('../tests/fixtures/side-table-counter.hex',import.meta.url),'utf8')).trim();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,3,5,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 const shortcut=page.locator('#mail-shortcut');await expect(shortcut).toHaveText('Island mail · 1 unread');
 await shortcut.click();const mail=page.getByRole('dialog',{name:'Island mail'});
 await expect(mail.locator('#mail-summary')).toHaveText('1 unread · 1 / 7 postcards');
 await expect(mail.locator('article h3')).toHaveText('Alder Finch · New');
 await expect(mail.locator('time')).toHaveText('2027-01-03');
 const text=await mail.locator('article p').innerText();expect(text.length).toBeGreaterThan(40);
 await page.keyboard.press('j');await expect(page.getByRole('dialog',{name:'Nature journal'})).not.toBeVisible();
 await mail.getByRole('button',{name:'Read postcard from Alder Finch, 2027-01-03'}).click();
 await expect(mail.locator('#mail-summary')).toHaveText('0 unread · 1 / 7 postcards');
 await page.reload();await shortcut.click();await expect(mail.locator('article p')).toHaveText(text);
 await expect(mail.locator('article h3')).toHaveText('Alder Finch · Read');
 await page.clock.setFixedTime(new Date(2027,0,4,4,59));await expect(mail.locator('#mail-summary')).toHaveText('0 unread · 1 / 7 postcards');
 await page.clock.setFixedTime(new Date(2027,0,4,5,0));await expect(mail.locator('#mail-summary')).toHaveText('1 unread · 2 / 7 postcards',{timeout:5000});
 await expect(mail.locator('time').first()).toHaveText('2027-01-04');await page.keyboard.press('Escape');await expect(mail).not.toBeVisible();
});

test('wildlife calendar switches summer dawn and evening windows live without exposing undiscovered artwork',async({page})=>{
 await page.clock.setFixedTime(new Date(2027,6,1,7,59));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('j');const guide=page.getByRole('list',{name:'Current wildlife windows'});
 await expect(guide.locator('[data-specimen="5"]')).toHaveAttribute('data-active','true');
 await expect(guide.locator('[data-specimen="5"]')).toContainText('Summer dawn fish');
 await expect(page.locator('#copperwake-art')).toBeHidden();
 await page.clock.setFixedTime(new Date(2027,6,1,8,0));await expect(guide.locator('[data-specimen="5"]')).toHaveAttribute('data-active','false',{timeout:5000});
 await expect(guide.locator('[data-specimen="0"]')).toHaveAttribute('data-active','true');
 await page.clock.setFixedTime(new Date(2027,10,1,18,0));await expect(guide.locator('[data-specimen="1"]')).toHaveAttribute('data-active','true',{timeout:5000});
 await expect(guide.locator('[data-specimen="4"]')).toHaveAttribute('data-active','false');
});

test('weather outlook crosses midnight and forecasts the actual next island condition',async({page})=>{
 await page.clock.setFixedTime(new Date(2027,10,30,23,59));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.locator('#weather-outlook summary').click();
 const rows=page.getByRole('list',{name:'Upcoming island weather'}).locator('li');
 await expect(rows).toHaveCount(2);await expect(rows.first()).toContainText('Dec 1, 2027 · 00:00');
 await expect(rows.last()).toContainText('Dec 1, 2027 · 03:00');
 const incoming=(await rows.first().innerText()).split(' · ').at(-1);
 await page.clock.setFixedTime(new Date(2027,11,1,0,0));
 await expect(page.locator('#island-weather')).toHaveText(incoming,{timeout:5000});
 await expect(rows.first()).toContainText('Dec 1, 2027 · 03:00');
 await expect(rows.last()).toContainText('Dec 1, 2027 · 06:00');
});

test('neighbor banter varies by adopted island day and remains stable on repeat conversation',async({page})=>{
 const save=await atAlder();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,6,1,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 const dialogue=page.locator('#resident-dialogue');
 await page.keyboard.press('e');const first=await dialogue.innerText();expect(first.length).toBeGreaterThan(20);
 await page.getByRole('button',{name:'See you around!'}).click();await page.keyboard.press('e');await expect(dialogue).toHaveText(first);
 await page.getByRole('button',{name:'See you around!'}).click();
 await page.clock.setFixedTime(new Date(2027,6,2,12,0));await expect(page.locator('#island-clock')).toContainText('Jul 2, 2027',{timeout:5000});
 await page.keyboard.press('e');await expect(dialogue).not.toHaveText(first);
 const second=await dialogue.innerText();await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('e');await expect(dialogue).toHaveText(second);
});

test('Tideglass Trail stamps the final visited shore, unlocks a keepsake, and preserves it offline and next week',async({page,context})=>{
 const save=await atFinalTrailStation();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,2,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 const shortcut=page.locator('#trail-shortcut');await expect(shortcut).toHaveText('Tideglass Trail · 3/4');await shortcut.click();
 const journal=page.getByRole('dialog',{name:'Nature journal'});await expect(journal.locator('#trail-status')).toContainText('West shell cove');
 await journal.getByRole('button',{name:'Stamp this shore'}).click();
 await expect(journal.locator('#trail-feedback')).toHaveText('Trail complete! Seasonal keepsake recorded.');await expect(journal.locator('[data-keepsake="0"]')).toContainText('Collected');
 await expect(journal.locator('#trail-completed')).toHaveText('1 completed trails');await expect(journal.locator('#trail-stamp')).toBeDisabled();
 await expect(page.locator('#balance')).toHaveText('0');await page.waitForFunction(()=>navigator.serviceWorker.controller!==null);
 await context.setOffline(true);await page.reload();await shortcut.click();await expect(journal.locator('[data-keepsake="0"]')).toContainText('Collected');await expect(journal.locator('#trail-stamp')).toBeDisabled();
 await page.clock.setFixedTime(new Date(2027,0,9,12,0));await expect(journal.locator('#trail-stamp')).toBeEnabled({timeout:5000});await expect(journal.locator('[data-keepsake="0"]')).toContainText('Collected');
 await expect(shortcut).toHaveText('Tideglass Trail · 0/4');
});

test('earned Tideglass keepsake is physically displayed in the cottage and survives offline reload',async({page,context})=>{
 const save=await atTrailGallery();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,2,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await expect(page.locator('#scene-label')).toBeVisible();
 const canvas=page.locator('#world');
 // Compare exact palette pixels in memory. No screenshot is written.
 const count=()=>canvas.evaluate(c=>{const d=c.getContext('2d').getImageData(0,0,c.width,c.height).data;let n=0;for(let i=0;i<d.length;i+=4)if(d[i]===164&&d[i+1]===214&&d[i+2]===229&&d[i+3]===255)n++;return n;});
 await expect.poll(count).toBeGreaterThan(5);
 const original=await count();await page.waitForFunction(()=>navigator.serviceWorker.controller!==null);await context.setOffline(true);
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await expect.poll(count).toBe(original);
 await page.keyboard.press('j');await expect(page.locator('[data-keepsake="0"]')).toContainText('Collected');
});

test('free reviewed explorer appearance previews without mutation, commits only actor geometry, and persists',async({page})=>{
 const save=await atCounterWithGoods();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.getByRole('button',{name:'3D preview'}).click();const gl=page.locator('#world-3d');await expect(gl).toBeVisible();
 await expect.poll(async()=>Number(await gl.getAttribute('data-actor-uploads'))).toBeGreaterThan(0);
 const uploads=await gl.getAttribute('data-actor-uploads'),terrain=await gl.getAttribute('data-geometry-uploads');
 await page.getByRole('button',{name:'Save island'}).click();const before=await page.evaluate(()=>localStorage.getItem('driftwillow:island:v1'));
 const open=page.getByRole('button',{name:'Explorer appearance'});await open.click();const menu=page.getByRole('dialog',{name:'Explorer appearance'});
 await menu.getByRole('button',{name:'Rich umber'}).click();await menu.getByRole('button',{name:'Short bun'}).click();
 await expect(menu.locator('#preview-skin')).toHaveAttribute('fill','#634135');await expect(gl).toHaveAttribute('data-actor-uploads',uploads);
 await page.keyboard.press('Escape');expect(await page.evaluate(()=>localStorage.getItem('driftwillow:island:v1'))).toBe(before);
 await open.click();await menu.getByRole('button',{name:'Rich umber'}).click();await menu.getByRole('button',{name:'Honey'}).click();await menu.getByRole('button',{name:'Short bun'}).click();
 await menu.getByRole('button',{name:'Apply appearance'}).click();await expect(menu).not.toBeVisible();
 await expect(gl).toHaveAttribute('data-actor-uploads',String(Number(uploads)+1));await expect(gl).toHaveAttribute('data-geometry-uploads',terrain);
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await open.click();
 await expect(menu.getByRole('button',{name:'Rich umber'})).toHaveAttribute('aria-pressed','true');
 await expect(menu.getByRole('button',{name:'Short bun'})).toHaveAttribute('aria-pressed','true');
});

test('island flourishing review reflects genuine donations and remains read-only across offline reload',async({page,context})=>{
 const save=await atFossilSite(true);
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,1,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('e');await page.getByRole('button',{name:'Save island'}).click();
 const baseline=await page.evaluate(()=>localStorage.getItem('driftwillow:island:v1'));
 await page.keyboard.press('j');const summary=page.locator('#island-review-summary');
 const rows=page.getByRole('list',{name:'Island flourishing measures'}).locator('li');
 await expect(rows).toHaveCount(5);await expect(rows.nth(3)).toContainText('0 / 20');
 const before=await summary.innerText();
 await expect(rows.nth(3)).toContainText('Donate each of the six distinct specimens');
 expect(await page.evaluate(()=>localStorage.getItem('driftwillow:island:v1'))).toBe(baseline);
 await page.getByRole('button',{name:'Close journal'}).click();
 await page.getByRole('button',{name:'Donate fossil'}).click();
 await expect(page.locator('#message')).toContainText('now in the island collection');
 await page.keyboard.press('j');await expect(rows.nth(3)).toContainText('3 / 20');
 expect(await summary.innerText()).not.toBe(before);const after=await summary.innerText();
 await page.waitForFunction(()=>navigator.serviceWorker.controller!==null);await context.setOffline(true);
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('j');
 await expect(summary).toHaveText(after);await expect(rows.nth(3)).toContainText('3 / 20');
});

for(const [item,day,reward] of [['stone',7,90],['wood',14,110]]){
 test('Mira '+item+' request uses the accepted material and persists payment exactly once',async({page,context})=>{
  const save=(await readFile(new URL('../tests/fixtures/mira-'+item+'-request.hex',import.meta.url),'utf8')).trim();
  await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
  await page.clock.setFixedTime(new Date(2027,0,day,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
  await page.keyboard.press('e');const dialog=page.getByRole('dialog',{name:'Mira Sedge'});
  await expect(dialog.locator('#mira-errand-description')).toContainText('Reward: '+reward);
  await dialog.getByRole('button',{name:'Accept '+item+' errand'}).click();await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');
  await page.keyboard.press('e');await dialog.getByRole('button',{name:'Deliver '+item}).click();await expect(dialog.locator('#mira-errand-feedback')).toContainText(reward+' island coins');
  await expect(dialog.locator('#mira-errand-description')).toContainText('Completed: 1');await page.keyboard.press('Escape');
  await expect(page.locator('#balance')).toHaveText(String(20+reward));
  await page.waitForFunction(()=>navigator.serviceWorker.controller!==null);await context.setOffline(true);await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');
  await expect(page.locator('#balance')).toHaveText(String(20+reward));await page.keyboard.press('e');
  await expect(dialog.getByRole('button',{name:'Deliver '+item})).toBeHidden();
 });
}

test('a material errand open at 5 AM expires without accepting or paying the next day',async({page})=>{
 const save=(await readFile(new URL('../tests/fixtures/mira-stone-request.hex',import.meta.url),'utf8')).trim();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,8,4,59));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('e');const dialog=page.getByRole('dialog',{name:'Mira Sedge'});
 await dialog.getByRole('button',{name:'Accept stone errand'}).click();
 await expect(dialog.getByRole('button',{name:'Deliver stone'})).toBeVisible();
 await page.clock.setFixedTime(new Date(2027,0,8,5,0));
 await expect(dialog.locator('#resident-greeting')).toContainText('A new island day began',{timeout:5000});
 await expect(dialog.getByRole('button',{name:'Deliver stone'})).toBeHidden();
 await expect(dialog.locator('#gift-alder')).toBeHidden();
 await page.keyboard.press('Escape');await expect(page.locator('#balance')).toHaveText('20');
 await page.keyboard.press('e');await expect(dialog.getByRole('button',{name:'Accept twig errand'})).toBeVisible();
 await expect(dialog.locator('#mira-errand-description')).toContainText('Completed: 0');
});

test('Northlight pier purchase updates one cached island mesh and map, spends earned coins once, and survives offline reload',async({page,context})=>{
 const save=await atExpansionCounter();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await page.getByRole('button',{name:'3D preview'}).click();
 const gl=page.locator('#world-3d');await expect.poll(async()=>Number(await gl.getAttribute('data-geometry-uploads'))).toBeGreaterThan(0);
 const uploads=Number(await gl.getAttribute('data-geometry-uploads'));
 await page.keyboard.press('e');await page.getByRole('button',{name:'Northlight pier · 240'}).click();
 await expect(page.locator('#balance')).toHaveText('340');await expect(gl).toHaveAttribute('data-geometry-uploads',String(uploads+1));
 await page.getByRole('button',{name:'Northlight pier built'}).click();await expect(page.locator('#balance')).toHaveText('340');
 await expect(gl).toHaveAttribute('data-geometry-uploads',String(uploads+1));
 await page.getByRole('button',{name:'Island atlas',exact:true}).click();const atlas=page.getByRole('dialog',{name:'Island atlas'}),canvas=atlas.locator('canvas'),box=await canvas.boundingBox();
 await canvas.click({position:{x:box.width*15.5/32,y:box.height*.5/32}});await expect(atlas.locator('#atlas-detail')).toContainText('Northlight pier');
 await page.keyboard.press('Escape');await page.waitForFunction(()=>navigator.serviceWorker.controller!==null);await context.setOffline(true);await page.reload();
 await expect(page.locator('#ready')).toHaveText('Island ready');await expect(page.locator('#balance')).toHaveText('340');await page.keyboard.press('e');await expect(page.getByRole('button',{name:'Northlight pier built'})).toBeVisible();
});
test('walk onto the real Northlight pier, fish into open water, and restore the exact pier position',async({page})=>{
 const save=await atNorthlightPier();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.down('w');await page.waitForTimeout(500);await page.keyboard.up('w');
 await page.getByRole('button',{name:'Save island'}).click();
 const position=await page.evaluate(()=>{const hex=localStorage.getItem('driftwillow:island:v1');return parseInt(hex.slice(30,32)+hex.slice(28,30)+hex.slice(26,28)+hex.slice(24,26),16);});
 expect(position).toBeLessThan(1000);await page.locator('#rod').click();await page.keyboard.press('e');await expect(page.locator('#message')).toContainText('Cast out');
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await page.getByRole('button',{name:'Save island'}).click();
 const restored=await page.evaluate(()=>{const hex=localStorage.getItem('driftwillow:island:v1');return parseInt(hex.slice(30,32)+hex.slice(28,30)+hex.slice(26,28)+hex.slice(24,26),16);});
 expect(restored).toBe(position);
});

test('Northlight Catch Day records three actual pier fish and one seasonal pennant, with offline reward persistence',async({page,context})=>{
 const save=await atNorthlightPier();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,17,8,30));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.down('w');await page.waitForTimeout(500);await page.keyboard.up('w');await page.locator('#rod').click();
 for(let i=0;i<3;i++){await page.keyboard.press('e');await expect(page.locator('#message')).toHaveText('A bite! Reel in now.');await page.keyboard.press('e');await expect(page.locator('#message')).toHaveText('You caught a coastal silverfin!');}
 await page.keyboard.press('j');await expect(page.locator('#catch-day-progress')).toHaveText('3 / 3 fish landed');await expect(page.locator('#catch-day-claim')).toBeEnabled();
 await page.locator('#catch-day-claim').click();await expect(page.locator('#catch-day-feedback')).toContainText('120 island coins');await expect(page.locator('#catch-day-claim')).toBeDisabled();
 await expect(page.locator('[data-pennant="0"]')).toContainText('Collected');await expect(page.locator('#balance')).toHaveText('460');
 await page.keyboard.press('Escape');await page.waitForFunction(()=>navigator.serviceWorker.controller!==null);await context.setOffline(true);await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');
 await expect(page.locator('#balance')).toHaveText('460');await expect(page.locator('#fish-count')).toHaveText('3');await page.keyboard.press('j');
 await expect(page.locator('#catch-day-status')).toHaveText('Your reward is claimed.');await expect(page.locator('[data-pennant="0"]')).toContainText('Collected');
});

test('earned Northlight seasonal pennant is visible in the cottage and survives offline reload',async({page,context})=>{
 const save=await atFishingPennantGallery();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,17,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 const canvas=page.locator('#world');
 // The shared seasonal palette must actually appear in the rendered room; retain no screenshot.
 const count=()=>canvas.evaluate(c=>{const d=c.getContext('2d').getImageData(0,0,c.width,c.height).data;let n=0;for(let i=0;i<d.length;i+=4)if(d[i]===54&&d[i+1]===94&&d[i+2]===128&&d[i+3]===255)n++;return n;});
 await expect.poll(count).toBeGreaterThan(5);
 const original=await count();await page.waitForFunction(()=>navigator.serviceWorker.controller!==null);await context.setOffline(true);
 await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await expect.poll(count).toBe(original);
 await page.setViewportSize({width:360,height:800});await expect.poll(count).toBeGreaterThan(5);
 await page.keyboard.press('j');await expect(page.locator('[data-pennant="0"]')).toContainText('Collected');
});

test('upcoming island event calendar follows opening and closing boundaries offline',async({page,context})=>{
 await page.clock.setFixedTime(new Date(2027,0,2,4,59));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.locator('#event-calendar summary').click();const trail=page.locator('[data-event="0"]'),catchDay=page.locator('[data-event="1"]');
 await expect(trail).toHaveText('Tideglass Trail · Jan 2, 2027 · 05:00–22:00');await expect(catchDay).toContainText('Build Northlight pier first');
 await page.clock.setFixedTime(new Date(2027,0,2,5,0));await expect(trail).toContainText('Open now',{timeout:5000});
 await page.clock.setFixedTime(new Date(2027,0,2,22,0));await expect(trail).toContainText('Jan 9, 2027',{timeout:5000});
 await page.waitForFunction(()=>navigator.serviceWorker.controller!==null);await context.setOffline(true);await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await page.locator('#event-calendar summary').click();
 await expect(trail).toHaveText('Tideglass Trail · Jan 9, 2027 · 05:00–22:00');await expect(catchDay).toContainText('Jan 17, 2027');
});

test('new pier builder and catch-day stamps can be claimed once and retain their identities offline',async({page,context})=>{
 const save=(await readFile(new URL('../tests/fixtures/catch-day-ready.hex',import.meta.url),'utf8')).trim();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,17,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('j');
 const journal=page.getByRole('dialog',{name:'Nature journal'}),pier=journal.locator('#milestone-list li').filter({hasText:'Pier builder'}),catchDay=journal.locator('#milestone-list li').filter({hasText:'Northlight catch'});
 await expect(pier).toContainText('Complete');await expect(catchDay).toContainText('0 / 1');
 await pier.getByRole('button',{name:/Claim stamp/}).click();await expect(pier).toContainText('Claimed');
 await journal.locator('#catch-day-claim').click();await expect(journal.locator('#catch-day-feedback')).toContainText('120 island coins');
 // Rewarding the event must immediately refresh the open journal.
 await expect(catchDay).toContainText('Complete');
 await catchDay.getByRole('button',{name:/Claim stamp/}).click();await expect(catchDay).toContainText('Claimed');
 await expect(journal.locator('#island-stamps')).toHaveText('2 island stamps');
 await page.keyboard.press('Escape');await expect(page.locator('#balance')).toHaveText('460');await page.waitForFunction(()=>navigator.serviceWorker.controller!==null);
 await context.setOffline(true);await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('j');
 await expect(pier).toContainText('Claimed');await expect(catchDay).toContainText('Claimed');await expect(journal.locator('#island-stamps')).toHaveText('2 island stamps');
});

test('earned chest expansion spends three stamps once and stores over 100 real items offline',async({page,context})=>{
 const save=await atStorageUpgradeCounter();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.install({time:new Date(2027,0,31,12,0)});await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('j');const journal=page.getByRole('dialog',{name:'Nature journal'});
 for(const title of ['Shorecomber','Patient angler','Room to grow'])await journal.locator('#milestone-list li').filter({hasText:title}).getByRole('button',{name:/Claim stamp/}).click();
 await expect(journal.locator('#island-stamps')).toHaveText('3 island stamps');await page.keyboard.press('Escape');
 await page.keyboard.press('e');await page.getByRole('button',{name:'Home chest expansion · 3 stamps'}).click();
 await expect(page.locator('#message')).toContainText('200 items');await page.getByRole('button',{name:'Home chest expansion owned'}).click();
 await expect(page.locator('#message')).toContainText('already expanded');
 await page.keyboard.press('j');await expect(journal.locator('#island-stamps')).toHaveText('0 island stamps');await page.keyboard.press('Escape');
 await page.keyboard.press('e');await expect(page.locator('#scene-label')).toContainText('8 × 7');
 for(let n=0;n<120&&!((await page.locator('#context-hint').textContent())||'').includes('Open home storage');n++){await page.keyboard.down('w');await page.clock.runFor(50);await page.keyboard.up('w');}
 await expect(page.locator('#context-hint')).toContainText('Open home storage');
 await page.keyboard.press('e');const chest=page.getByRole('dialog',{name:'Home storage'});await expect(chest.locator('#storage-capacity')).toHaveText('0 / 200 items stored');
 for(let n=1;n<=12;n++)await chest.getByRole('button',{name:'Store 10 shells',exact:true}).click();
 await expect(chest.locator('#storage-capacity')).toHaveText('120 / 200 items stored');await expect(chest.locator('#storage-shells')).toHaveText('Pockets: 0 · Chest: 120');
 await page.keyboard.press('Escape');await page.waitForFunction(()=>navigator.serviceWorker.controller!==null);await context.setOffline(true);await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('e');
 await expect(chest.locator('#storage-capacity')).toHaveText('120 / 200 items stored');await chest.getByRole('button',{name:'Take 10 shells',exact:true}).click();
 await expect(chest.locator('#storage-shells')).toHaveText('Pockets: 10 · Chest: 110');
});

test('expanded home chest has an original sea-glass palette visible offline on the same tile',async({page,context})=>{
 const save=(await readFile(new URL('../tests/fixtures/dw72-expanded-chest.hex',import.meta.url),'utf8')).trim();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 const count=()=>page.locator('#world').evaluate(c=>{const d=c.getContext('2d').getImageData(0,0,c.width,c.height).data;let n=0;for(let i=0;i<d.length;i+=4)if(d[i]===56&&d[i+1]===92&&d[i+2]===97&&d[i+3]===255)n++;return n;});
 await expect.poll(count).toBeGreaterThan(5);const original=await count();
 await page.waitForFunction(()=>navigator.serviceWorker.controller!==null);await context.setOffline(true);await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await expect.poll(count).toBe(original);
 await page.keyboard.press('e');await expect(page.locator('#storage-capacity')).toHaveText('120 / 200 items stored');
});

test('reviewed maximum chest movement transfers 120 items in one click and rejects stale quantities',async({page,context})=>{
 const save=(await readFile(new URL('../tests/fixtures/dw72-expanded-chest.hex',import.meta.url),'utf8')).trim();
 await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('e');
 const chest=page.getByRole('dialog',{name:'Home storage'});
 const take=chest.locator('[data-storage-kind="1"][data-store="0"][data-storage-max]'),store=chest.locator('[data-storage-kind="1"][data-store="1"][data-storage-max]');
 await expect(take).toHaveText('Take maximum (120)');await expect(store).toBeDisabled();
 // A deliberately stale presented count must not transfer a different quantity.
 await take.evaluate(b=>b.dataset.count='119');await take.click();
 await expect(chest.locator('#storage-feedback')).toHaveText('Storage changed. Review the new maximum.');await expect(chest.locator('#storage-capacity')).toHaveText('120 / 200 items stored');
 await take.click();await expect(chest.locator('#storage-shells')).toHaveText('Pockets: 120 · Chest: 0');await expect(take).toBeDisabled();
 await expect(store).toHaveText('Store maximum (120)');await store.click();await expect(chest.locator('#storage-shells')).toHaveText('Pockets: 0 · Chest: 120');
 await page.keyboard.press('Escape');await page.waitForFunction(()=>navigator.serviceWorker.controller!==null);await context.setOffline(true);await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await page.keyboard.press('e');
 await expect(take).toHaveText('Take maximum (120)');await expect(chest.locator('#storage-capacity')).toHaveText('120 / 200 items stored');
});

test('eat a sunpear to lift a rested adult orchard tree, then replant and retain its maturity offline',async({page,context})=>{
 const save=await atMatureTransplantTree();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,0,7,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('g');await expect(page.locator('#context-hint')).toContainText('Eat a sunpear');await page.keyboard.press('i');
 await page.getByRole('button',{name:'Eat sunpear',exact:true}).click();await expect(page.locator('#snack-charges')).toContainText('1 / 3');
 await page.keyboard.press('Escape');await expect(page.locator('#context-hint')).toContainText('Move adult sunpear');await page.keyboard.press('e');
 await expect(page.locator('#message')).toContainText('One landscaping charge used');
 await page.waitForFunction(()=>navigator.serviceWorker.controller!==null);await context.setOffline(true);await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('i');await expect(page.getByLabel(/1 potted mature tree/)).toBeVisible();
 await page.getByRole('button',{name:'Replant mature tree'}).click();await expect(page.locator('#plant-status')).toContainText('three island days');
 const after=await page.evaluate(()=>localStorage.getItem('driftwillow:island:v1'));
 const {instance:{exports:w}}=await WebAssembly.instantiate(await readFile(new URL('../../target/wasm32-unknown-unknown/release/driftwillow_wasm.wasm',import.meta.url)));
 const {restoreSnapshot}=await import('../src/save.js');expect(restoreSnapshot(w,after)).toBe(true);expect(w.orchard_stage(16,15)).toBe(4);expect(w.fruit_status(16,15)).toBe(2);expect(w.transplant_charges()).toBe(0);expect(w.fruit_count()).toBe(0);
});

test('tool ring offers only owned tools and supports fresh controller selection without movement',async({page})=>{
 const save=await atCedarwing();
 await page.addInitScript(value=>{
  if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);
  window.__ringPad=Array(16).fill(false);
  Object.defineProperty(navigator,'getGamepads',{value:()=>[{id:'tool ring pad',mapping:'standard',index:0,axes:[0,0,0,0],buttons:window.__ringPad.map(pressed=>({pressed}))}]});
 },save);
 await page.clock.setFixedTime(new Date(2027,0,1,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('u');const ring=page.getByRole('dialog',{name:'Tool ring'});
 await expect(ring).toBeVisible();await expect(ring.getByRole('button',{name:'Twig net'})).toBeEnabled();await expect(ring.getByRole('button',{name:'Stone axe'})).toBeDisabled();
 await ring.getByRole('button',{name:'Twig net'}).click();await expect(ring).not.toBeVisible();await expect(page.locator('#net')).toHaveAttribute('aria-pressed','true');
 await expect(page.locator('#tool-ring-open')).toBeFocused();await page.evaluate(()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve))));
 await page.keyboard.down('e');await expect(page.locator('#action')).toHaveAttribute('data-net-aiming','true');
 await page.keyboard.press('u');await expect(ring).toBeVisible();await expect(page.locator('#action')).toHaveAttribute('data-net-aiming','false');await page.keyboard.up('e');
 await ring.getByRole('button',{name:'Hands'}).click();await expect(page.locator('#net')).toHaveAttribute('aria-pressed','false');
 await page.waitForTimeout(100);await page.evaluate(()=>window.__ringPad[13]=true);await expect(ring).toBeVisible();
 await page.evaluate(()=>window.__ringPad[13]=false);await page.waitForTimeout(100);
 // Focus goes to Hands; use fresh right presses until the owned net is reached, then confirm.
 await page.evaluate(()=>window.__ringPad[15]=true);await page.waitForTimeout(80);await page.evaluate(()=>window.__ringPad[15]=false);await page.waitForTimeout(80);
 await expect(ring.getByRole('button',{name:'Twig net'})).toBeFocused();
 await page.evaluate(()=>window.__ringPad[1]=true);await expect(ring).not.toBeVisible();await expect(page.locator('#net')).toHaveAttribute('aria-pressed','true');
 await page.evaluate(()=>window.__ringPad.fill(false));
 await page.keyboard.press('u');await expect(ring).toBeVisible();
 await page.evaluate(()=>window.dispatchEvent(new Event('blur')));
 await expect(ring).not.toBeVisible();await expect(page.locator('#pause-screen')).toBeVisible();
 await page.getByRole('button',{name:'Resume island'}).click();await expect(page.locator('#pause-screen')).not.toBeVisible();

});

test('friendship portrait unlocks after a real twelfth daily greeting and persists offline',async({page,context})=>{
 const save=await beforeMiraPortrait();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,1,12,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('j');const row=page.locator('#memento-list li').filter({hasText:'Mira Sedge'});await expect(row).toContainText('11 / 12');
 await page.keyboard.press('Escape');await page.keyboard.press('e');const talk=page.getByRole('dialog',{name:'Mira Sedge'});await expect(talk.locator('#resident-memento-status')).toContainText('portrait earned');
 await page.keyboard.press('Escape');await page.keyboard.press('j');await expect(row).toContainText('Portrait earned');await expect(page.locator('#memento-list li').filter({hasText:'Alder Finch'})).toContainText('0 / 12');
 await page.keyboard.press('Escape');await page.waitForFunction(()=>navigator.serviceWorker.controller!==null);await context.setOffline(true);await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');
 await page.keyboard.press('j');await expect(row).toContainText('Portrait earned');
});

test('earned Mira friendship portrait is drawn on the cottage wall and persists offline',async({page,context})=>{
 const save=await atMiraPortraitGallery();await page.addInitScript(value=>{if(!localStorage.getItem('driftwillow:island:v1'))localStorage.setItem('driftwillow:island:v1',value);},save);
 await page.clock.setFixedTime(new Date(2027,1,12,12,0));await page.goto(path);await expect(page.locator('#ready')).toHaveText('Island ready');
 await expect(page.locator('#scene-label')).toBeVisible();
 const canvas=page.locator('#world'),count=()=>canvas.evaluate(c=>{const d=c.getContext('2d').getImageData(0,0,c.width,c.height).data;let n=0;for(let i=0;i<d.length;i+=4)if(d[i]===121&&d[i+1]===95&&d[i+2]===114&&d[i+3]===255)n++;return n;});
 await expect.poll(count).toBeGreaterThan(5);const original=await count();
 await page.waitForFunction(()=>navigator.serviceWorker.controller!==null);await context.setOffline(true);await page.reload();await expect(page.locator('#ready')).toHaveText('Island ready');await expect.poll(count).toBe(original);
 await page.keyboard.press('j');await expect(page.locator('#memento-list li').filter({hasText:'Mira Sedge'})).toContainText('Portrait earned');
});

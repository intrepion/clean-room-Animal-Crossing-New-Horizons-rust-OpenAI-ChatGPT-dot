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

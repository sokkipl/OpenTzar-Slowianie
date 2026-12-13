const {chromium}=require('playwright-core');
const {pathToFileURL}=require('url');
const assert=require('node:assert/strict');
(async()=>{
 const b=await chromium.launch({channel:'chrome',headless:true});
 try {
 const p=await b.newPage();
 const errors=[];
 p.on('pageerror',e=>errors.push(String(e)));
 await p.goto(pathToFileURL('trial case/3_WYNIKI.html').href);
 const load=async(i,side,frames)=>{
  const row='map=1 side='+side+' frames='+frames+' frame_total_ms=3000 simulation_total_ms=30 render_schedule_total_ms=250 frame_max_ms=95\n';
  await p.locator('input').nth(i).setInputFiles({name:'FPS_TEST3_RENDER.log',mimeType:'text/plain',buffer:Buffer.from(row.repeat(20))});
 };
 await load(0,512,90); await load(1,512,120);
 await p.waitForFunction(()=>document.querySelector('output').textContent.includes('33,33%'));
 assert.equal(await p.locator('button').isVisible(),true);
 assert.match(await p.locator('output').textContent(),/25% krócej/);
 await p.locator('button').click();
 await p.waitForFunction(()=>document.querySelector('[role=status]').textContent.length>0);
 await load(1,192,60);
 await p.waitForFunction(()=>document.querySelector('output').textContent.includes('różne rozmiary'));
 assert.equal(await p.locator('button').isVisible(),false);
 await load(1,512,90);
 await p.waitForFunction(()=>document.querySelector('output').textContent.includes('Taki sam'));
 for (let width of [360,1080]) {
  await p.setViewportSize({width,height:800});
  assert.equal(await p.evaluate(()=>document.body.scrollWidth),width);
 }
 assert.deepEqual(errors,[]);
 console.log('Offline report checks passed');
 }finally{await b.close()}
})().catch(err=>{console.error(err);process.exitCode=1});

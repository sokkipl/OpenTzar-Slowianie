const {chromium}=require('playwright')
const fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict')
const root=path.resolve(process.argv[2]||'package/ui')
const assets=new Set(['index.html','portal.js','v6.js','style.css','skin.png','stone.jpg'])
function bridge({supported,offline=false}){
 const requests=[];window.__skirmishCalls=requests
 const handlers=[]
 let assigned=false
 const record={Id:'a'.repeat(32),At:1800000000,Won:true,Civ:4,Mode:'deathmatch',Ticks:24000,Title:'Prawdziwy świat',Side:512,Difficulty:2,Cheats:false}
 const other={...record,Id:'b'.repeat(32),Title:'Mój lokalny test'}
 const pending={...record,Id:'c'.repeat(32),Title:'Oczekująca potyczka',Won:false}
 const account=()=>({Server:offline?null:{OK:true,Wins:assigned?3:2,Losses:1,Rows:assigned?[other,record]:[record],Verified:false},Pending:[pending],Unassigned:assigned?[]:[other],Notice:offline?'Brak synchronizacji':''})
 const chrome=window.chrome||{}
 Object.defineProperty(chrome,'webview',{value:{
  addEventListener(event,fn){if(event==='message')handlers.push(fn)},
  postMessage(q){
   requests.push(q)
   let value,error
   switch(q.Action){
    case 'init':value={Nick:'Kamil',Local:false,Game:true,Test:false,Pair:false,Seat:4,Profile:255,PublicBeta:true};break
    case 'capabilities':value={Enrollment:true,Avatars:true,Remember:true,Social31:true,Skirmish31:supported};break
    case 'stats':value=[{Wins:1,Games:2,Rate:50,Streak:1,Favorite:4,Medal:'Debiutant',Avatar:0}];break
    case 'profile':value=[{Title:'Nowicjusz',Points:3,Counts:[1,0,0,0],Elo:1000,W:0,L:0,Solo:0}];break
    case 'skirmish_profile31':value=account();break
    case 'skirmish_claim31':if(q.Id!==other.Id){error='Fixture wrong record';break}assigned=true;value=account();break
    case 'avatar_get':value={OK:true,Images:{},Presets:Object.fromEntries(q.AvatarNames.map(n=>[n,0]))};break
    case 'presence':value={OK:true};break
    default:error='Unmocked RPC: '+q.Action
   }
   setTimeout(()=>handlers.forEach(h=>h({data:{id:q.id,value,error}})),0)
  }
 },configurable:true})
 window.chrome=chrome
}
async function main(){
 const options={headless:true};if(process.env.OT_CHROMIUM)options.executablePath=process.env.OT_CHROMIUM
 const browser=await chromium.launch(options)
 try{
  for(const [supported,offline] of [[false,false],[true,false],[true,true]]){
   const page=await browser.newPage({viewport:{width:Number(process.env.OT_VIEWPORT_W||1280),height:Number(process.env.OT_VIEWPORT_H||720)}})
   const errors=[];page.on('pageerror',e=>errors.push(String(e)))
   await page.route('https://v6.invalid/**',async route=>{
    const name=new URL(route.request().url()).pathname.slice(1)
    if(!assets.has(name)||!fs.existsSync(path.join(root,name)))return route.fulfill({status:404,body:''})
    await route.fulfill({path:path.join(root,name)})
   })
   await page.addInitScript(bridge,{supported,offline})
   await page.goto('https://v6.invalid/index.html#profile')
   await page.locator('#page h2').getByText('Bitwy',{exact:true}).waitFor({state:'visible'})
   const battle=page.locator('#page section').filter({has:page.locator('h2').getByText('Bitwy',{exact:true})}).last()
   assert((await battle.textContent()).includes('1 / 2'),'competitive profile changed')
   if(!supported){
    assert.equal(await page.locator('#page h2').getByText('Potyczki jednoosobowe',{exact:true}).count(),0)
    assert(!(await page.evaluate(()=>window.__skirmishCalls)).some(q=>q.Action==='skirmish_profile31'))
   }else{
    await page.locator('#page h2').getByText('Potyczki jednoosobowe',{exact:true}).waitFor({state:'visible'})
    const contents=await page.locator('#page').textContent()
    assert(contents.includes('niezweryfikowane')&&contents.includes('Nie zmieniają Elo, Kroniki Chwały ani rankingu kampanii i scenariuszy.'))
    assert(contents.includes('Wyniki lokalne bez przypisania')&&contents.includes('Oczekujące na synchronizację'))
    if(!offline){
     assert(contents.includes('Deathmatch')&&contents.includes('Prawdziwy świat')&&contents.includes('Zwycięstwa2')&&contents.includes('Porażki1'))
     await page.locator('[data-cmd="claimSkirmish31:0"]').click()
     await page.waitForFunction(()=>document.querySelector('#page')?.textContent.includes('Zwycięstwa3'))
     assert.equal(await page.locator('[data-cmd="claimSkirmish31:0"]').count(),0)
     const claim=(await page.evaluate(()=>window.__skirmishCalls)).find(q=>q.Action==='skirmish_claim31')
     assert.equal(claim.Id,'b'.repeat(32));assert(!('Nick' in claim)&&!('Skirmish' in claim)&&!('Session' in claim))
     assert((await battle.textContent()).includes('1 / 2'),'competitive profile changed after assignment')
    }else{
     assert(contents.includes('Brak połączenia z historią konta')&&contents.includes('Brak synchronizacji'))
     assert(await page.locator('[data-cmd="claimSkirmish31:0"]').isVisible())
    }
   }
   assert.deepEqual(errors,[])
   await page.close()
  }
  console.log('PASS real Chromium: legacy profile unchanged, distinct unverified skirmish wins/losses/history, local pending/unassigned, explicit ID-only claim, competitive stats unchanged after claim, offline fallback.')
 }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1})


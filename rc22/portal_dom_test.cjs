const { chromium } = require('playwright')
const fs = require('node:fs')
const path = require('node:path')
const assert = require('node:assert/strict')
const root = path.resolve(process.argv[2] || 'package/ui')
const expectBroken = process.argv.includes('--expect-broken')
const assets = new Set(['index.html','portal.js','v6.js','style.css','skin.png','stone.jpg'])
const urls = ['home','lobby','rooms','rank','tv','profile']
const heads = {
  home:'Wybierz rozgrywkę',lobby:'Lobby',rooms:'Pokoje zwykłe',
  rank:'Ranking bitewny',tv:'TV Tzar',profile:'Mój profil'
}
// A native WebView2 bridge fixture (not a fake DOM): only RPC responses are
// mocked. Chromium loads the exact production HTML/CSP and classic scripts.
function installBridge({profile,nick}){
 const requests = []
 window.__rpc = requests
 const handlers = []
 const s = { Nick:nick,Local:false,Game:true,Test:false,Pair:false,Seat:4,Profile:profile,PublicBeta:true }
 const profileRow={Nick:'Kamil',Title:'Nowicjusz',Elo:1000,W:0,L:0,Solo:0,Points:0,Counts:[0,0,0,0]}
 const stats={Wins:0,Games:0,Rate:0,Streak:0,Favorite:4,Medal:'Brak medalu',Avatar:1}
 const chrome=window.chrome||{}
 Object.defineProperty(chrome,'webview',{value:{
  addEventListener(event,fn){if(event==='message')handlers.push(fn)},
  postMessage(q){
   requests.push(q.Action)
   let value, error
   switch(q.Action){
    case 'init': value=s;break
    case 'capabilities':value={Enrollment:true,Avatars:true};break
    case 'login':s.Nick=q.Nick;value={Nick:q.Nick};break
    case 'logout':s.Nick=null;value=true;break
    case 'contacts':value=[{Nick:'Tester',Blocked:false}];break
    case 'rooms':value=[];break
    case 'hall':value=['Witaj!'];break
    case 'tv21':value=[];break
    case 'stats':value=[stats];break
    case 'profile':value=[profileRow];break
    case 'board': case 'glory': case 'overall': value=[];break
    case 'avatar_get':value={OK:true,Images:{},Presets:Object.fromEntries(q.AvatarNames.map(n=>[n,2]))};break
    default:error='Unmocked RPC: '+q.Action
   }
   setTimeout(()=>handlers.forEach(h=>h({data:{id:q.id,value,error}})),0)
  }
 },configurable:true})
 window.chrome=chrome
}
async function main(){
 const launch={headless:true}
 if(process.env.OT_CHROMIUM) launch.executablePath=process.env.OT_CHROMIUM
 const browser=await chromium.launch(launch)
 try{
  for(const profile of [255,0]){
   for(const initial of [null,'Kamil']){
    for(const entry of urls){
     const page=await browser.newPage({viewport:{width:1425,height:940}})
     const errors=[]
     page.on('pageerror',error=>errors.push(String(error)))
     await page.route('https://v6.invalid/**',async route=>{
      const name=new URL(route.request().url()).pathname.slice(1)
      if(!assets.has(name)||!fs.existsSync(path.join(root,name)))return route.fulfill({status:404,body:''})
      await route.fulfill({path:path.join(root,name)})
     })
     await page.addInitScript(installBridge,{profile,nick:initial})
     await page.goto('https://v6.invalid/index.html#'+entry)
     if(expectBroken){
      await page.waitForTimeout(150)
      assert(errors.some(e=>/emblem.*already been declared/.test(e)),JSON.stringify(errors))
      assert.equal(await page.locator('#page').textContent(),'')
      console.log('REPRO: exact RC2.1 produces blank page and redeclaration error: '+errors.join('; '))
      if(process.env.OT_SCREENSHOT_DIR)await page.screenshot({path:path.join(process.env.OT_SCREENSHOT_DIR,'broken.png')})
      return
     }
     if(initial===null){
      await page.locator('#nick').waitFor({state:'visible'})
      assert(await page.locator('#page').getByText('Konto OpenTzar').isVisible())
      await page.locator('#nick').fill('Kamil')
      await page.locator('#password').fill('Test123456789012345')
      await page.locator('[data-cmd=authenticate]').click()
     }
     await page.locator('#page').getByText(heads[entry],{exact:true}).first().waitFor({state:'visible'})
     assert((await page.locator('#session').textContent()).includes('Kamil'))
     assert(await page.locator('#art > svg').isVisible(),'frame missing')
     assert(await page.locator('#page').isVisible(),'page missing')
     if(entry==='lobby')assert(await page.locator('#page').getByText('Brak otwartych pokoi', {exact:false}).isVisible())
     if(entry==='tv')assert(await page.locator('#page').getByText('Brak meczów dla wybranych filtrów.',{exact:true}).isVisible())
     if(entry==='rank'){
      await page.locator('[data-cmd="board:1"]').click()
      await page.locator('#page h2').getByText('Kronika Chwały').waitFor({state:'visible'})
      assert(await page.locator('#page').getByText('Od 50 punktów chwały.',{exact:true}).isVisible())
     }
     if(entry==='profile'){
      assert(await page.locator('[data-cmd=avatarPick]').isVisible())
      assert(await page.locator('[data-cmd=avatarClear]').isVisible())
     }
     assert.deepEqual(errors,[],entry+' script errors')
     if(profile===255&&initial===null&&process.env.OT_SCREENSHOT_DIR)await page.screenshot({path:path.join(process.env.OT_SCREENSHOT_DIR,entry+'.png')})
     console.log('PASS profile='+profile+' initial='+String(initial)+' entry='+entry+' RPC='+JSON.stringify(await page.evaluate(()=>window.__rpc)))
     await page.close()
    }
   }
  }
  console.log('All 24 entry combinations passed using real Chromium DOM with production CSP and scripts.')
 }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1})


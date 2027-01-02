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
function installBridge({profile,nick,role=null}){
 const requests = []
 window.__rpc = requests
 const handlers = []
 const s = { Nick:nick,Local:false,Game:true,Test:false,Pair:false,Seat:4,Profile:profile,PublicBeta:true }
 const profileRow={Nick:'Kamil',Title:'Nowicjusz',Elo:1000,W:0,L:0,Solo:0,Points:0,Counts:[0,0,0,0]}
 const stats={Wins:0,Games:0,Rate:0,Streak:0,Favorite:4,Medal:'Brak medalu',Avatar:1}
 let room=null
 const lobbyRoom={ID:'fixture-room',Host:role==='guest'?'Tester':'Kamil',Size:4,Side:256,Private:false,TV:300,Chat:[],Config:{Players:8,Bots:Array.from({length:6},()=>({Civ:1,AI:0,Team:0})),Shape:0,Terrain:0,Game:0,Win:0,Fog:true,Pop:200},Players:[{Nick:'Kamil',Civ:4,Team:1,Color:4,Ping:20,Ready:false},{Nick:'Tester',Civ:1,Team:2,Color:7,Ping:30,Ready:false}]}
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
    case 'rooms':value=role==='guest'?[{...lobbyRoom,Config:{...lobbyRoom.Config,Bots:[]},Players:[lobbyRoom.Players[1]]}]:[];break
    case 'create':case 'enter': if(!role){error='Unexpected room';break} room=structuredClone(lobbyRoom);if(role==='guest')room.Players.reverse();value=room;break
    case 'poll':value=room;break
    case 'change':{
     if(!room||q.Kind!==2){error='Unexpected room mutation';break}
     const me=room.Players.find(p=>p.Nick===s.Nick)
     for(let j=0;j<8;j++){me.Color=me.Color%8+1;if(!room.Players.some(p=>p!==me&&p.Color===me.Color))break}
     value=room;break
    }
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
  // Original GOG IMAGES/SCREENS/COMMON/COLOR BARS.BMP (13 x 104 RGB555),
  // SHA256 a1b1f4f1b18c6518159a035521174f3aba3618652ace37f317a5d5057a9fa20f.
  // Samples use native hud.rs center-of-each-bar and Bitmap::decode expansion.
  const expected=['#0000bd','#ce1818','#31b500','#ad00c6','#ffde00','#00b5b5','#ff9c21','#5a5a5a']
  const names=['Niebieski','Czerwony','Zielony','Fioletowy','Żółty','Turkusowy','Pomarańczowy','Szary']
  for(const role of ['owner','guest']){
   const page=await browser.newPage({viewport:{width:1425,height:940}})
   const errors=[]
   page.on('pageerror',error=>errors.push(String(error)))
   await page.route('https://v6.invalid/**',async route=>{
    const name=new URL(route.request().url()).pathname.slice(1)
    if(!assets.has(name)||!fs.existsSync(path.join(root,name)))return route.fulfill({status:404,body:''})
    await route.fulfill({path:path.join(root,name)})
   })
   await page.addInitScript(installBridge,{profile:255,nick:'Kamil',role})
   await page.goto('https://v6.invalid/index.html#lobby')
   await page.locator('[data-cmd="'+(role==='owner'?'create':'enter:0')+'"]').click()
   const chooser=page.locator('[data-cmd="change:2"]')
   const rows=page.locator('#page article .kingdom-swatch')
   await chooser.waitFor({state:'visible'})
   for(const [index,color] of [4,5,6,8,1,2,3,4].entries()){
    if(index)await chooser.click()
    // Polling replaces room DOM; wait for server state, not for a timing delay.
    await page.waitForFunction(c=>document.querySelector('[data-cmd="change:2"] rect')?.getAttribute('fill')===c,expected[color-1])
    const slots=[...(role==='guest'?[7,color]:[color,7]),...Array.from({length:8},(_,i)=>i+1).filter(i=>i!==color&&i!==7)]
    assert.equal(await rows.count(),8)
    for(const [i,slot] of slots.entries()){
     assert.equal(await rows.nth(i).locator('rect').getAttribute('fill'),expected[slot-1],role+' row '+i)
     assert.equal(await rows.nth(i).getAttribute('aria-label'),'Kolor: '+names[slot-1])
    }
    assert.equal(await chooser.getAttribute('aria-label'),'Kolor: '+names[color-1]+'. Kliknij, aby zmienić kolor.')
    assert.equal(await chooser.locator('rect').getAttribute('fill'),expected[color-1])
    assert.equal(await page.locator('#page article [data-avatar]').count(),2,'human avatar regression')
   }
   assert.deepEqual(errors,[],role+' color cycle script errors')
   assert.equal((await page.evaluate(()=>window.__rpc)).filter(x=>x==='change').length,7,'server color change count')
   if(process.env.OT_SCREENSHOT_DIR)await page.screenshot({path:path.join(process.env.OT_SCREENSHOT_DIR,'swatches-'+role+'.png')})
   console.log('PASS '+role+' color cycle; exact original 8 swatches incl six bots, occupied human slot skipped, avatar retained')
   await page.close()
  }
 }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1})


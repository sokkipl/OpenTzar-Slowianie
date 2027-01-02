const { chromium }=require('playwright')
const fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict')
const root=path.resolve(process.argv[2]||'package/ui')
const assets=new Set(['index.html','portal.js','v6.js','style.css','skin.png','stone.jpg'])
function bridge({supported,remembered=false}){
 const requests=[];window.__request31=requests
 const handlers=[]
 let nick=remembered?'Kamil':null,notice='',isFriend=false,declined=false,outgoing=false,blocked=false,invites=[{ID:'invited-room',Host:'Bobby',From:'Bobby',Size:1,Private:true}],messages=[{From:'Bobby',To:'Kamil',Text:'<img onerror=alert(1)>',At:1800000000}]
 const all=()=>[{Nick:'Kamil',Online:true,Self:true,FriendState:'Self',Unread:0},{Nick:'Bobby',Online:true,Self:false,FriendState:blocked?'Blocked':isFriend?'Friend':declined?'None':'Incoming',Unread:1},{Nick:'Carol',Online:false,Self:false,FriendState:outgoing?'Outgoing':'None',Unread:0}]
 let room=null
 function roomFor(host,id){
  const Players=[{Nick:'Kamil',Civ:4,Team:0,Color:1,Ping:30,Ready:false}]
  if(host==='Bobby')Players.unshift({Nick:'Bobby',Civ:1,Team:0,Color:2,Ping:30,Ready:false})
  return {ID:id,Host:host,Size:1,Side:128,Private:true,Start:false,TV:-1,Cup:false,Players,Chat:[],Config:{Players:2,Bots:[],Shape:0,Terrain:0,Game:0,Win:0,Fog:true,Pop:200}}
 }
 const chrome=window.chrome||{}
 Object.defineProperty(chrome,'webview',{value:{
  addEventListener(event,fn){if(event==='message')handlers.push(fn)},
  postMessage(q){
   // Test fixture only; never records real credentials.
   requests.push({...q,Password:q.Password?'synthetic-entered':undefined})
   let value,error
   switch(q.Action){
    case 'init':value={Nick:nick,Local:false,Game:true,Test:false,Pair:false,Seat:4,Profile:255,PublicBeta:true,LoginNotice:''};break
    case 'capabilities':value={Enrollment:true,Avatars:true,Remember:supported,Social31:supported};break
    case 'login':nick=q.Nick;value={Nick:nick,Notice:''};break
    case 'logout':nick=null;value={Notice:''};break
    case 'contacts':value=[];break
    case 'rooms':value=[];break
    case 'hall':value=[];break
    case 'presence':value={OK:true};break
    case 'users31':{
     let rows=all().filter(v=>(q.Kind===1?v.Online:q.Kind===2?v.FriendState==='Friend':q.Kind===3?['Incoming','Outgoing'].includes(v.FriendState):true)&&v.Nick.toLowerCase().includes(String(q.Target||'').toLowerCase()))
     value={OK:true,Rows:rows,Total:rows.length,Page:q.Page,PageSize:50,Requests:declined||isFriend?0:1,Invites:invites};break
    }
    case 'public_profile31':value={...all().find(v=>v.Nick===q.Target),OK:true,Title:'Debiutant',Points:5,Counts:[1,1,0,0],Games:2,Wins:1,Rate:50,Streak:1,Favorite:4,Avatar:0};break
    case 'friend_accept31':isFriend=true;value={OK:true,Message:'Dodano znajomego'};break
    case 'friend_decline31':declined=true;value={OK:true,Message:'Odrzucono zaproszenie'};break
    case 'friend_remove31':isFriend=false;declined=true;value={OK:true};break
    case 'friend_request31':outgoing=true;value={OK:true,Message:'Wysłano zaproszenie'};break
    case 'friend_cancel31':outgoing=false;value={OK:true};break
    case 'ignore':blocked=!blocked;value={Message:'Zapisano'};break
    case 'dm_read31':value={OK:true,Messages:messages,CanSend:true};break
    case 'dm_send31':messages.push({From:'Kamil',To:q.Target,Text:q.Text,At:1800000001});value={OK:true};break
    case 'match_decline31':invites=[];value={OK:true,Message:'Odrzucono zaproszenie'};break
    case 'create':room=roomFor('Kamil','created-room');value=room;break
    case 'invite':value={Message:'Zaproszenie dostępne na liście pokoi'};break
    case 'enter':room=roomFor('Bobby',q.Match);invites=[];value=room;break
    case 'poll':value=room;break
    case 'leave':room=null;value={Message:'Opuszczono pokój'};break
    case 'avatar_get':value={OK:true,Images:{},Presets:Object.fromEntries(q.AvatarNames.map(n=>[n,2]))};break
    default:error='Unmocked RPC: '+q.Action
   }
   setTimeout(()=>handlers.forEach(h=>h({data:{id:q.id,value,error}})),0)
  }
 },configurable:true})
 window.chrome=chrome
}
async function pageFor(browser,fixture){
 const page=await browser.newPage({viewport:{width:Number(process.env.OT_VIEWPORT_W||1425),height:Number(process.env.OT_VIEWPORT_H||940)}})
 const errors=[]
 page.on('pageerror',e=>errors.push(String(e)))
 await page.route('https://v6.invalid/**',async route=>{
  const name=new URL(route.request().url()).pathname.slice(1)
  if(!assets.has(name)||!fs.existsSync(path.join(root,name)))return route.fulfill({status:404,body:''})
  await route.fulfill({path:path.join(root,name)})
 })
 await page.addInitScript(bridge,fixture)
 await page.goto('https://v6.invalid/index.html#lobby')
 return {page,errors}
}
const cmd=(page,name)=>page.locator('[data-cmd="'+name+'"]')
const textVisible=(page,s)=>page.locator('#page').getByText(s,{exact:true}).first().waitFor({state:'visible'})
async function users(page){
 await page.locator('[data-do="go:users"]').click()
 await textVisible(page,'Użytkownicy')
}
async function main(){
 const opts={headless:true};if(process.env.OT_CHROMIUM)opts.executablePath=process.env.OT_CHROMIUM
 const browser=await chromium.launch(opts)
 try{
  // Old server: new affordances are absent.
  const legacy=await pageFor(browser,{supported:false})
  await legacy.page.locator('#nick').waitFor({state:'visible'})
  assert.equal(await legacy.page.locator('#remember31').count(),0)
  assert.equal(await legacy.page.locator('[data-do="go:users"]').count(),0)
  assert.deepEqual(legacy.errors,[]);await legacy.page.close()

  const {page,errors}=await pageFor(browser,{supported:true})
  await page.locator('#remember31').waitFor({state:'visible'})
  assert.equal(await page.locator('#remember31').isChecked(),false)
  await page.locator('#remember31').check()
  await page.locator('#nick').fill('Kamil');await page.locator('#password').fill('synthetic-password-only')
  await cmd(page,'authenticate').click();await textVisible(page,'Lobby')
  assert((await page.evaluate(()=>window.__request31)).find(r=>r.Action==='login').Remember===true)
  assert.deepEqual(await page.evaluate(()=>[localStorage.length,sessionStorage.length]),[0,0])
  assert.equal(await page.locator('#password').count(),0)
  await users(page)
  await textVisible(page,'Bobby');await textVisible(page,'Carol')
  await cmd(page,'directoryMode31:1').click()
  await page.waitForFunction(()=>!Array.from(document.querySelectorAll('#page article b')).some(x=>x.textContent==='Carol'))
  await cmd(page,'directoryMode31:0').click();await textVisible(page,'Carol')
  await cmd(page,'userOpen31:1').click()
  await textVisible(page,'Profil publiczny');assert((await page.locator('#page').textContent()).includes('Debiutant'))
  assert(await cmd(page,'userFriendAccept31').isVisible())
  await cmd(page,'userFriendAccept31').click()
  await cmd(page,'userFriendRemove31').waitFor({state:'visible'})
  await cmd(page,'userMessage31').click()
  await textVisible(page,'Prywatne wiadomości')
  await textVisible(page,'<img onerror=alert(1)>')
  assert.equal(await page.locator('.private-chat31 img').count(),0,'DM injected HTML')
  await page.locator('#privateText31').fill('Cześć z testu')
  await cmd(page,'dmSend31').click();await textVisible(page,'Cześć z testu')
  assert((await page.evaluate(()=>window.__request31)).some(r=>r.Action==='dm_send31'&&r.Target==='Bobby'&&r.Text==='Cześć z testu'))
  await cmd(page,'userProfileBack31').click();await cmd(page,'userInvite31').click()
  await textVisible(page,'Gracze　1 / 2')
  assert((await page.evaluate(()=>window.__request31)).some(r=>r.Action==='invite'&&r.Target==='Bobby'))
  await cmd(page,'leave').click();await textVisible(page,'Lobby')
  await users(page)
  // Incoming invite is still available in this fixture; accept joins room.
  await cmd(page,'matchAccept31:0').click();await textVisible(page,'Gracze　2 / 2')
  assert((await page.evaluate(()=>window.__request31)).some(r=>r.Action==='enter'&&r.Match==='invited-room'))
  await cmd(page,'leave').click();await textVisible(page,'Lobby')
  await users(page);await cmd(page,'userOpen31:2').click()
  await cmd(page,'userFriendRequest31').waitFor({state:'visible'})
  await cmd(page,'userFriendRequest31').click();await cmd(page,'userFriendCancel31').waitFor({state:'visible'})
  await cmd(page,'userFriendCancel31').click();await cmd(page,'userFriendRequest31').waitFor({state:'visible'})
  assert(await cmd(page,'userMessage31').isVisible(),'nonfriend DM action missing')
  await cmd(page,'logout').click();await page.locator('#remember31').waitFor({state:'visible'})
  assert.deepEqual(await page.evaluate(()=>[localStorage.length,sessionStorage.length]),[0,0])
  assert.deepEqual(errors,[]);await page.close()

  const remembered=await pageFor(browser,{supported:true,remembered:true})
  await textVisible(remembered.page,'Lobby')
  assert.equal(await remembered.page.locator('#password').count(),0)
  assert(!(await remembered.page.evaluate(()=>window.__request31)).some(r=>r.Action==='login'),'restored session requested password')
  await users(remembered.page)
  await cmd(remembered.page,'matchDecline31:0').click();await textVisible(remembered.page,'Brak zaproszeń do gry.')
  await cmd(remembered.page,'userOpen31:1').click();await cmd(remembered.page,'userFriendDecline31').click()
  await cmd(remembered.page,'userFriendRequest31').waitFor({state:'visible'})
  assert.deepEqual(remembered.errors,[])
  await remembered.page.close()
  console.log('PASS real Chromium: legacy capability gating, remember checkbox/flag/restored session/no browser storage, user directory online filter, public profile, private DM escaped, friend request/accept/decline/cancel, match invite/create/accept/decline.')
 }finally{await browser.close()}
}
main().catch(e=>{console.error(e);process.exitCode=1})


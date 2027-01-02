const fs=require('fs'),vm=require('vm'),assert=require('node:assert/strict')
const script=fs.readFileSync('package/ui/portal.js','utf8')
const portion=script.slice(script.indexOf('const avatarCache='),script.indexOf('function head(){'))
const elements=Array.from({length:25},(_,i)=>({dataset:{avatar:'Player'+i},firstChild:null, innerHTML:'',replaceChildren(img){this.firstChild=img}}))
const calls=[]
const context=vm.createContext({
 esc:v=>String(v).replace(/[&<>"']/g,''),
 document:{querySelectorAll:()=>elements,createElement:()=>({addEventListener(){}})},
 rpc:async(op,args)=>{
  calls.push([op,args.AvatarNames.length])
  const images={},presets={}
  for(const n of args.AvatarNames){images[n]=n==='player0'?'YWJjZA==':n==='player1'?'https://evil.test/image.jpg':'';presets[n]=n==='player1'?2:3}
  return {OK:true,Images:images,Presets:presets}
 },
 session:{Nick:'Owner',Avatars:true},setTimeout,Date,console,assert
})
vm.runInContext(portion+'\nthis.test={avatar,avatarOK,avatarEmblem,refreshAvatars};',context)
;(async()=>{
 const h=context.test
 assert.equal(h.avatar('<img src=x onerror=alert(1)>'),'')
 assert.equal(h.avatarOK('https://evil.test/img.jpg'),false)
 assert.equal(h.avatarOK('data:image/svg+xml;base64,abc'),false)
 assert.equal(new Set([0,1,2,3].map(h.avatarEmblem)).size,4)
 assert.match(h.avatar('Player0'),/data-avatar="Player0"/)
 await h.refreshAvatars()
 assert.deepEqual(calls.map(x=>[x[0],x[1]]),[['avatar_get',12],['avatar_get',12],['avatar_get',1]])
 assert.equal(elements[0].firstChild.src,'data:image/jpeg;base64,YWJjZA==')
 assert.equal(elements[1].firstChild,null)
 assert.match(elements[1].innerHTML,/svg/)
 await h.refreshAvatars()
 assert.equal(calls.length,3,'cache should prevent repeated RPC')
 console.log('Avatar UI: bounded batches, graphic presets, cached safe JPEG thumbnails, URL/injection rejection PASS')
})().catch(e=>{console.error(e);process.exit(1)})

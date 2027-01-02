'use strict'
const skin='skin.png',stone='stone.jpg',civs=['Losowa','Europa','Arabia','Azja','Słowianie']
const boards=['Ranking bitewny','Kronika Chwały','Ranking dowódców']
const awards=['Wierny sojusznik','Wybitny strateg','Godny przeciwnik','Urodzony dowódca']
const $=id=>document.getElementById(id), val=id=>$(id)?.value||''
const esc=v=>String(v??'').replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'})[c])
const btn=(a,t,cl='',off=false)=>'<button data-cmd="'+esc(a)+'" class="'+cl+'" '+(off?'disabled':'')+'>'+esc(t)+'</button>'
const selector=(id,items,k=0)=>'<select aria-label="'+esc(id)+'" id="'+id+'">'+items.map((a,i)=>'<option value="'+i+'" '+(i===k?'selected':'')+'>'+esc(a)+'</option>').join('')+'</select>'
const tabs=(a,labels,k)=>'<nav>'+labels.map((v,i)=>btn(a+':'+i,v,k===i?'active':'')).join('')+'</nav>'
const panel30=(label,inside)=>'<section><h2>'+esc(label)+'</h2>'+inside+'</section>'
const row=(desc,buttons='')=>'<article><div class="grow">'+desc+'</div>'+buttons+'</article>'
const list=(rows,f,empty='Brak wpisów')=>rows.length?rows.map(f).join(''):'<p class="center">'+esc(empty)+'</p>'
const note=m=>{$('notice').textContent=m||''}
let counter=0,waiting=new Map(),session,room=null,board=0,profile=0,kind=0,auth=0,origin=location.hash.slice(1)||'lobby'
let data=[],players=[],local=[],busy=false,game=false,editing=false,lag=0,filter='',tvPin='',category=-1
let botOffer=null
let directoryMode31=0,directoryPage31=0,directoryQuery31='',directoryRows31=[],matchInvites31=[]
let userPage31='list',selectedUser31='',lastSocial31=0
const stateNames31={Friend:'Znajomy',Incoming:'Zaproszenie od gracza',Outgoing:'Zaproszenie wysłane',Blocked:'Zablokowany',Self:'Ty',None:''}
const stamp31=n=>new Date(Number(n)*1000).toLocaleString('pl-PL')
function contactButtons31(p){
 let buttons=''
 if(p.Self)return buttons
 if(p.FriendState==='Incoming')buttons+=btn('userFriendAccept31','Przyjmij','primary')+btn('userFriendDecline31','Odrzuć')
 else if(p.FriendState==='Outgoing')buttons+=btn('userFriendCancel31','Anuluj zaproszenie')
 else if(p.FriendState==='Friend')buttons+=btn('userFriendRemove31','Usuń ze znajomych')
 else if(p.FriendState!=='Blocked')buttons+=btn('userFriendRequest31','Zaproś do znajomych')
 if(p.FriendState==='Blocked')return btn('userBlock31','Odblokuj')
 return buttons+btn('userMessage31','Napisz wiadomość')+btn('userInvite31','Utwórz pokój 1v1 i zaproś')+btn('userBlock31','Zablokuj')
}
async function usersView31(keep=false){
 if(!session.Social31){show(panel30('Użytkownicy','<p>Funkcja będzie dostępna po aktualizacji serwera.</p>'));return}
 head()
 if(userPage31==='profile'){
  const p=await rpc('public_profile31',{Target:selectedUser31})
  if(!p.OK){userPage31='list';await usersView31(keep);note(p.Message);return}
  show('<div class="bar">'+btn('usersBack31','← Użytkownicy')+'<h1>'+esc(p.Nick)+'</h1>'+btn('refresh','Odśwież')+'</div>'+
   panel30('Profil publiczny', '<article>'+avatar(p.Nick,true)+'<div class="grow"><b>'+esc(p.Nick)+'</b><p class="'+(p.Online?'good':'')+'">'+(p.Online?'● Online':'○ Offline')+' • '+esc(stateNames31[p.FriendState]||'')+'</p></div></article>'+
    '<div class="grid">'+panel30('Rozgrywki',row('Wygrane',p.Wins+' / '+p.Games)+row('Skuteczność',p.Rate+'%')+row('Seria zwycięstw',p.Streak)+row('Ulubiona nacja',civs[p.Favorite]))+
    panel30('Kronika Chwały',row('Tytuł',esc(p.Title))+row('Punkty',p.Points)+awards.map((a,i)=>row(esc(a),p.Counts?.[i]||0)).join(''))+'</div>'+
    '<div class="row contacts31">'+contactButtons31(p)+'</div>'),keep)
  return
 }
 if(userPage31==='dm'){
  const out=await rpc('dm_read31',{Target:selectedUser31})
  if(!out.OK){userPage31='profile';await usersView31(keep);note(out.Message);return}
  const messages=list(out.Messages||[],m=>'<article class="dm31"><div class="grow"><b>'+esc(m.From)+'</b> <small>'+esc(stamp31(m.At))+'</small><p>'+esc(m.Text)+'</p></div></article>','Jeszcze nie ma wiadomości.')
  show('<div class="bar">'+btn('userProfileBack31','← Profil')+'<h1>Rozmowa: '+esc(selectedUser31)+'</h1>'+btn('refresh','Odśwież')+'</div>'+panel30('Prywatne wiadomości','<div class="private-chat31">'+messages+'</div>'+
   (out.CanSend?'<div class="row"><input id="privateText31" class="grow" maxlength="300" placeholder="Wiadomość prywatna">'+btn('dmSend31','Wyślij','primary')+'</div>':'<p>Możesz wysłać pierwszą wiadomość nowej osobie raz na 24 godziny. Jeżeli odpowie, rozmowa będzie dostępna.</p>')),keep)
  const chat=document.querySelector('.private-chat31');if(chat)chat.scrollTop=chat.scrollHeight
  return
 }
 const result=await rpc('users31',{Kind:directoryMode31,Target:directoryQuery31,Page:directoryPage31})
 if(!result.OK){note(result.Message);return}
 directoryRows31=result.Rows||[];matchInvites31=result.Invites||[]
 const inv=list(matchInvites31,(v,i)=>row(avatar(v.From)+'<b>'+esc(v.From)+'</b> zaprasza do pokoju '+esc(v.Host)+' • '+formatName(v.Size*2)+(v.Private?' • Prywatny':''),btn('matchAccept31:'+i,'Dołącz','primary')+btn('matchDecline31:'+i,'Odrzuć')),'Brak zaproszeń do gry.')
 const rows=list(directoryRows31,(v,i)=>row(avatar(v.Nick)+'<b>'+esc(v.Nick)+'</b> <span class="'+(v.Online?'good':'')+'">'+(v.Online?'● Online':'○ Offline')+'</span><p>'+esc(stateNames31[v.FriendState]||'')+(v.Unread?' • Nowe wiadomości: '+v.Unread:'')+'</p>',(v.FriendState==='Blocked'?btn('userUnblock31:'+i,'Odblokuj'):btn('userOpen31:'+i,'Profil'))),'Brak graczy spełniających filtr.')
 const pages=Math.max(1,Math.ceil(result.Total/result.PageSize))
 show('<div class="bar"><h1>Użytkownicy</h1>'+btn('refresh','Odśwież')+'</div>'+
  panel30('Zaproszenia do gry',inv)+
  panel30('Gracze • '+result.Total,tabs('directoryMode31',['Wszyscy','Online','Znajomi','Zaproszenia'],directoryMode31)+'<div class="row"><input id="directoryQuery31" class="grow" maxlength="16" value="'+esc(directoryQuery31)+'" placeholder="Nazwa gracza">'+btn('directorySearch31','Szukaj')+'</div>'+
  '<p>Zaproszenia do znajomych: '+result.Requests+'. Otwórz profil gracza, aby odpowiedzieć lub napisać wiadomość.</p>'+rows+
  '<div class="row center">'+btn('directoryPrev31','← Poprzednia','',directoryPage31<=0)+'<span>Strona '+(directoryPage31+1)+' / '+pages+'</span>'+btn('directoryNext31','Następna →','',directoryPage31+1>=pages)+'</div>'),keep)
}
async function usersCmd31(a,i){
 if(a==='directoryMode31'){directoryMode31=i;directoryPage31=0;await usersView31();return true}
 if(a==='directorySearch31'){directoryQuery31=val('directoryQuery31').trim();directoryPage31=0;await usersView31();return true}
 if(a==='directoryPrev31'||a==='directoryNext31'){directoryPage31=Math.max(0,directoryPage31+(a==='directoryPrev31'?-1:1));await usersView31();return true}
 if(a==='userUnblock31'){const v=directoryRows31[i];if(v){const out=await rpc('ignore',{Target:v.Nick});await usersView31();note(out.Message)}return true}
 if(a==='usersBack31'){userPage31='list';await usersView31();return true}
 if(a==='userOpen31'){if(directoryRows31[i]){selectedUser31=directoryRows31[i].Nick;userPage31='profile';await usersView31()}return true}
 if(a==='userProfileBack31'){userPage31='profile';await usersView31();return true}
 if(a==='userMessage31'){userPage31='dm';await usersView31();return true}
 if(a==='dmSend31'){
  const Text=val('privateText31').trim()
  if(!Text){note('Wpisz wiadomość.');return true}
  const out=await rpc('dm_send31',{Target:selectedUser31,Text})
  if(out.OK)await usersView31(true)
  else note(out.Message)
  return true
 }
 if(a==='matchAccept31'||a==='matchDecline31'){
  const v=matchInvites31[i];if(!v)return true
  if(a==='matchAccept31'){await roomOp('enter',{Match:v.ID,Civ:0});return true}
  const out=await rpc('match_decline31',{Match:v.ID});await usersView31();note(out.Message);return true
 }
 if(a==='userInvite31'){
  if(!selectedUser31||selectedUser31.toLowerCase()===session.Nick.toLowerCase())return true
  // The button explicitly creates a private 1v1 invitation room.
  const d=mapDefault();d.players=2
  await roomOp('create',{Room:crypto.randomUUID().replace(/-/g,''),Side:d.side,Civ:0,Config:cfg(d)})
  if(room)await roomOp('invite',{Target:selectedUser31})
  return true
 }
 const friendOps={userFriendRequest31:'friend_request31',userFriendAccept31:'friend_accept31',userFriendDecline31:'friend_decline31',userFriendCancel31:'friend_cancel31',userFriendRemove31:'friend_remove31',userBlock31:'ignore'}
 if(Object.prototype.hasOwnProperty.call(friendOps,a)){
  const out=await rpc(friendOps[a],{Target:selectedUser31})
  if(a==='userBlock31'){userPage31='list'}
  await usersView31(false);note(out.Message);return true
 }
 return false
}

let postAttempt=null,postData=null,postRating=-1
state={page:origin,edit:null}
const people=()=>room?room.Players.length+(room.Config?.Bots||[]).length:0
window.chrome.webview.addEventListener('message',e=>{
 const {id,value,error}=e.data, q=waiting.get(id)
 if(!q)return
 waiting.delete(id)
 if(error)q.reject(Error(error));else q.resolve(value)
})
function rpc(Action,params={}){
 return new Promise((resolve,reject)=>{
  const id=++counter;waiting.set(id,{resolve,reject})
  window.chrome.webview.postMessage({...params,id,Action})
 })
}
const avatarCache=new Map()
let avatarBusy=false,avatarAgain=false
const avatarNick=v=>String(v||'').toLowerCase()
const avatarOK=v=>typeof v==='string'&&v.length<=21848&&/^[A-Za-z0-9+/]+={0,2}$/.test(v)
const avatarEmblems=[
 '<path d="M12 2 21 5v8c0 5-6 8-9 10-3-2-9-5-9-10V5z"/><path d="M12 5 12 19M6 9h12" fill="none" stroke="#38271a" stroke-width="2"/>',
 '<path d="m3 2 2 1 11 11 3-3 2 2-3 3 3 4-2 2-4-3-3 3-2-2 3-3L2 5z"/>',
 '<path d="M3 5h4v4h3V5h4v4h3V5h4v17h-7v-7h-4v7H3z"/>',
 '<path d="M2 5c5 0 7 3 10 5 3-2 5-5 10-5l-3 6-5 4 3 7-5-4-5 4 3-7-5-4z"/>'
]
const avatarEmblem=n=>'<svg viewBox="0 0 24 24" fill="#d2ac61" aria-hidden="true">'+avatarEmblems[Math.max(0,Math.min(3,Number(n)||0))]+'</svg>'
function avatar(nick,big=false){
 const name=String(nick||'')
 if(!/^[A-Za-z][A-Za-z0-9_]{2,15}$/.test(name))return ''
 return '<span class="avatar43'+(big?' avatar43-big':'')+'" data-avatar="'+esc(name)+'" role="img" aria-label="'+esc('Awatar '+name)+'">'+avatarEmblem(0)+'</span>'
}
function paintAvatars(){
 for(const el of document.querySelectorAll('[data-avatar]')){
  const entry=avatarCache.get(avatarNick(el.dataset.avatar))
  if(avatarOK(entry?.image)){
   if(el.firstChild?.tagName==='IMG'&&el.firstChild.src==='data:image/jpeg;base64,'+entry.image)continue
   const img=document.createElement('img')
   img.alt='';img.src='data:image/jpeg;base64,'+entry.image
   img.addEventListener('error',()=>{el.innerHTML=avatarEmblem(entry.preset)},{once:true})
   el.replaceChildren(img)
  }else if(entry)el.innerHTML=avatarEmblem(entry.preset)
 }
}
async function refreshAvatars(){
 paintAvatars()
 if(!session?.Nick||!session.Avatars)return
 if(avatarBusy){avatarAgain=true;return}
 avatarBusy=true
 try{
  const owner=session.Nick,now=Date.now()
  const names=[...new Set([...document.querySelectorAll('[data-avatar]')].map(e=>avatarNick(e.dataset.avatar)))]
  const missing=names.filter(name=>!avatarCache.has(name)||avatarCache.get(name).until<now).slice(0,120)
  for(let i=0;i<missing.length;i+=12){
   const batch=missing.slice(i,i+12)
   let reply
   try{reply=await rpc('avatar_get',{AvatarNames:batch})}catch(e){reply=null}
   if(session.Nick!==owner)return
   for(const name of batch){
    const pic=reply?.OK&&reply.Images?.[name],preset=reply?.Presets?.[name]
    avatarCache.set(name,{image:avatarOK(pic)?pic:'',preset:Number.isInteger(preset)&&preset>=0&&preset<=3?preset:0,until:Date.now()+(reply?.OK?60000:15000)})
   }
   while(avatarCache.size>512)avatarCache.delete(avatarCache.keys().next().value)
   paintAvatars()
  }
 }finally{
  avatarBusy=false
  if(avatarAgain){avatarAgain=false;setTimeout(refreshAvatars,0)}
 }
}
function head(){
 $('art').innerHTML=art30(1104,1008,frame(1104,1008)+nav(1104,269)+line(61,325,982))
 $('session').innerHTML='<span>FINAL-RC2　•　'+(session.Local?'Serwer lokalny':'Połączono przez TLS')+' • profil '+(session.Profile||0)+'　•　'+avatar(session.Nick)+'<b>'+esc(session.Nick||'Gość')+'</b></span><span>'+ (session.Nick?btn('logout','Wyloguj')+' ':'')+btn('close','Wróć do launchera')+'</span>'
}
function show(html,keep=false){
 const y=$('page').scrollTop
 $('page').innerHTML=html
 $('page').scrollTop=keep?y:0
 for(const a of document.querySelectorAll('.chat'))a.scrollTop=a.scrollHeight
 void refreshAvatars()
}
function account(){
 head()
 const canEnroll=session.Local||session.Enrollment===true;
 if(!canEnroll)auth=0;
 const rememberBox=!auth&&!session.Local&&session.Remember===true?'<label class="remember31"><input type="checkbox" id="remember31"> Zapamiętaj mnie na tym komputerze</label>':'';
 let details=auth?'<label>Adres e-mail<input id="email" type="email" placeholder="'+(session.Local?'np. gracz@example.test':'Adres e-mail')+'"></label><div class="row">'+btn('send','Wyślij kod')+(session.Local?btn('read','Odczytaj kod testowy'):'')+'<input id="code" class="grow" placeholder="Kod"></div>':''
 show('<div class="login">'+(canEnroll?tabs('auth',['Logowanie','Nowe konto','Odzyskaj konto'],auth):'<p class="center">Logowanie jest dostępne. Zakładanie i odzyskiwanie kont jest chwilowo niedostępne – spróbuj ponownie później.</p>')+panel30('Konto OpenTzar','<label>Nazwa gracza<input id="nick" autocomplete="off" maxlength="16" placeholder="3–16 znaków, zacznij od litery"></label>'+details+'<label>'+(auth===2?'Nowe hasło':'Hasło')+'<input type="password" id="password" autocomplete="off" placeholder="Minimum 15 znaków"></label>'+rememberBox+'<div class="row center">'+btn('authenticate',['Zaloguj','Zarejestruj','Zmień hasło'][auth],'primary')+'</div>'+(session.Local?'<p class="center">Konta testowe wymagają adresu kończącego się na .test. Kody trafiają do lokalnej skrzynki.</p>':''))+'</div>')
}
const lines=messages=>'<div class="chat">'+(messages||[]).map(v=>'<div>'+esc(v)+'</div>').join('')+'</div>'
const chatbox=(type,messages)=>lines(messages)+'<div class="row"><input id="line" class="grow" maxlength="'+(type==='chat'?48:128)+'" placeholder="Wiadomość">'+btn(type,'Wyślij')+'</div>'
const team=['Auto','Drużyna I','Drużyna II']
// Slot order from original IMAGES/SCREENS/COMMON/COLOR BARS.BMP (top to bottom).
const kingdomColorNames=['Niebieski','Czerwony','Zielony','Fioletowy','Żółty','Turkusowy','Pomarańczowy','Szary']
function kingdomColor(value){
 const index=Number(value)-1
 return Number.isInteger(index)&&index>=0&&index<palette.length
  ?{name:kingdomColorNames[index],hex:palette[index]}:{name:'Nieznany',hex:'#625a50'}
}
function kingdomSwatch(value,labelHidden=false){
 const c=kingdomColor(value)
 return '<span class="kingdom-swatch" '+(labelHidden?'aria-hidden="true"':'role="img" aria-label="'+esc('Kolor: '+c.name)+'" title="'+esc(c.name)+'"')+'>'
  +'<svg aria-hidden="true" viewBox="0 0 24 24"><rect x="1" y="1" width="22" height="22" rx="3" fill="'+c.hex+'" stroke="#d5c4a4"/></svg></span>'
}
function kingdomColorButton(value){
 const label='Kolor: '+kingdomColor(value).name+'. Kliknij, aby zmienić kolor.'
 return '<button type="button" class="kingdom-choice" data-cmd="change:2" title="'+esc(label)+'" aria-label="'+esc(label)+'"><span>Kolor</span>'+kingdomSwatch(value,true)+'</button>'
}
const count=r=>r.Config?.Players||r.Size*2
const bots=r=>r.Config?.Bots||[]
// Online03/config30.go assigns bots the first unused color in config order.
// This mirrors the server's allocation after human color changes, never an RPC mutation.
function botKingdomColors(r){
 const used=new Set(r.Players.map(p=>Number(p.Color)))
 return bots(r).map(()=>{
  let color=1
  while(color<=8&&used.has(color))color++
  if(color>8)return 0
  used.add(color);return color
 })
}
const upper=k=>k[0].toUpperCase()+k.slice(1)
function settings30(){
 editing=true
 show('<div class="bar"><h1>Ustawienia mapy</h1>'+btn('cancelSettings','Anuluj')+btn('apply','Zastosuj','primary')+'</div>'+art30(988,534,section(0,0,486,0)+section(501,0,486,1)))
 note(state.help)
}
function roomView(keep=false){
 const colorFocused=document.activeElement?.dataset?.cmd==='change:2'
 const r=room,owner=r.Host.toLowerCase()===session.Nick.toLowerCase(),me=r.Players.find(p=>p.Nick.toLowerCase()===session.Nick.toLowerCase())
 let html='<div class="bar"><h1>'+esc(r.Host)+'　•　'+formatName(count(r))+'</h1><span>'+esc(mapName(r.Side))+'　'+(r.Private?'Prywatny':'Publiczny')+'</span>'+btn('map','Ustawienia mapy','',!owner)+btn('leave','Opuść pokój')+'</div>'
 const config=r.Config
 if(config)html+='<p class="center">'+[shapes[config.Shape],terrain[config.Terrain],gameTypes[config.Game],wins[config.Win],config.Win>1?config.Limit+(config.Win===2?' min':' pkt'):'',config.Fog?'Mgła':'Bez mgły','Populacja '+config.Pop].filter(Boolean).join(' • ')+'</p>'
 let roster=r.Players.map(p=>row(kingdomSwatch(p.Color)+avatar(p.Nick)+'<b>'+esc(p.Nick)+'</b>　'+civs[p.Civ]+'　'+team[p.Team]+'　'+p.Ping+' ms','<span class="good">'+(p.Ready?'Gotowy':'…')+'</span>')).join('')
 const botColors=botKingdomColors(r)
 roster+=bots(r).map((b,i)=>row(kingdomSwatch(botColors[i])+'Komputer '+(i+1),btn('bciv:'+i,civs[b.Civ],'',!owner)+btn('bteam:'+i,team[b.Team],'',!owner)+btn('ai:'+i,scripts[b.AI],'',!owner)+btn('remove:'+i,'Usuń','',!owner))).join('')
 html+='<div class="grid">'+panel30('Gracze　'+people()+' / '+count(r),roster+'<div class="row">'+btn('change:0','Nacja')+btn('change:1','Drużyna')+kingdomColorButton(me.Color)+'</div>'+(owner?btn('add','+ Dodaj bota','',r.Players.length<2||people()>=count(r))+'<p>Boty są dostępne od dwóch graczy.</p>':''))+'<div>'+panel30('Czat pokoju',chatbox('chat',r.Chat))+panel30('Zaproś gracza','<div class="row"><input id="peer" class="grow" list="friends" placeholder="Nazwa gracza"><datalist id="friends">'+players.filter(v=>!v.Blocked).map(v=>'<option value="'+esc(v.Nick)+'">').join('')+'</datalist>'+btn('invite','Zaproś')+'</div>')+'</div></div>'
 if(botOffer&&(botOffer.id!==r.ID||botOffer.missing!==count(r)-people()||!owner||me.Ready))botOffer=null
 if(botOffer){
  html+=panel30('Niepełny skład', '<p>'+r.Players.length+' z '+count(r)+' graczy. Czy dodać '+botOffer.missing+' losowych botów na wolne miejsca?</p><div class="row center">'+btn('fillBotsYes','Tak','primary')+btn('fillBotsNo','Nie')+'</div>')
 }
 html+='<div class="bar ready40">'+btn('change:3','TV Tzar • '+(r.TV<0?'Wyłączona':r.TV===0?'Na żywo':r.TV/60+' min')+(r.Cup?' • Turniej':''),'',!owner)+'<span>Start po potwierdzeniu gotowości przez wszystkich.</span>'+btn('ready',me.Ready?'Cofnij gotowość':'Gotowy','primary')+'</div>'
 show(html,keep)
 if(colorFocused)document.querySelector('.kingdom-choice')?.focus({preventScroll:true})
}
async function setRoom(r){
 if(r.Message){note(r.Message);return}
 room=r;state.page='lobby';head()
 if(r.Start){room=null;await play('join',{Match:r.ID,Mode:'normal',Size:r.Size});return}
 roomView(true)
}
async function roomOp(action,args={}){
 const t=performance.now(),r=await rpc(action,{Match:room?.ID,Ping:lag,...args})
 if(action==='chat'&&!r.Message&&$('line'))$('line').value=''
 lag=Math.round(performance.now()-t)
 if(action==='poll'&&r.Message){room=null;await render();note(r.Message);return}
 await setRoom(r)
}
const reportLabels=['Porzucenie bitwy','Nadużycie zasobów','Sabotaż sojuszu','Oszustwo']
const praiseOptions=(ids,selected)=>ids.map(i=>'<option value="'+i+'" '+(i===selected?'selected':'')+'>'+esc(awards[i])+' (+'+[3,2,3,3][i]+' pkt, maks. +3/mecz)</option>').join('')
const reportOptions=ids=>ids.map(i=>'<option value="'+i+'">'+esc(reportLabels[i])+'</option>').join('')
function postView(){
 const r=postData
 if(!r)return
 let rows=r.Players.map((p,i)=>{
  let details=avatar(p.Nick)+'<b>'+esc(p.Nick)+'</b> • '+(p.Self?'Ty':p.Ally?'Sojusznik':'Rywal')+'　'+(p.Present?'W lobby':p.Left?'Opuścił lobby':'Poza lobby')
  let extra=p.Self?'':btn('postRate:'+i,'Oceń gracza')
  if(!p.Self&&postRating===i){
   const praise=p.Praise.length?'<div class="row"><select id="postPraise">'+praiseOptions(p.Praise,p.Praise[0])+'</select>'+btn('postPraise:'+i,'Pochwal','primary')+'</div>':'<p>'+esc(p.WhyPraise)+'</p>'
   const report=p.Reports.length?'<div class="row"><select id="postReport">'+reportOptions(p.Reports)+'</select>'+btn('postReport:'+i,'Zgłoś do weryfikacji')+'</div>':'<p>'+esc(p.WhyReport)+'</p>'
   details+='<div><p>Pochwała</p>'+praise+'<p>Skarga (kara wyłącznie po zatwierdzeniu)</p>'+report+'</div>'
   extra=btn('postRate:'+i,'Zamknij ocenę')
  }
  return row(details,extra)
 }).join('')
 let title=r.State==='recorded'?(r.Won?'Zwycięstwo':'Porażka')+' • '+Math.floor(r.Steps/1200)+' min':r.State==='pending'?'Oczekiwanie na wynik':'Wynik niepotwierdzony'
 show(panel30('Podsumowanie meczu — wspólne lobby','<p class="center">'+esc(title)+'</p><p>'+esc(r.Notice)+'</p>'+rows+'<p>Opuszczenie bitwy wykrywa sam serwer. Ocena nie jest obowiązkowa.</p><div class="row center">'+btn('postLeave','Wróć do lobby','primary')+'</div>'),true)
}
async function updatePost(){
 if(!postAttempt)return false
 const out=await rpc('postmatch',{Attempt:postAttempt})
 if(out.Message){
  if(out.Message==='Poczekaj chwilę')return true
  postAttempt=null;postData=null;postRating=-1;state.page='lobby';return false
 }
 const changed=JSON.stringify(out)!==JSON.stringify(postData)
 postData=out;state.page='postmatch'
 if(changed)postView()
 return true
}
async function leavePost(){
 if(postAttempt){
  const attempt=postAttempt
  postAttempt=null;postData=null;postRating=-1
  try{await rpc('postmatch',{Attempt:attempt,Kind:1})}catch{}
 }
}
async function play(action,args={}){
 game=true
 show(panel30('OpenTzar', '<p class="center">Gra trwa lub czeka na połączenie. Po zakończeniu wrócisz do tego okna.</p><div class="row center">'+btn('cancel','Przerwij połączenie')+'</div>'))
 let m=''
 const review=action==='join'||action==='back'
 const attempt=review?crypto.randomUUID():null
 if(review)args={...args,Attempt:attempt}
 try{const result=await rpc(action,args);if(action==='solo'&&result?.OpenLobby===true)state.page='lobby';m='Powrót do launchera. Odświeżono dane.'}catch(e){m=e.message}
 finally{
  game=false
  if(review){
   postAttempt=attempt;postData=null;postRating=-1
   try{if(await updatePost()){note(m);return}}catch(e){postAttempt=null;postData=null}
  }
  await render();note(m)
 }
}
async function render(keep=false){
 if(!session.Nick){account();return}
 head()
 if(room){roomView(keep);return}
 if(postAttempt&&postData&&state.page==='postmatch'){postView();return}
 const page=state.page
 if(page==='home'){
  show(panel30('Wybierz rozgrywkę','<div class="row center">'+btn('solo','Gra jednoosobowa')+btn('go:lobby','Multiplayer','primary')+btn('go:tv','TV Tzar')+'</div><p class="center">'+(session.Profile===0?'Po rozgrywce jednoosobowej możesz przesłać powtórkę w Rankingu dowódców.':'Ranking dowódców nie jest dostępny w profilu modowanym; zwykła gra działa bez rankingu.')+'</p>'));return
 }
 if(page==='lobby'||page==='rooms'){
  data=await rpc('rooms')
  const rooms=list(data,(r,i)=>row(avatar(r.Host)+'<b>'+esc(r.Host)+'</b>　'+(r.Invited?'Zaproszenie • ':'')+(r.Private?'Prywatny':'Publiczny')+'　'+formatName(count(r))+'　'+mapName(r.Side)+'　'+(r.Players.length+bots(r).length)+' / '+count(r),btn('enter:'+i,'Dołącz','',r.Players.length+bots(r).length>=count(r))),'Brak otwartych pokoi. Możesz utworzyć pierwszy.')
  const controls='<div class="row center">'+selector('size',['1v1','2v2','3v3','4v4'],3)+selector('civ',civs,4)+'<input id="pin" type="password" class="grow" placeholder="Hasło prywatne lub puste" maxlength="48">'+btn('create','Utwórz pokój','primary')+btn('refresh','Odśwież')+'</div>'
  if(page==='rooms'){show(panel30('Pokoje zwykłe',controls+'<p>Hasło pokoju prywatnego liczy 12–48 znaków. Zaproszeni mogą wejść bez hasła.</p>'+rooms),keep);return}
  const hall=await rpc('hall')
  show(panel30('Lobby',controls+'<div class="row center">'+btn('normal','Szybki mecz')+btn('ranked','Mecz rankingowy','primary',session.Profile!==0)+btn('back','Wróć do meczu')+'</div><p class="center">'+(session.Profile===0?'Rankingi 1v1–4v4　•　bez botów　•　TV Tzar z opóźnieniem 5 minut':'Mecze zwykłe 1v1–4v4 • Kronika Chwały • Elo w przygotowaniu dla profilu modowanego')+'</p>')+'<div class="grid">'+panel30('Pokoje i zaproszenia',rooms)+panel30('Czat ogólny',chatbox('hall',hall))+'</div>',keep);return
 }
 if(page==='tv'){
  data=await rpc('tv21',{Kind:kind,Target:filter,Room:tvPin})
  show('<div class="bar"><h1>TV Tzar</h1>'+selector('type',['Na żywo','Najlepsi','Popularne','Znajomi','Turnieje','Mecz dnia'],kind)+'<input id="filter" value="'+esc(filter)+'" placeholder="Gracz"><input type="password" id="tvPin" placeholder="Hasło prywatne">'+btn('filter','Szukaj')+'</div>'+panel30('Mecze i powtórki','<p>F6 gracz　•　F7 mgła　•　F8 statystyki　•　F9 cofnij 30 s　•　F10 przyspiesz</p>'+list(data,(r,i)=>row('<b>'+r.Players.map(n=>avatar(n)+esc(n)).join(' • ')+'</b><br>'+formatName(r.Players.length)+'　'+(r.Ranked?'Rankingowy':'Zwykły')+'　'+(r.Live?(r.Delay?r.Delay/60+' min opóźnienia':'Na żywo')+'　•　'+r.Viewers+' widzów':r.Views+' wyświetleń'),btn('view:'+i,r.Live?'Obserwuj':'Odtwórz','primary')),'Brak meczów dla wybranych filtrów.')),keep);return
 }
 if(page==='users'){await usersView31(keep);return}
 if(page==='rank')await ranking()
 if(page==='profile')await profile30()
}
const runText=r=>esc(r.Title)+' • '+levels[r.Difficulty]+' • '+(r.Loaded?'Z zapisu':'Od startu')+' • '+(r.Ticks/20).toFixed(1)+' s'
async function ranking(){
 const p=(await rpc('profile'))[0]
 if(session.Profile!==0&&board!==1){
  show(tabs('board',boards,board)+panel30(boards[board],'<p class="center">W tej becie profil modowany nie obsługuje jeszcze '+(board===0?'rankingu Elo':'rankingu dowódców')+'. Dostępna jest Kronika Chwały.</p>'));return
 }
 let top=tabs('board',boards,board)+'<div class="bar"><span><b>'+esc(session.Nick)+'</b>　'+[p.Elo+' pkt • '+p.W+' zwycięstw / '+p.L+' porażek',esc(p.Title)+' • '+p.Points+' pkt',p.Solo+' pkt'][board]+'</span>'+btn('refresh','Odśwież')+'</div>'
 if(board===2){
  top+=tabs('category',['Klasyfikacja','Kampanie','Scenariusze','Moje wyniki'],category+1)
  if(category===2){
   local=await rpc('local');const mine=await rpc('mine')
   show(top+panel30('Powtórki na tym komputerze',list(local,(r,i)=>row(runText(r),btn('submit:'+i,'Wyślij do weryfikacji','',r.Cheats)), 'Wygraj scenariusz lub misję kampanii bez kodów.'))+panel30('Historia weryfikacji',list(mine,r=>row(runText(r),esc(r.Status)))));return
  }
  if(category>=0){
   data=await rpc('catalog',{Kind:category})
   show(top+panel30('Zweryfikowane mapy',list(data,(r,i)=>row(runText(r),btn('records:'+i,'Rekordy')))));return
  }
 }
 data=await rpc(['board','glory','overall'][board])
 const cols=[['Punkty','Wygrane','Przegrane','Skuteczność'],['Tytuł','Chwała','Pochwały'],['Punkty misji']][board]
 let content='<table><thead><tr><th>Miejsce</th><th>Gracz</th>'+cols.map(s=>'<th>'+s+'</th>').join('')+'</tr></thead><tbody>'
 content+=data.map((r,i)=>'<tr><td>'+(i+1)+'</td><td>'+avatar(r.Nick)+btn('person:'+i,r.Nick,r.Nick.toLowerCase()===session.Nick.toLowerCase()?'active':'')+'</td>'+[[r.Elo,r.W,r.L,Math.round(r.W*100/(r.W+r.L))+'%'],[r.Title,r.Points,r.Counts?.reduce((a,b)=>a+b,0)],[r.Points]][board].map(k=>'<td>'+esc(k)+'</td>').join('')+'</tr>').join('')+'</tbody></table>'
 show(top+panel30(boards[board],content+(data.length?'':'<p class="center">'+['Zagraj pierwszy mecz rankingowy.','Od 50 punktów chwały.','Czekamy na pierwsze zweryfikowane wyniki.'][board]+'</p>')+'<p>'+['Wyniki 1v1–4v4 aktualizuje serwer po weryfikacji.','Po meczu możesz ocenić sojusznika i rywala w podsumowaniu lub w zakładce Mój profil.','Oddzielne rekordy dla poziomów trudności i gier z zapisu.'][board]+'</p>'))
}
const friends30=()=>'<div class="row"><input id="peer" class="grow" placeholder="Nazwa gracza">'+btn('friend','Dodaj / usuń znajomego')+btn('ignore','Blokuj / odblokuj')+'</div>'
let localUnassigned31=[]
const skirmishText31=r=>'<b>'+(r.Won?'Zwycięstwo':'Porażka')+'</b> • '+esc(r.Mode==='deathmatch'?'Deathmatch':'Potyczka')+(r.Title?' • '+esc(r.Title):'')+'<p>'+esc(stamp31(r.At))+' • '+esc(civs[r.Civ]||'Nieznana nacja')+' • '+Math.floor((Number(r.Ticks)||0)/1200)+' min'+(r.Cheats?' • Użyto kodów':'')+'</p>'
function skirmishPanel31(data){
 localUnassigned31=Array.isArray(data?.Unassigned)?data.Unassigned:[]
 const pending=Array.isArray(data?.Pending)?data.Pending:[]
 const server=data?.Server
 const rows=Array.isArray(server?.Rows)?[...server.Rows].sort((a,b)=>b.At-a.At):[]
 let body='<p>Wyniki są <b>niezweryfikowane</b>. Nie zmieniają Elo, Kroniki Chwały ani rankingu kampanii i scenariuszy.</p>'
 if(server?.OK){
  body+='<div class="row">'+row('Zwycięstwa',server.Wins)+row('Porażki',server.Losses)+'</div>'+list(rows,r=>row(skirmishText31(r)),'Nie zapisano jeszcze potyczek na tym koncie.')
 }else body+='<p>Brak połączenia z historią konta; zapis lokalny pozostaje dostępny.</p>'
 if(pending.length)body+=panel30('Oczekujące na synchronizację',list(pending,r=>row(skirmishText31(r))))
 if(localUnassigned31.length)body+=panel30('Wyniki lokalne bez przypisania','<p>Przypisz tylko własne rozgrywki z tego komputera. Każdy wynik można przypisać do jednego konta.</p>'+list(localUnassigned31,(r,i)=>row(skirmishText31(r),btn('claimSkirmish31:'+i,'Przypisz do mojego konta'))))
 if(data?.Notice)body+='<p>'+esc(data.Notice)+'</p>'
 return panel30('Potyczki jednoosobowe',body)
}
async function profile30(){
 let top=tabs('profile',['Mój profil','Znajomi','Historia','Oceny','Sprawy'],profile)
 data=await rpc(['stats','contacts','history','recent','cases'][profile])
 if(!profile){
  const u=data[0],p=(await rpc('profile'))[0]
  let skirmish=''
  if(session.Skirmish31){try{skirmish=skirmishPanel31(await rpc('skirmish_profile31'))}catch(e){skirmish=skirmishPanel31({Notice:e.message})}}
  show(top+panel30(session.Nick+' • '+p.Title,'<div class="grid">'+panel30('Bitwy',row('Wygrane',u.Wins+' / '+u.Games)+row('Skuteczność',u.Rate+'%')+row('Seria zwycięstw',u.Streak)+row('Ulubiona nacja',civs[u.Favorite])+row(avatar(session.Nick,true)+esc(u.Medal),session.Avatars?btn('portrait','Użyj kolejnego herbu')+btn('avatarPick','Wgraj własny awatar')+btn('avatarClear','Usuń własny awatar'):btn('portrait','Portret '+(1+u.Avatar))))+panel30('Pochwały',awards.map((a,i)=>row(a,p.Counts[i])).join(''))+'</div>')+skirmish);return
 }
 if(profile===1){
  if(session.Social31){show(top+panel30('Kontakty',btn('go:users','Użytkownicy • znajomi i zaproszenia','primary')+list(data,(p,i)=>row(avatar(p.Nick)+esc(p.Nick),p.Blocked?btn('contact:'+i,'Odblokuj'):btn('userContactProfile31:'+i,'Profil')))));return}
  show(top+panel30('Kontakty',friends30()+list(data,(p,i)=>row(avatar(p.Nick)+esc(p.Nick),btn('contact:'+i,p.Blocked?'Odblokuj':'Usuń ze znajomych')))))
 }
 if(profile===2)show(top+panel30('Ostatnie mecze',list(data,(r,i)=>row('<b>'+(r.Won?'Zwycięstwo':'Porażka')+'</b>　'+r.Players.map(n=>avatar(n)+esc(n)).join(' • ')+'　'+mapName(r.Side),btn('replay:'+i,'Powtórka','',!r.Replay)+btn('rematch:'+i,'Rewanż')))))
 if(profile===3)show(top+panel30('Oceny z ostatnich 24 godzin',list(data,(r,i)=>row(avatar(r.Nick)+esc(r.Nick)+' • '+(r.Ally?'Sojusznik':'Rywal')+' • '+r.Minutes+' min',selector('award'+i,awards,r.Ally?0:2)+btn('praise:'+i,'Pochwal')+selector('report'+i,['Nadużycie zasobów','Sabotaż sojuszu','Oszustwo'],2)+btn('report:'+i,'Zgłoś')))))
 if(profile===4)show(top+panel30('Decyzje i odwołania',list(data,(r,i)=>row(esc([r.Reason,r.Status,r.Detail,r.Penalty].join(' • ')),btn('appeal:'+i,'Odwołaj się')))))
}
function cfg(settings,b=[]){
 const v={Bots:b}
 for(let k of Object.keys(mapDefault()))if(k!=='side')v[upper(k)]=settings[k]
 return v
}
async function cmd(action){
 const [a,k]=action.split(':'),i=+k,r=data[i]
 if(a==='cancel'){await rpc('cancel');return}
 if(game)return
 if(a==='close'||a==='logout'){
  await leavePost()
  if(room&&!room.Start)await rpc('leave',{Match:room.ID})
  room=null;editing=false;tvPin='';filter=''
  if(a==='close'){rpc('close');return}
  const out=await rpc('logout');session.Nick=null;avatarCache.clear();auth=0;userPage31='list';selectedUser31='';account();note(out?.Notice);return
 }
 if(a==='auth'){auth=i;account();return}
 if(['send','read','authenticate'].includes(a)){
  let Nick=val('nick').trim(),Password=val('password'),Email=val('email').trim(),Code=val('code').trim(),op=auth===1?'verify':'forgot'
  if(a==='send'){await rpc(op,{Nick,Email});note('Jeśli dane są poprawne, otrzymasz jednorazowy kod na podany adres. Sprawdź również spam.');return}
  if(a==='read'){$('code').value=await rpc('mail',{Email,Op:op});return}
  if(auth)await rpc(auth===1?'register':'reset',{Nick,Password,Email,Code})
  const login=await rpc('login',{Nick,Password,Remember:!auth&&$('remember31')?.checked===true})
  session.Nick=login.Nick
  players=await rpc('contacts');await render();note(login.Notice);return
 }
 if(a==='go'){
  if(!['home','lobby','rooms','rank','tv','profile','users'].includes(k)||k==='users'&&!session.Social31)return
  if(room){note('Najpierw opuść pokój.');return}
  await leavePost()
  state.page=k;editing=false;if(k==='users')userPage31='list';await render();return
 }
 if(!session.Nick){account();note('Zaloguj się, aby przejść dalej.');return}
 if(a==='claimSkirmish31'&&session.Skirmish31){const local=localUnassigned31[i];if(local){const out=await rpc('skirmish_claim31',{Id:local.Id});await render();note(out.Notice)}return}
 if(session.Social31&&await usersCmd31(a,i))return
 if(a==='userContactProfile31'&&session.Social31&&r?.Nick){selectedUser31=r.Nick;userPage31='profile';state.page='users';await render();return}
 if(a==='postLeave'){await leavePost();state.page='lobby';await render();return}
 if(a==='postRate'){
  const p=postData?.Players[i];if(!p||p.Self)return
  postRating=postRating===i?-1:i;postView();return
 }
 if(a==='postPraise'||a==='postReport'){
  const p=postData?.Players[i]
  if(!p||p.Self||postData.State!=='recorded'||postRating!==i)return
  const praise=a==='postPraise',allowed=praise?p.Praise:p.Reports
  const k=Number(val(praise?'postPraise':'postReport'))
  if(!allowed.includes(k))return
  const out=await rpc(praise?'praise':'report',{Target:p.Nick,Match:postData.Match,Kind:k})
  await updatePost();note(out.Message);return
 }
 if(a==='refresh'){if(postAttempt){if(!await updatePost())await render()}else await render();return}
 if(a==='solo'||a==='back'){await play(a,{Size:1});return}
 if(a==='ranked' && session.Profile!==0){note('Ranked wymaga profilu klasycznego 0.');return}
 if(a==='normal'||a==='ranked'){await play('join',{Mode:a,Size:+val('size')+1,Civ:+val('civ')});return}
 if(a==='create'||a==='rematch'){
  const d=mapDefault();d.players=a==='create'?2*(1+Number(val('size'))):r.Players.length
  await roomOp('create',{Room:val('pin'),Match:r?.Match||'',Side:a==='create'?d.side:r.Side,Civ:+val('civ'),Config:cfg(d)});return
 }
 if(a==='enter'){await roomOp('enter',{Match:r.ID,Room:val('pin'),Civ:+val('civ')});return}
 if(a==='leave'){await rpc('leave',{Match:room.ID});room=null;editing=false;await render();return}
 if(a==='fillBotsNo'){
  botOffer=null;roomView(true);note('Gotowość cofnięta. Czekamy na graczy.');return
 }
 if(a==='fillBotsYes'){
  const offer=botOffer;botOffer=null
  if(!offer||!room||room.ID!==offer.id||count(room)-people()!==offer.missing){note('Skład pokoju się zmienił. Spróbuj ponownie.');return}
  await roomOp('ready',{Kind:42,Target:String(offer.missing)});return
 }
 if(a==='ready'){
  const me=room.Players.find(p=>p.Nick.toLowerCase()===session.Nick.toLowerCase())
  const owner=room.Host.toLowerCase()===session.Nick.toLowerCase(),missing=count(room)-people()
  if(owner&&!me.Ready&&missing>0){
   if(room.Players.length<2){note('Do uzupełnienia botami potrzeba co najmniej dwóch ludzi.');return}
   botOffer={id:room.ID,missing};roomView(true);return
  }
  botOffer=null;await roomOp('ready');return
 }
 if(a==='change'||a==='chat'||a==='invite'){
  botOffer=null;await roomOp(a,{Kind:i||0,Target:val(a==='chat'?'line':'peer')});return
 }
 if(a==='hall'){let result=await rpc('hall',{Target:val('line')});if(result.Message)note(result.Message);else{ $('line').value='';updateChat(result) }return}
 if(a==='map'){
  state.edit=mapDefault();state.help=''
  for(const key of Object.keys(state.edit))state.edit[key]=room.Config?.[upper(key)]??state.edit[key]
  state.edit.side=room.Side;state.edit.players=count(room);settings30();return
 }
 if(a==='plus'||a==='minus'){adjust(k,a==='plus'?1:-1);settings30();return}
 if(a==='cancelSettings'){editing=false;roomView();return}
 if(['apply','add','remove','bciv','ai','bteam'].includes(a)){
  const b=bots(room).map(v=>({...v}))
  if(a==='add')b.push({Civ:0,AI:0,Team:0})
  if(a==='remove')b.splice(i,1)
  if(a==='bciv')b[i].Civ=(b[i].Civ+1)%5
  if(a==='ai')b[i].AI=(b[i].AI+1)%5
  if(a==='bteam')b[i].Team=(b[i].Team+1)%3
  const d=state.edit,c=a==='apply'?cfg(d,b):{...(room.Config||cfg({...mapDefault(),players:count(room)})),Bots:b}
  const out=await rpc('change',{Match:room.ID,Kind:4,Config:c,Side:a==='apply'?d.side:room.Side})
  if(out.Message){note(out.Message);return}
  editing=false;await setRoom(out);return
 }
 if(a==='view'||a==='replay'){await play(r.Live?'spectate':'watch',{Size:r.Size,Match:r.Match,Room:tvPin});return}
 if(a==='filter'){filter=val('filter');kind=+val('type');tvPin=val('tvPin');await render();return}
 if(a==='board'){board=i;category=-1;await render();return}
 if(a==='category'){category=i-1;await render();return}
 if(a==='records'){
  const rows=await rpc('records',{Run:r})
  show(panel30(r.Title,list(rows,(q,j)=>row((j+1)+'. '+esc(q.Nick),runText(q))))+btn('refresh','Wróć'));return
 }
 if(a==='submit'){note('Serwer sprawdza powtórkę…');const out=await rpc('submit',{Index:i,Digest:local[i].Digest});await render();note(out.Message);return}
 if(a==='profile'||a==='person'){
  if(a==='person'&&session.Social31&&r?.Nick){selectedUser31=r.Nick;userPage31='profile';state.page='users';await render();return}
  state.page='profile';profile=a==='person'?1:i;await render();if(a==='person')$('peer').value=r.Nick;return
 }
 if(a==='avatarPick'||a==='avatarClear'){
  if(!session.Avatars){note('Awatary nie są jeszcze dostępne na tym serwerze.');return}
  let img=''
  if(a==='avatarPick'){img=await rpc('avatarPick');if(!img)return}
  const out=await rpc(a==='avatarPick'?'avatar_put':'avatar_clear',img?{AvatarImage:img}:{})
  if(out.OK)avatarCache.delete(avatarNick(session.Nick))
  await render();note(out.Message);return
 }
 if(['friend','ignore','contact','portrait','praise','report','appeal'].includes(a)){
  const op=a==='contact'?(r.Blocked?'ignore':'friend'):a
  const out=await rpc(op,{Target:r?.Nick||val('peer'),Match:r?.Match,Kind:a==='report'?1+Number(val('report'+i)):+val('award'+i)})
  if(a==='portrait')avatarCache.delete(avatarNick(session.Nick))
  players=await rpc('contacts');await render();note(out.Message)
 }
}
function updateChat(out){
 const chat=document.querySelector('.chat')
 if(chat&&Array.isArray(out)){chat.innerHTML=out.map(v=>'<div>'+esc(v)+'</div>').join('');chat.scrollTop=chat.scrollHeight}
}
async function action30(name){
 if(name==='cancel'){await rpc('cancel');return}
 if(busy)return
 busy=true;note('')
 try{await cmd(name)}catch(e){note(e.message)}finally{busy=false}
}
function click30(e){
 const target=e.target.closest('[data-do],[data-cmd]')
 if(target)action30(target.dataset.do||target.dataset.cmd)
}
document.addEventListener('click',click30)
document.addEventListener('keydown',e=>{
 if(e.key==='Escape'&&editing)action30('cancelSettings')
 if(e.key==='Enter'&&e.target.id==='line')action30(room?'chat':'hall')
 if(e.key==='Enter'&&e.target.id==='password')action30('authenticate')
 if(e.key==='Enter'&&e.target.id==='privateText31')action30('dmSend31')
 if(e.key==='Enter'&&e.target.id==='directoryQuery31')action30('directorySearch31')
 if(['Enter',' '].includes(e.key)&&e.target.closest('[data-do]')){e.preventDefault();click30(e)}
})
setInterval(async()=>{
 if(!session?.Nick||busy||game)return
 busy=true
 try{
  if(room){
   const t=performance.now(),out=await rpc('poll',{Match:room.ID,Ping:lag})
   lag=Math.round(performance.now()-t)
   if(out.Message){editing=false;room=null;await render();note(out.Message);return}
   if(out.Start){editing=false;await setRoom(out);return}
   room=out
   if(!editing&&!['INPUT','SELECT'].includes(document.activeElement.tagName))roomView(true)
   else if(!editing)updateChat(room.Chat)
  }else if(postAttempt){if(!await updatePost())await render()}
  else if(state.page==='lobby')updateChat(await rpc('hall'))
  else if(session.Social31&&Date.now()-lastSocial31>10000){
   lastSocial31=Date.now();await rpc('presence')
   if(state.page==='users'&&userPage31!=='profile'&&!['INPUT','SELECT'].includes(document.activeElement?.tagName))await usersView31(true)
  }
 }catch(e){note(e.message)}finally{busy=false}
},2400)
async function init30(){
 session=await rpc('init');
 if(!session.Local){
  try{const caps=await rpc('capabilities');session.Enrollment=caps.Enrollment===true;session.Avatars=caps.Avatars===true;session.Remember=caps.Remember===true;session.Social31=caps.Social31===true;session.Skirmish31=caps.Skirmish31===true}catch(e){session.Enrollment=false;session.Avatars=false;session.Remember=false;session.Social31=false;session.Skirmish31=false}
 }
 await render();if(session.LoginNotice)note(session.LoginNotice)

 if(!session.Pair||session.Nick)return
 busy=true
 try{
  const k=session.Seat,Nick=['','Woj','Zerca','Kruk'][k]+Math.floor(Math.random()*1e7)
  const wait=()=>new Promise(r=>setTimeout(r,350))
  async function until(f){
   for(let i=0;i<100;i++){if(await f())return;await wait()}
   throw Error('Brak odpowiedzi drugiego launchera')
  }
  await cmd('auth:1')
  $('nick').value=Nick;$('email').value=Nick.toLowerCase()+'@example.test';$('password').value=crypto.randomUUID()
  await cmd('send');await wait();await cmd('read');await cmd('authenticate')
  if(!session.Nick)throw Error('Nie udało się utworzyć konta lokalnego')
  if(k===3){
   await cmd('go:tv')
   if(!session.Test){note('Po rozpoczęciu meczu kliknij Szukaj, a potem Obserwuj.');return}
  }else{
   await cmd('go:lobby')
   if(k===1){
    $('size').value='0';$('civ').value='4'
    await cmd('create')
    await until(async()=>{await roomOp('poll');return room.Players.length===2})
    $('line').value='Zażółć gęślą jaźń'
    await cmd('chat')
    await until(async()=>{await roomOp('poll');return room.Chat.some(x=>x.includes('Łódź'))})
   }else{
    await until(async()=>{await render();return data.length===1})
    $('civ').value='1'
    await cmd('enter:0')
    await until(async()=>{await roomOp('poll');return room.Chat.some(x=>x.includes('Zażółć gęślą jaźń'))})
    $('line').value='Łódź'
    await cmd('chat')
    await wait();await wait();await wait()
   }
   if(!session.Test){note('Gracz '+k+' • Kliknij Gotowy w obu oknach, aby rozpocząć 1v1.');return}
  }
  await rpc('passed')
 }finally{busy=false}
}
init30().catch(e=>{note(e.message);if(session?.Test)rpc('failed',{Info:e.message})})

// V6 frame, navigation, controls and original map rules. No preview accounts.
const levels=['Łatwy','Średni','Trudny']
let state, small=false
const sizeNames=['Malutka','Mała','Średnia','Duża','Ogromna','Gigantyczna','Prawdziwy świat']
const mapName=side=>sizeNames[sizes.indexOf(side)]
const sizes=[64,96,128,192,256,384,512],shapes=['Losowy','Archipelagi','Wyspy','Kontynent','Jeziora','Ląd']
const terrain=['Losowy','Pustynia','Trawa','Śnieg','Lato'],amounts=['Mało','Średnio','Dużo']
const gameTypes=['Standardowa','Król wzgórza'],wins=['Podbój','Zniszcz zamki','Limit czasu','Limit punktów']
// Native RGB555 center samples: IMAGES/SCREENS/COMMON/COLOR BARS.BMP, original GOG installation.
const palette=['#0000bd','#ce1818','#31b500','#ad00c6','#ffde00','#00b5b5','#ff9c21','#5a5a5a']
const scripts=['Domyślne','Wojna','Magia','Religia','Wojna i magia']
const mapDefault=()=>({side:256,shape:0,terrain:0,deposits:1,guarded:true,animals:true,items:true,cliffs:false,gateways:true,
 players:8,game:0,win:0,limit:30,pop:200,level:1,resources:1,fog:true,explored:false,resign:false})
const maxPlayers=side=>side===64?4:side===96?6:8
function legalShape(side,v){return !(side===64&&[1,2,4].includes(v)||side===96&&[1,4].includes(v)||side===128&&v===1)}
function formatName(n){return Math.ceil(n/2)+'v'+Math.floor(n/2)}
function adjust(key,dir){
 let s=state,d=s.edit
 if(!d)return
 const orig=d.players
 const next=(v,list)=>list[(list.indexOf(v)+dir+list.length)%list.length]
 const indices=l=>Array.from({length:l},(_,i)=>i)
 s.help=''
 switch(key){
  case 'side':{
    let side=next(d.side,sizes.filter(n=>maxPlayers(n)>=people()))
    
    d.side=side;d.players=Math.min(d.players,maxPlayers(side))
    if(!legalShape(side,d.shape)){d.shape=0;s.help='Dla tego rozmiaru ustawiono losowy typ mapy.'}
    break
  }
  case 'players':{
    let l=indices(maxPlayers(d.side)+1).filter(v=>v>=Math.max(people(),2))
    if(l.length===1){s.help='Zmień rozmiar mapy lub skład w lobby.';return}
    d.players=next(d.players,l);break
  }
  case 'shape':d.shape=next(d.shape,indices(6).filter(v=>legalShape(d.side,v)));break
  case 'terrain':d.terrain=next(d.terrain,indices(5));break
  case 'win':d.win=next(d.win,indices(4));d.limit=d.win===3?200:30;break
  case 'limit':if(d.win>=2)d.limit=next(d.limit,indices(d.win===2?6:10).map(i=>(i+1)*(d.win===2?30:200)));break
  case 'pop':d.pop=next(d.pop,[50,100,150,200]);break
  case 'game':d.game=1-d.game;break
  case 'level':case 'resources':case 'deposits':d[key]=next(d[key],indices(3));break
  default:if(typeof d[key]==='boolean')d[key]=!d[key]
 }
 if(orig!==d.players){

   if(d.players!==s.seats.length)s.help='Nowy skład '+formatName(d.players)+' • '+d.players+' miejsc, w tym boty.'
 }
}
function stepper(x,y,w,label,k,val,enabled=true){
 const a=enabled?'plus:'+k:'',d=enabled?'minus:'+k:'',n=k==='side'?245:small?222:220,left=x+w-n-12
 const sz=k==='side'?18:String(val).length>13?16:18
 return text(x+16,y+26,label,small?19:18,enabled?cream:dim)+
 button(left,y,39,37,'‹',d,'',23)+button(left+42,y,n-84,37,val,a,'',sz)+button(left+n-39,y,39,37,'›',a,'',23)
}
function mark(x,y,w,label,k,v){
 let a=w-42
 return hit('plus:'+k,label+' • '+(v?'włączone':'wyłączone'),group(x,y,
 rect(8,0,w-16,38,'#271f15','none',3,.46)+text(16,26,label,19,v?cream:dim)+
 rect(a,6,26,26,v?'#50381b':'#100d09',v?'#eabd76':'#837055',3)+
 (v?path('M'+(a+5)+' 19l6 6 11 -13','none','#ffda86',3):'')))
}
function section(x,y,b,which){
 let d=state.edit
 let o=panel(x,y,b,530)+title(x+b/2,y+32,which?'Zasady rozgrywki':'Mapa losowa',25)+line(x+13,y+45,b-26)
 const row=(i,label,key,val,enabled=true)=>{o+=stepper(x,y+55+i*47,b,label,key,val,enabled)}
 const tick=(i,label,key)=>{o+=mark(x,y+55+i*47,b,label,key,d[key])}
 if(!which){
  row(0,'Rozmiar mapy','side',mapName(d.side))
  row(1,'Typ mapy','shape',shapes[d.shape])
  row(2,'Teren','terrain',terrain[d.terrain])
  row(3,'Surowce na mapie','deposits',amounts[d.deposits])
  tick(4,'Strzeżone pozycje startowe','guarded')
  tick(5,'Dzikie zwierzęta','animals')
  tick(6,'Magiczne przedmioty','items')
  tick(7,'Klify','cliffs')
  tick(8,'Magiczne wrota','gateways')
  o+=text(x+16,y+503,'Maks. '+maxPlayers(d.side)+' uczestników na tej mapie',17,dim)
 }else{
  row(0,'Liczba graczy z botami','players',d.players+'  ('+formatName(d.players)+')')
  row(1,'Typ gry','game',gameTypes[d.game])
  row(2,'Warunek zwycięstwa','win',wins[d.win])
  row(3,d.win===2?'Czas gry':d.win===3?'Punkty do wygranej':'Limit','limit',d.win<2?'Brak':d.limit+(d.win===2?' min':' pkt'),d.win>=2)
  row(4,'Limit populacji','pop',d.pop)
  row(5,'Poziom trudności','level',levels[d.level])
  row(6,'Surowce startowe','resources',amounts[d.resources])
  tick(7,'Mgła wojny','fog')
  tick(8,'Odkryta mapa na starcie','explored')
  tick(9,'Boty mogą się poddać','resign')
 }
 return o
}
const gold='#ecc078',cream='#faebce',dim='#c1b399',green='#b5db91',blue='#97caff',red='#ffad91'
const text=(x,y,t,sz=20,c=cream,align='start',bold=false,serif=false)=>`<text x="${x}" y="${y}" font-family="${serif?'Georgia, Liberation Serif, serif':'Arial, Liberation Sans, sans-serif'}" font-size="${sz}" fill="${c}" font-weight="${bold?700:400}" text-anchor="${align}">${t}</text>`
const title=(x,y,t,z=28,c=gold)=>text(x,y,t,z,c,'middle',true,true)
const rect=(x,y,w,h,fill,stroke='none',r=0,op=1)=>`<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="${r}" fill="${fill}" stroke="${stroke}" opacity="${op}"/>`
const path=(d,c='none',stroke='none',width=1)=>`<path d="${d}" fill="${c}" stroke="${stroke}" stroke-width="${width}" stroke-linejoin="round" stroke-linecap="round"/>`
const line=(x,y,w,c='#685335')=>path(`M${x} ${y}h${w}`,'none',c)
const circle=(x,y,r,c,stroke='none')=>`<circle cx="${x}" cy="${y}" r="${r}" fill="${c}" stroke="${stroke}"/>`
const group=(x,y,inside,sc=1)=>`<g transform="translate(${x} ${y}) scale(${sc})">${inside}</g>`
const hit=(act,label,content)=>act?`<g role="button" aria-label="${label}" tabindex="0" data-do="${act}"><title>${label}</title>${content}</g>`:content
function button(x,y,w,h,label,act,kind='',size=19){
 let hi=kind==='gold'&&!!act,on=kind==='on',edge=hi?'#ffd687':on?'#ecb866':act?'#957447':'#574e3b'
 return hit(act,label,group(x,y,rect(0,2,w,h,'#030201','#030201',5)+rect(0,0,w,h,'url(#stone)',edge,5)+rect(1,1,w-2,h-2,hi?'url(#brass)':on?'url(#selected)':'url(#dark)','none',4,act?1:.95)+line(5,2,w-10,hi?'#ffe9a7':on?'#ffcd79':'#816741')+line(5,h-2,w-10,'#181106')+(small&&act&&act.startsWith('board:')?boardLabel6(w/2,h/2-3,label,on?'#ffe0a2':cream,on,true):text(w/2,h/2+size*.34,label,size,!act?'#a69882':hi?'#251603':on?'#ffe0a2':cream,'middle',hi||on,kind==='nav'||size>=22))))
}
function emblem(x,y,type,color){
 const art={
 human:circle(0,-5,4.6,color)+path('M-9 8 Q-9 0 0 0 Q9 0 9 8 Z',color),
 bot:path('M-10 -2 Q-10 -11 0 -11 Q10 -11 10 -2 L10 7 L4 10 V1 L8 -2 L1 0 V11 H-1 V0 L-8 -2 L-4 1 V10 L-10 7Z',color)+path('M0 -11V-3','none','#32261a',1.5),
 vacant:circle(0,0,9,'none',color)+path('M-4 0H4 M0 -4V4','none',color,1.4),
 shield:path('M0 -16L14 -11L12 3Q11 11 0 17Q-11 11 -12 3L-14 -11Z',color,'#f1cb85',1.4)+path('M0 -12L10 -8L9 3Q8 9 0 13Z','#1b1918')+path('M-7 -4H7M0 -9V7','none','#ffe7aa',2.2)
 }
 return group(x,y,art[type])
}
function frame(w,h){
 const phone=w<700
 let out=rect(0,0,w,h,'#070604')
 function crop(x,y,width,height,sx,sy,sw,sh){return `<svg x="${x}" y="${y}" width="${width}" height="${height}" viewBox="${sx} ${sy} ${sw} ${sh}" preserveAspectRatio="none" overflow="hidden"><use xlink:href="#skin"/></svg>`}
 const t=phone?125:249,foot=phone?32:59,l=phone?19:43
 out+=crop(0,0,w,t,280,0,1104,249)
 out+=rect(l-9,t-1,w-2*l+18,h-t-foot+6,'url(#stone)')+rect(l-9,t-1,w-2*l+18,h-t-foot+6,'#090704','none',0,.76)
 out+=crop(0,t,l,h-t-foot,320,504,44,352)+crop(w-l,t,l,h-t-foot,1303,504,44,352)
 out+=crop(0,h-foot,w,foot,281,864,1104,60)
 let head=rect(0,0,404,85,'url(#stone)','#12100c',5)+rect(0,0,404,85,'url(#shade)','#685032',5)+line(18,9,368)+line(18,75,368)+title(202,55,'MULTIPLAYER',32,'#f7c877')
 out+=group(phone?175:353,phone?84:168,head,phone?.495:1)
 return out
}
function nav(w,y){
 let list=[['Graj','home'],['Lobby','lobby'],['Pokoje','rooms'],['Rankingi','rank'],['TV Tzar','tv'],['Mój profil','profile']]
 if(session?.Social31)list.push(['Użytkownicy','users'])
 const x=small?29:61,cols=small?3:list.length,b=(w-2*x-(cols-1)*7)/cols
 return list.map(([label,id],k)=>button(x+k%cols*(b+7),y+Math.floor(k/cols)*53,b,46,label,'go:'+id,state.page===id?'on':'nav',small?22:list.length>6?18:23)).join('')
}
function panel(x,y,w,h){return rect(x,y,w,h,'#100e0b','#735939',6)+rect(x+3,y+3,w-6,h-6,'url(#shade)','#352c21',4,.7)}
function art30(w,h,inner){
 return `<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 ${w} ${h}" width="${w}" height="${h}" aria-label="OpenTzar Multiplayer">
 <defs>
 <image id="skin" width="1672" height="941" xlink:href="${skin}"/>
 <pattern id="stone" patternUnits="userSpaceOnUse" width="160" height="160"><image width="160" height="160" xlink:href="${stone}"/></pattern>
 ${[['brass','#ffdc91','#dd9c40','#ba7624'],['shade','#221c14','#13100d','#0e0b08'],['dark','#322b22','#1c1914','#14100c'],['selected','#754c20','#493116','#35220e']].map(([id,f,m,l])=>`<linearGradient id="${id}" x2="0%" y2="100%"><stop stop-color="${f}" stop-opacity=".92"/><stop offset=".48" stop-color="${m}" stop-opacity=".89"/><stop offset="1" stop-color="${l}" stop-opacity=".94"/></linearGradient>`).join('')}
 </defs>`+inner+'</svg>'
}

const assert=require('node:assert/strict')
const fs=require('node:fs'),vm=require('node:vm')
const s=fs.readFileSync('portal.js','utf8').replace(/const note=[^\n]+/,'const note=say').replace(/\ninit30\(\)\.catch\([^\n]*\)\s*$/,'')
const elems={},logs=[]
let html='',notice=''
const make=()=>({
 Nick:'A',Self:true,Ally:true,Present:true,Left:false,Praise:[],Reports:[],WhyPraise:'',WhyReport:''
})
const peer=()=>({
 Nick:'B<unsafe>',Self:false,Ally:false,Present:true,Left:false,Praise:[1,2],Reports:[3],WhyPraise:'',WhyReport:''
})
let view={Match:'match42',State:'recorded',Notice:'Wynik zapisany',Won:true,Steps:6500,Players:[make(),peer()]}
const ctx={state:{},location:{hash:''},window:{chrome:{webview:{addEventListener(){}}}},document:{getElementById:id=>elems[id]||null,addEventListener(){},activeElement:{tagName:'BODY'}},setInterval(){},crypto:{randomUUID(){return '11111111-1111-4111-8111-111111111111'}},send:async(op,args={})=>{
 logs.push([op,args])
 if(op==='postmatch'&&args.Kind===1)return {Message:'Opuszczono'}
 if(op==='postmatch')return view
 if(op==='praise'){view={...view,Players:[make(),{...peer(),Praise:[],WhyPraise:'Limit'}]};return {Message:'Przyznano pochwałę'}}
 if(op==='report')return {Message:'Zgłoszono do sprawdzenia'}
 return true
},display:v=>html=v,say:v=>notice=v,normal(){logs.push(['render'])}}
vm.createContext(ctx);vm.runInContext(s,ctx)
vm.runInContext("session={Nick:'A'};rpc=send;show=display;render=async()=>normal()",ctx)
async function run(){
 await ctx.play('join',{Match:'old-room',Size:1})
 assert.equal(logs[0][0],'join');assert.equal(logs[1][0],'postmatch')
 assert.equal(logs[0][1].Attempt,logs[1][1].Attempt)
 assert.match(html,/Podsumowanie meczu — wspólne lobby/)
 assert.match(html,/Zwycięstwo/)
 assert.match(html,/B&lt;unsafe&gt;/)
 assert.doesNotMatch(html,/B<unsafe>/)
 assert.match(html,/postRate:1/)
 assert.doesNotMatch(html,/postRate:0/)
 await ctx.cmd('postRate:1')
 assert.match(html,/postPraise:1/);assert.match(html,/postReport:1/)
 elems.postPraise={value:'2'}
 await ctx.cmd('postPraise:1')
 const praise=logs.find(r=>r[0]==='praise')
 assert.equal(praise[1].Match,'match42');assert.equal(praise[1].Kind,2);assert.equal(praise[1].Target,'B<unsafe>')
 assert.doesNotMatch(html,/postPraise:1/)
 elems.postReport={value:'3'}
 await ctx.cmd('postReport:1')
 assert.equal(logs.find(r=>r[0]==='report')[1].Kind,3)
 await ctx.cmd('postLeave')
 assert.equal(logs.find(r=>r[0]==='postmatch'&&r[1].Kind===1)[1].Attempt,logs[0][1].Attempt)
 logs.length=0
 await ctx.play('spectate',{Match:'show'})
 assert.equal(logs[0][0],'spectate');assert.equal(logs.some(r=>r[0]==='postmatch'),false)
 console.log('PASS exact attempt, same result lobby, self excluded, escaped roster, praise/report actions, leave, spectator excluded')
}
run().catch(e=>{console.error(e);process.exit(1)})

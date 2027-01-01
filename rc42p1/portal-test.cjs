const assert=require('node:assert/strict')
const fs=require('node:fs'),vm=require('node:vm')
const s=fs.readFileSync('portal.js','utf8')
const begin=s.indexOf('async function cmd(action)'),end=s.indexOf('\nfunction ',begin)
const end2=s.indexOf('\nasync function ',begin+1)
const tail=[end,end2].filter(v=>v>begin).sort((a,b)=>a-b)[0]
const source=s.slice(begin,tail)
const ctx={data:[],game:false,room:null,session:{Nick:'ala'},botOffer:null,log:[],note(text){this.log.push(['note',text])},roomView(){},count:r=>r.Config.Players,people(){return ctx.room.Players.length+ctx.room.Config.Bots.length},roomOp(action,params){ctx.log.push([action,params])}}
ctx.note=text=>ctx.log.push(['note',text])
vm.createContext(ctx);vm.runInContext(source,ctx)
async function run(){
 const mk=(host='ala',ready=false)=>({ID:'room',Host:host,Players:[{Nick:'ala',Ready:ready},{Nick:'bob',Ready:false}],Config:{Players:8,Bots:[]}})
 ctx.room=mk()
 await ctx.cmd('ready')
 assert.equal(ctx.botOffer.missing,6);assert.equal(ctx.log.length,0)
 await ctx.cmd('fillBotsNo')
 assert.equal(ctx.botOffer,null);assert.equal(ctx.log[0][0],'note')
 ctx.log=[]
 await ctx.cmd('ready')
 await ctx.cmd('fillBotsYes')
 assert.equal(ctx.log[0][0],'ready');assert.equal(ctx.log[0][1].Kind,42);assert.equal(ctx.log[0][1].Target,'6')
 ctx.room=mk();ctx.log=[]
 await ctx.cmd('ready');ctx.room.Players.push({Nick:'cat'})
 await ctx.cmd('fillBotsYes');assert.equal(ctx.log[0][0],'note')
 ctx.room=mk('bob');ctx.log=[]
 await ctx.cmd('ready');assert.equal(ctx.log[0][0],'ready');assert.equal(ctx.log[0][1],undefined)
 ctx.room=mk('ala',true);ctx.log=[]
 await ctx.cmd('ready');assert.equal(ctx.log[0][0],'ready')
 console.log('PASS host fill confirm/decline/stale/nonhost/cancel-ready')
}
run().catch(e=>{console.error(e);process.exit(1)})

from pathlib import Path
src=Path('build-editor/src/src')
p=src/'bin/retzar-arena.rs'
s=p.read_text().replace('let source = root();','let source = std::env::current_dir()?;')
s=s.replace('let mut mission = opened.mission;', '''let mut mission = opened.mission;
    mission.game_rules.no_fog = std::env::var_os("NO_FOG").is_some();
    mission.game_rules.explored = std::env::var_os("EXPLORED").is_some();''')
s=s.replace('Duration::from_secs(1),\n        10,','Duration::from_millis(100),\n        100,')
s=s.replace('    let start = Instant::now();','''    println!("rules {:?} initial {} AI {}",w.mission.game_rules,w.mission.objects.len(),w.sim.gameplay.ai.players.len());
    let start = Instant::now();''')
s=s.replace('    report.seconds = start.elapsed().as_secs_f64();','''    report.seconds = start.elapsed().as_secs_f64();
    println!("seconds={:.6} ticks={} objects={} state={}",report.seconds,w.sim.ticks,w.mission.objects.len(),blake3::hash(&state(&w)));''')
s=s.replace('        for _ in 0..60 {','''        let minute_start=Instant::now();
        for _ in 0..60 {''',1)
s=s.replace('        report.minutes = minute;', '''        println!("minute={} ms={:.3} ticks={} objects={}",minute,minute_start.elapsed().as_secs_f64()*1000.0,w.sim.ticks,w.mission.objects.len());
        report.minutes = minute;''')
p.write_text(s)
p=src/'gameplay.rs'
s=p.read_text()
a=s.index('fn step(\n',s.index('pub fn advance_with_diplomacy('))
b=s.index('/// 0x504e30: a unit casting heal',a)
body=s[a:b]
names=['fell_under_grounds(', 'movement::refresh(', 'if sim.ticks % 40', 'economy(', 'ai::places::watch(', 'ai::think::watch(', 'fish_patches(', 'let count = m.objects.len();', 'if !sim.gameplay.ai_taken.is_empty()', 'if sim.ticks % 5 == 0 {']
for i,name in enumerate(names):
    anchor='\n    '+name
    assert body.count(anchor)==1,name
    line='let mut timer=std::time::Instant::now(); let mut profile=[0u64;10];' if i==0 else f'profile[{i-1}]=timer.elapsed().as_nanos() as u64; timer=std::time::Instant::now();'
    body=body.replace(anchor,'\n    '+line+anchor)
body=body.rstrip()[:-1]+'''
    profile[9]=timer.elapsed().as_nanos() as u64;
    thread_local! { static T: std::cell::RefCell<[u64;10]>=const {std::cell::RefCell::new([0;10])}; }
    T.with(|t| {
        let mut acc=t.borrow_mut();
        for (total,dt) in acc.iter_mut().zip(profile) {*total+=dt;}
        if sim.ticks%1200==0 {println!("STAGES {} {:?}",sim.ticks/1200,*acc); *acc=[0;10];}
    });
}
'''
p.write_text(s[:a]+body+s[b:])
# Split out fish and cattle and measure the slowest 100 ms Turbo batches.
s=p.read_text()
a=s.index('fn step(\n',s.index('pub fn advance_with_diplomacy('))
b=s.index('/// 0x504e30: a unit casting heal',a)
body=s[a:b]
needle='    poach_cows(sim, m, lib);'
assert body.count(needle)==1
body=body.replace(needle,'    profile[10]=timer.elapsed().as_nanos() as u64;\n'+needle)
body=body.replace('[0u64;10]','[0u64;11]').replace('[u64;10]','[u64;11]').replace('[0;10]','[0;11]')
p.write_text(s[:a]+body+s[b:])
p=src/'bin/retzar-arena.rs'
s=p.read_text()
needle='            second(&mut w, c);'
assert s.count(needle)==1
s=s.replace(needle,'''            let batch=Instant::now();
            second(&mut w, c);
            println!("BATCH {} {}",w.sim.ticks,batch.elapsed().as_micros());''')
p.write_text(s)
# Trace isolated long stalls without changing unit behaviour or adding
# per-actor timers outside the section under examination.
p=src/'gameplay.rs'
s=p.read_text()
a=s.index('fn step(\n',s.index('pub fn advance_with_diplomacy('))
b=s.index('/// 0x504e30: a unit casting heal',a)
body=s[a:b]
needle='    for i in 0..count {'
assert body.count(needle)==1
body=body.replace(needle,'''    for i in 0..count {
        let _actor_probe = (17681..=17700).contains(&sim.ticks).then(|| ActorProbe(
            std::time::Instant::now(), sim.ticks, i, m.objects[i].class, m.objects[i].owner));
''').replace('    T.with(|t| {','''    if profile[..10].iter().sum::<u64>()>14_000_000 {
        println!("SLOW {} {:?}",sim.ticks, profile);
    }
    T.with(|t| {''')
p.write_text(s[:a]+body+'''
struct ActorProbe(std::time::Instant,u64,usize,usize,u8);
impl Drop for ActorProbe {
    fn drop(&mut self){
        let t=self.0.elapsed().as_micros();
        if t>1000 {println!("ACTOR tick={} index={} class={} owner={} us={}",self.1,self.2,self.3,self.4,t);}
    }
}
'''+s[b:])
p=src/'gameplay/ai/think.rs'
s=p.read_text()
for ix,needle in enumerate(['p.search_on(&mut w);','p.forest_on(&mut w);','p.look(&mut w, k, &others);']):
    assert s.count(needle)==1
    s=s.replace(needle,'''let profile_time=std::time::Instant::now();
        let phase=p.phase;
        '''+needle+'''
        if profile_time.elapsed().as_millis()>2 {
            println!("AI tick={} kingdom={} event='''+['site','forest','look'][ix]+''' phase={} us={}",w.sim.ticks,k,phase,profile_time.elapsed().as_micros());
        }''')
p.write_text(s)
for unit,functions in [('navy',['navy','fish_patch','harbor_spot']),('defence',['towers','defences','defence','raise']),('build',['place','search','lay','builder','safe']),('think',['find_home','take_over'])]:
    p=src/('gameplay/ai/'+unit+'.rs')
    s=p.read_text()
    for name in functions:
        i=s.index('fn '+name+'(')
        k=s.index('{',i)+1
        s=s[:k]+'''
        let _region=RegionTrace(std::time::Instant::now(),"'''+name+'''");
'''+s[k:]
    p.write_text(s+'''
struct RegionTrace(std::time::Instant,&'static str);
impl Drop for RegionTrace {
    fn drop(&mut self){
        let t=self.0.elapsed().as_micros();
        if t>1500 {println!("PROFILE {} us={}",self.1,t);}
    }
}
''')

# Compare every candidate list to the pre-optimization implementation, and
# the selected target of each AI place to a separate, unbatched scan.
p=src/'gameplay/combat.rs'
s=p.read_text()
a=s.index('#[cfg(test)]\nfn reference_candidates(')
b=s.index('#[cfg(test)]\nmod tests',a)
body=s[a:b]
assert body.count('#[cfg(test)]')==3
body=body.replace('#[cfg(test)]','').replace('assert_eq!(order, reference_candidates','''if COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed) % 10000 == 0 {
        println!("AUDIT lists={} places={}", COUNT.load(std::sync::atomic::Ordering::Relaxed), PLACES.load(std::sync::atomic::Ordering::Relaxed));
    }
    assert_eq!(order, reference_candidates''').replace('assert_eq!(found, best_in','''PLACES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                assert_eq!(found, best_in''')
p.write_text(s[:a]+'''static COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static PLACES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
'''+body+s[b:])

from pathlib import Path
import runpy
runpy.run_path("Online21/fixture.py")
p=Path("Online04/duel.rs")
s=p.read_text()
def change(a,b):
 global s
 assert s.count(a)==1,a
 s=s.replace(a,b)
change('let h:serde_json::Value=if review','let mut h:serde_json::Value=if review')
change('let limit=h["Ticks"]','let mut limit=h["Ticks"]')
change('''        assert!((1..=504000).contains(&limit));
        for (t,line) in std::io::BufRead::lines(std::io::stdin().lock()).enumerate(){
            let (tick,batch,status):online::Frame14=serde_json::from_str(&line.unwrap()).unwrap();''','''        assert_eq!(limit==0,h["Stream"]==true);
        let mut t=0usize;
        for line in std::io::BufRead::lines(std::io::stdin().lock()){
            let line=line.unwrap();
            if let Some((winner,hash))=ranked_line22(&line,t as u64,&mut limit).unwrap(){
                h["Winner"]=serde_json::json!(winner);
                h["Hash"]=serde_json::json!(hash);
                continue;
            }
            let (tick,batch,status):online::Frame14=serde_json::from_str(&line).unwrap();''')
change('        }\n        assert!(sim.gameplay.script.over.is_some());','''            t+=1;
        }
        assert_eq!(t as u64,limit);
        assert!(sim.gameplay.script.over.is_some());''')
change('if tick==limit-1{','if limit>0 && tick==limit-1{')
# Track time spent actually processing frames separately from network waits.
change('    while step<limit {','''    let mut work_us:Vec<u128>=Vec::new();
    while step<limit {''')
change('        let result=online::frame','''        let begin22=std::time::Instant::now();
        let result=online::frame''')
change('        step+=1;sent=false;', '''        work_us.push(begin22.elapsed().as_micros());
        step+=1;sent=false;
        if step%1200==0 || step==limit {
            work_us.sort_unstable();
            println!("WORK22 {} {} {}",step,work_us[work_us.len()*95/100],work_us.last().unwrap());
            work_us.clear();
        }''')
s+='\n// TEST22 ranked transcript reader'+Path("Online13/verify.rs").read_text().split('// TEST22 ranked transcript reader',1)[1]
p.write_text(s)

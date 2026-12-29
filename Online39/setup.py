from pathlib import Path
p=Path('Online04/duel.rs')
s=p.read_text()
def edit(a,b):
 global s
 assert s.count(a)==1,a
 s=s.replace(a,b)
edit('if !review{online::join(n);}', '''let stride=std::env::var("STRIDE39").unwrap().parse::<usize>().unwrap();
    if let Ok(q)=std::env::var("REQUEST39"){online::enter(n,serde_json::from_str(&q).unwrap());}
    else if !review{online::join(n);}''')
edit('let result=online::frame','let stamp=std::time::Instant::now();let result=online::frame')
edit('step+=1;sent=false;', '''let cost=stamp.elapsed().as_micros();step+=1;sent=false;
        if online::watching21() && step==2{
            online::command36(&mut sim,&mut m,&mut g,&lib,online::TvAction36::Fog);
        }''')
edit('        let resources:Vec<_>=m.kingdoms.iter().map(|k|k.resources).collect();\n        let data=', '''        let stamp=std::time::Instant::now();
        if step%stride==0 || step==limit{
        let resources:Vec<_>=m.kingdoms.iter().map(|k|k.resources).collect();
        let data=''')
edit('        if short {','''        }
        println!("COST39 {step} {cost} {}",stamp.elapsed().as_micros());
        if short {''')
p.write_text(s)

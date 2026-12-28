from pathlib import Path
import runpy
runpy.run_path("Online26/setup.py")
p=Path("build-editor/src/Cargo.toml")
with p.open("a") as out:
    out.write('\n[dev-dependencies.rmp-serde]\nversion = "=1.3.0"\n')
p=Path("Online04/duel.rs")
s=p.read_text()
a=s.index("let data=serde_json::to_vec(",s.index("else if step%20==0"))
b=s.index("writeln!(trace",a)
s=s[:a]+"let timer33=std::time::Instant::now();\n        "+s[a:b].replace('serde_json::to_vec','rmp_serde::to_vec')+s[b:]
marker='writeln!(trace,"{step} {}",blake3::hash(&data)).unwrap();'
assert s.count(marker)==1
s=s.replace(marker,marker+"""
        if step%1000==0 {println!("SNAP33 {} {} {}",step,timer33.elapsed().as_micros(),data.len());}
""")
marker='if spectator && !sent && step==100{'
assert s.count(marker)==1
s=s.replace(marker,"""
        if spectator && !sent && step==620 && std::env::var_os("QA33_TV").is_some(){
            let before33=online::final14(&sim,&m).unwrap();
            let old=online::slot();
            for i in 0..count {
                online::controls21(&mut sim,&mut m,&mut g,&lib,[true,false,false,false,false],&[]).unwrap();
                if i==0 {assert_ne!(old,online::slot());}
            }
            assert_eq!(old,online::slot());
            let mut labels=std::collections::BTreeSet::new();
            for _ in 0..3 {
                labels.insert(online::controls21(&mut sim,&mut m,&mut g,&lib,[false,false,true,false,false],&[]).unwrap());
            }
            assert_eq!(labels.len(),3);
            let f=online::controls21(&mut sim,&mut m,&mut g,&lib,[false,true,false,false,false],&[]).unwrap();
            let h=online::controls21(&mut sim,&mut m,&mut g,&lib,[false,true,false,false,false],&[]).unwrap();
            assert_ne!(f,h);
            online::controls21(&mut sim,&mut m,&mut g,&lib,[false,false,false,true,false],&[]).unwrap();
            for _ in 0..20 {assert!(online::frame(&mut sim,&mut m,&mut g,&lib,&c,vec![]).unwrap());}
            assert!(!online::replaying());
            online::controls21(&mut sim,&mut m,&mut g,&lib,[false,false,false,false,true],&[]).unwrap();
            assert!(online::replaying());
            for _ in 20..620 {assert!(online::frame(&mut sim,&mut m,&mut g,&lib,&c,vec![]).unwrap());}
            assert!(before33==online::final14(&sim,&m).unwrap());
            println!("TV33 verified F6 F7 F8 F9 F10");
        }
        """+marker)
p.write_text(s)
p=Path("Online29/worker.py")
s=p.read_text().replace("if i>=80:env", "if i==80:env['QA33_TV']='1'\n        if i>=80:env")
s=s.replace("if i>=80:return data", """if i==80:
        assert any(l.startswith('TV33 verified') for l in logs)
        print('TV33 controls and replay state PASS')
    if i>=80:return data
    snaps=[tuple(map(int,l.split()[1:])) for l in logs if l.startswith('SNAP33 ')]
    assert len(snaps)>=12
    data['snap33']=snaps[11]""")
p.write_text(s)
p=Path('Online29/host.py')
s=p.read_text().replace("    print('MATCH29'", """    print('SNAP33',size,[r['snap33'] for r in group])
    print('MATCH29'""")
p.write_text(s)

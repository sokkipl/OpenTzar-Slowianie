from pathlib import Path
p=Path('Online04/duel.rs')
s=p.read_text()
assert s.count('online::join(n);')==1
p.write_text(s.replace('online::join(n);','''let mut line=String::new();
        std::io::stdin().read_line(&mut line).unwrap();
        online::enter(n,serde_json::from_str(&line).unwrap());''').replace('let setup=online::setup(count);','''let mut setup=online::setup(count);
        online::apply30(&mut setup,seed,&[("desert".into(),"".into())],&[Default::default(),("A".into(),"".into()),("B".into(),"".into())]);
        assert_eq!(setup.options.as_ref().unwrap().population,150);
        assert!(setup.random_generation.as_ref().unwrap().cliffs);
        assert_eq!(setup.kingdoms[2].ai,"B");
        assert_eq!(setup.kingdoms[3].ai,"A");
        assert_eq!(online::side(),192);'''))

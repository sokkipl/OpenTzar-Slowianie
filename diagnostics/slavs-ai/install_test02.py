"""Install Slavic default skirmish TEST02 on the exact WMP-1.6 assembly."""
from pathlib import Path
import subprocess
import sys
install=Path(__file__).resolve().parent
engine=Path(sys.argv[1]).resolve()
# Git for Windows can convert the patch to CRLF on checkout. Match the
# exact native source anchors in LF before applying, including in nested CI.
for target in ("src/gameplay/ai.rs","src/gameplay/ai/script.rs"):
    source=engine/target
    raw=source.read_bytes()
    source.write_bytes(raw.replace(b"\r\n",b"\n"))
patch=(install/"SI_SLOWIAN_WMP16.patch").read_bytes().replace(b"\r\n",b"\n")
subprocess.run(["git","apply","--no-index","-"],input=patch,cwd=engine,check=True)
root=engine/"src/gameplay/ai"
p=root/"slavs_skirmish.ais"
s=p.read_text()
assert s.endswith("rule when barrack 2, farm have 30 peon end\n")
p.write_text(s+'''
; As in RANDOM.AIS, NORMAL is inclusive and HARD adds more, not bonus income.
; Keep the tested opener. Start the new branches only after the guild and an army.
rule when not difficulty normal, academy, peon 20, tribal 8, time 1200000 trigger SlavsAdvanced end
rule when difficulty normal, not difficulty hard, academy, peon 16, tribal 7, time 900000 trigger SlavsAdvanced end
rule when difficulty hard, academy, peon 14, tribal 6, time 660000 trigger SlavsAdvanced end

{ critical rule when trigger SlavsAdvanced end
  ; Use the gold/stone reserve pattern of the original faction scripts.
  rule when not magetower have 3000 gold end
  rule when not magetower have 2000 stone end
  rule when gold 3000, stone 2000 have magetower end
  rule when magetower have 1 mage end
  rule when magetower, mage have te_sl_perun end

  rule when magetower, not cathedral have 3000 gold end
  rule when magetower, not cathedral have 2000 stone end
  rule when magetower, gold 3000, stone 2000 have cathedral end
  rule when cathedral have te_healing end
  rule when cathedral have church end
  rule when church have 1 priest end

  { critical rule when difficulty normal end
    rule when magetower, te_sl_perun have 2 mage end
    rule when magetower, te_sl_perun have te_sl_leszy end
    rule when cathedral, te_healing have te_bless end
    rule when church, te_bless have 2 priest end
  }
  { critical rule when difficulty hard end
    rule when magetower, te_sl_perun have 3 mage end
    rule when cathedral, te_bless have te_sl_reaction end
    rule when church, te_sl_reaction have 3 priest end
    rule when barrack 2, peon 22 have 3 barrack end
    rule when barrack 3, te_sl_lances have 8 lancer end
    rule when barrack 3, te_sl_throwing have 6 javelin end
  }
}
''',encoding="utf-8")
def once(s,a,b):
    if s.count(a)!=1: raise ValueError(f"WMP-1.6 TEST02 anchor: {a[:90]}")
    return s.replace(a,b,1)

p=root/"spells.rs"
s=p.read_text()
s=once(s,"pub(crate) fn before_attack(",'''// Only the new default Slavic skirmish plan gets faction-specific
// casting. Campaign and explicitly selected scripts keep native behavior.
fn slavic_spell_profile(difficulty:usize)->(u16,bool,bool){
    match difficulty{
        0=>(100,false,false),
        1=>(85,true,false),
        _=>(65,true,true),
    }
}
#[cfg(test)]
#[test]
fn slavic_test02_cast_profile_progresses_without_bonus_mana(){
    assert_eq!(slavic_spell_profile(0),(100,false,false));
    assert_eq!(slavic_spell_profile(1),(85,true,false));
    assert_eq!(slavic_spell_profile(2),(65,true,true));
}
fn slavic_before_attack(
    sim:&Simulation,m:&MissionWorld,lib:&ObjectLibrary,c:&Catalog,u:usize,t:usize,
    threatened:bool,
)->Option<Intent>{
    let o=&m.objects[u];
    let x=&m.objects[t];
    let pl=sim.gameplay.ai.players.get(&o.owner)?;
    if o.civilization!=world::SLAVS || !uses_slavs_skirmish(o.civilization,script_name(&pl.script,&m.game_rules)) ||
        o.flags&(FLAG_STORY|FLAG_DYING)!=0 || !alive(o) || !alive(x) ||
        x.owner==0 || !enemy(m,o.owner,x.owner) || !target_known(sim,m,o.owner,t)
    {return None;}
    let distance=u32::from(o.x.abs_diff(x.x).max(o.y.abs_diff(x.y)));
    let (min_hp,summon,convert)=slavic_spell_profile(m.game_rules.difficulty);
    let known=|key:&str|{
        let (reach,mana)=spell_parameters(c,m,o,key);
        distance<=reach && sim.objects[u].mana>=mana && c.permitted(key,o,lib) && c.available(key,o,m).is_ok()
    };
    let cell=[x.x,x.y];
    if o.class==class::PRIEST && convert && x.class!=class::PEON && !machine(x) &&
        x.health>=80 && reaction_target(sim,m,o.owner,t) && known("sl_reaction")
    {return Some(Intent::Cast{key:"sl_reaction".into(),cell,target:Some(t)});}
    if o.class!=class::MAGE{return None;}
    if !x.building() && summon && threatened && known("sl_leszy") &&
        !m.objects.iter().any(|a|a.owner==o.owner&&a.class==class::LESZY&&alive(a))
    {return Some(Intent::Cast{key:"sl_leszy".into(),cell:[o.x,o.y],target:None});}
    if (crate::selection::unit(x)||x.building()) &&
        (threatened || (m.game_rules.difficulty>0 && x.health>=min_hp)) && known("sl_perun")
    {return Some(Intent::Cast{key:"sl_perun".into(),cell,target:Some(t)});}
    None
}

pub(crate) fn before_attack(''')
s=once(s,'''    if matches!(x.class, 23..=25)''','''    if let Some(intent)=slavic_before_attack(sim,m,lib,c,u,t,aimed){return Some(intent);}
    if matches!(x.class, 23..=25)''')
p.write_text(s,encoding="utf-8")

p=root/"script.rs"
s=p.read_text()
s+='''
#[cfg(test)]
#[test]
fn slavic_test02_compiles_native_difficulty_and_builds_both_branches(){
    let source=include_str!("slavs_skirmish.ais");
    let types=CLASSES.iter().map(|s|s.to_string()).chain(
        source.split(|c:char|!c.is_ascii_alphanumeric()&&c!='_')
            .filter(|s|s.starts_with("te_")).collect::<std::collections::BTreeSet<_>>()
            .into_iter().map(str::to_owned)
    ).collect::<Vec<_>>();
    let lib=Library::new([("DATA/AI/HOUSES.AI".to_string(),b"rule when castle have 1 house end".to_vec())],types);
    let p=lib.compile_slavs_skirmish().unwrap();
    let have=|name:&str,count:u16|p.rules.iter().any(|r|r.have.is_some_and(|h|h.count==count&&lib.name(h.kind)==Some(name)));
    assert!(p.conditions.contains(&Condition::Difficulty(1)));
    assert!(p.conditions.contains(&Condition::Difficulty(2)));
    for name in ["magetower","cathedral","church","mage","priest","te_healing","te_sl_perun","te_sl_leszy","te_sl_reaction"]{
        assert!(have(name,1),"{name} must be a native goal");
    }
    assert!(have("mage",3)&&have("priest",3)&&have("lancer",8));
    assert!(have("barrack",1)&&have("tribal",5)&&have("slinger",4));
}
'''
p.write_text(s,encoding="utf-8")
print("SI Slavic TEST02: original start, late magic/religion, three native difficulty profiles")

p=root.parent/"ai.rs"
s=p.read_text()
s+='''
#[cfg(test)]
#[test]
#[ignore = "Requires original Tzar archives in TZAR_DATA_ROOT"]
fn slavic_test02_real_faction_religion_and_magic_tree(){
    let root=std::env::var_os("TZAR_DATA_ROOT").expect("TZAR_DATA_ROOT");
    let assets=GameAssets::open(std::path::Path::new(&root)).unwrap();
    let c=Catalog::load(&assets).unwrap();
    let lib=ObjectLibrary::load(&assets,"grass").unwrap();
    let program=c.ai.compile_slavs_skirmish().unwrap();
    assert!(!program.rules.is_empty());
    let civ=world::SLAVS;
    let names=tree::names(&c,&lib,civ);
    for name in ["magetower","cathedral","church","mage","priest","te_healing","te_bless","te_sl_perun","te_sl_leszy","te_sl_reaction"]{
        assert!(names.contains(name),"missing {name} in the real Slavic tree");
    }
    let producer=|kind:&str|tree::producer(&c,&lib,civ,c.ai.kind(kind).unwrap() as usize);
    assert_eq!(producer("mage"),c.ai.kind("magetower").map(usize::from));
    assert_eq!(producer("priest"),c.ai.kind("church").map(usize::from));
    assert_eq!(producer("te_sl_perun"),producer("mage"));
    assert_eq!(producer("te_sl_reaction"),Some(class::CATHEDRAL));
}
'''
p.write_text(s,encoding="utf-8")

from pathlib import Path
import sys,zipfile,subprocess,tempfile,shutil
here=Path(__file__).resolve().parent
engine=Path(sys.argv[1]).resolve()
src=engine/'src'
with tempfile.TemporaryDirectory() as temp:
    tmp=Path(temp)
    for name in ['src/gameplay.rs','src/gameplay/production_tests.rs','src/hud.rs']:
        (tmp/name).parent.mkdir(exist_ok=True,parents=True)
        (tmp/name).write_bytes((engine/name).read_bytes().replace(b'\r\n',b'\n'))
    patch=(here/'Leszy800.patch').read_bytes().replace(b'\r\n',b'\n')
    subprocess.run(['git','-c','core.autocrlf=false','apply','--verbose','-'],cwd=tmp,check=True,input=patch)
    assert 'pub const LESZY_MANA' in (tmp/'src/gameplay.rs').read_text(encoding='utf8')
    shutil.copytree(tmp/'src',src,dirs_exist_ok=True)
with zipfile.ZipFile(here/'effects.zip') as z:
    for name in ['mist','piechota','konnica']+['sun'+str(i) for i in range(8)]:
        (src/(name+'.png')).write_bytes(z.read(name+'.png'))
def edit(a,b):
    global s
    if s.count(a)!=1: raise ValueError((a,s.count(a)))
    s=s.replace(a,b)
p=src/'chram.rs'
s=p.read_text(encoding='utf8')
edit('"priest"|"sl_priest"=>"Kapłan"','"priest"|"sl_priest"=>"Żerca"')
p.write_text(s,encoding='utf8')
p=src/'gameplay.rs'
s=p.read_text(encoding='utf8')
edit('fn pagan_reaction(','''fn sun_mark(sim:&mut Simulation,m:&MissionWorld,owner:u8,at:[u16;2]) {
    let name=["sl_sun0","sl_sun1","sl_sun2","sl_sun3","sl_sun4","sl_sun5","sl_sun6","sl_sun7"][m.color_slot(owner).unwrap_or(0)];
    flash(sim,Flash{image:name,at:[at[0] as i32*32+16,at[1] as i32*32-22],fps:20,loops:1,prio:200,hold_ms:0,glow:0,column:0,delay_ms:0});
}
fn pagan_reaction(''')
edit('        overlay(sim,m,lib,j,"convert_exp");','        sun_mark(sim,m,owner,dest);')
edit('if actor.action_elapsed_ms.is_multiple_of(750) {overlay(sim,m,lib,j,"convert_exp");}', 'if actor.action_elapsed_ms.is_multiple_of(1000) {sun_mark(sim,m,owner,dest);}')
edit('    overlay(sim,m,lib,j,"bless");','')
edit('flash(sim,Flash{image:"sl_roots_ground",at:[at[0] as i32*32+16,at[1] as i32*32+16],fps:12,loops:1,prio:200,hold_ms:0,glow:0,column:0,delay_ms:0});','''let image=if matches!(target.class,8|10|11|34|35|class::RIDER|class::LANCER|class::HEAVYHORSE) {"sl_vines_horse"} else {"sl_vines"};
                    flash(sim,Flash{image,at:[at[0] as i32*32+16,at[1] as i32*32+24],fps:14,loops:1,prio:200,hold_ms:0,glow:0,column:0,delay_ms:0});''')
edit('let bolt=crate::bolt::Bolt{start:pix(from),end:pix(dest),segment:4,step:3,away:7,back:1,ms:650,branches:2,lean:false,ends:0x001f,middle:0x7fff};','''let ends=[0x15df,0x7c00,0x29e3,0x7c1f,0x7fe3,0x03ff,0x7e00,0x35ad][m.color_slot(o.owner).unwrap_or(0)];
                for k in 0..3 {
                let bolt=crate::bolt::Bolt{start:pix(from),end:pix(dest),segment:4,step:3,away:if k==0 {9} else {5},back:1,ms:700,branches:10,lean:k==0,ends,middle:0x7fff};''')
edit('                used.push(j);apply_damage','                }\n                used.push(j);apply_damage')
s+="""
#[cfg(test)]
mod magic164_tests {
    use super::*;
    #[test]
    fn magic164_mana_and_order_gate() {
        assert_eq!(LESZY_MANA,800);
        assert!(charges_summon("sl_leszy") && charges_summon("spell_spawndragon"));
        for k in ["sl_mist","sl_perun","sl_reaction","spell_heal"] { assert!(!charges_summon(k)); }
    }
}
"""
p.write_text(s,encoding='utf8')
p=src/'world.rs'
s=p.read_text(encoding='utf8')
edit('crate::runtime_art::bytes("art/chram/mist_cycle.png")','include_bytes!("mist.png")')
sun=''.join(f'            "sl_sun{i}" => Some(include_bytes!("sun{i}.png").as_slice()),\n' for i in range(8))
a='        if section == "sl_roots_ground" {'
edit(a,'''        let sun: Option<&[u8]> = match section {
'''+sun+'''            _=>None,
        };
        if let Some(data)=sun {
            let sheet=Bitmap::decode_png(data)?;
            let frames=(0..20).map(|i| sheet.crop(0,32*i,32,32)).collect::<Result<Vec<_>>>()?;
            return Ok(EffectPicture{columns:1,rows:20,frames,fps:20,anchor:[16,16]});
        }
        if matches!(section,"sl_vines"|"sl_vines_horse") {
            let data:&[u8]=if section=="sl_vines" {include_bytes!("piechota.png")} else {include_bytes!("konnica.png")};
            let sheet=Bitmap::decode_png(data)?;
            let frames=(0..140).map(|i| {
                let row=if i<10 {i} else if i<132 {10+(i-10)%12} else {22+i-132};
                sheet.crop(0,56*row,88,56)
            }).collect::<Result<Vec<_>>>()?;
            return Ok(EffectPicture{columns:1,rows:140,frames,fps:14,anchor:[44,40]});
        }
'''+a)
p.write_text(s,encoding='utf8')
for f in src.rglob('*.rs'):
    if 'rooted_until' in f.read_text(encoding='utf8'):print('Roots:',f)

"""Install after magic164. Keep the order and animation systems shared with the base game."""
from pathlib import Path
import sys
src=Path(sys.argv[1])/'src'
here=Path(__file__).parent
def change(a,b):
    global s
    if s.count(a)!=1: raise ValueError((a,s.count(a)))
    s=s.replace(a,b)
p=src/'gameplay.rs'
s=p.read_text(encoding="utf8")
change('        if (key.starts_with("sl_")', '''        // A Leszy placed by an editor or loaded from an older map may have a legacy civilization.
        if key == "sl_roots" { return o.class == class::LESZY; }
        if (key.starts_with("sl_")''')
change('''                    let (_, cost) = spell_parameters(c, m, &o, key);
                    // Accept the order now. Only an in-range caster can begin charging.
                    if sim.objects[i].mana < cost && !charges_summon(key) {
                        return Err(c.notmanna.clone());
                    }''','''                    let key = key.trim();
                    if key == "sl_roots" && sim.gameplay.actors[i].roots_ready > sim.ticks {
                        return Err("Korzenie odnawiają się".into());
                    }
                    let (_, cost) = spell_parameters(c, m, &o, key);
                    if !charges_summon(key) && sim.objects[i].mana < cost {
                        return Err(c.notmanna.clone());
                    }''')
change('''                            key: key.into(),
                            cell: p,
                            target: req.target,
                        },
                        req.append,
                    )?;''','''                            key: key.into(),
                            cell: p,
                            // A summoned creature goes to the clicked ground, even if a unit there dies.
                            target: if charges_summon(key) { None } else { req.target },
                        },
                        req.append,
                    )?;
                    if charges_summon(key) && matches!(&sim.gameplay.actors[i].intent,
                        Some(Intent::Cast{key: active,..}) if active == key) {
                        let state = &mut sim.objects[i];
                        state.max_mana = state.max_mana.max(cost);
                    }''')
change('''            for j in around(sim, m, p, 2) {
                let target = &m.objects[j];''','''            let mut caught = false;
            for j in around(sim, m, p, 2) {
                let target = &m.objects[j];''')
change('sim.gameplay.actors[j].rooted_until=now+200;', '''caught = true;
                    sim.gameplay.actors[j].rooted_until=sim.gameplay.actors[j].rooted_until.max(now+200);''')
change('            sim.gameplay.actors[i].roots_ready=now+900;', '''            if !caught { return Err("Wskaż wrogie jednostki lądowe".into()); }
            sim.gameplay.actors[i].roots_ready=now+900;''')
change('''            if target.is_some_and(|j| !target_known(sim, m, o.owner, j)) {
                finish(sim, i);''','''            // Keep the ground area when a clicked target disappears during the cast.
            let (p,target) = if key == "sl_roots" && target.is_some_and(|j| !target_known(sim,m,o.owner,j)) {
                (cell,None)
            } else { (p,target) };
            if target.is_some_and(|j| !target_known(sim, m, o.owner, j)) {
                finish(sim, i);''')
change('''        !text.is_empty() && (text == self.notmanna''','''        !text.is_empty() && (matches!(text,"Wskaż wrogie jednostki lądowe" | "Korzenie odnawiają się") || text == self.notmanna''')
p.write_text(s,encoding="utf8")
p=src/'hud.rs'
s=p.read_text(encoding="utf8")
change('            if key == "sl_eye" {','''            if key == "sl_roots" && let Some(sim)=mission.simulation.as_ref() {
                let left=state.selected.iter().filter_map(|&i|sim.gameplay.actors.get(i))
                    .map(|a|a.roots_ready.saturating_sub(sim.ticks)).min().unwrap_or(0);
                if left > 0 { requirements.push(format!("Odnowienie: {} s",left.div_ceil(20))); }
            }
            if key == "sl_eye" {''')
change('"sl_roots"=>Some("Odnowienie 45 s".into()),','''"sl_roots"=>Some("Wskaż wroga lub teren • 10 s • odnowienie 45 s".into()),''')
p.write_text(s,encoding="utf8")
with (src/'gameplay/formation_drill_tests.rs').open('a',encoding='utf8') as f:
    f.write('\n'+(here/'orders.rs').read_text(encoding='utf8'))

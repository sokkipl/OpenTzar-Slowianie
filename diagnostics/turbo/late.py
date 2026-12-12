"""Install after WMP-1.6.1 turbo/apply.py. The optional profile harness is separate."""
from pathlib import Path
import sys
base=Path(sys.argv[1])
p=base/'src/gameplay.rs'
s=p.read_text(encoding="utf-8")
def once(s,original,replacement):
    assert s.count(original)==1,original
    return s.replace(original,replacement)

s=once(s,'''    let mut best: Option<usize> = None;
    for k in (0..m.objects.len()).rev() {
        let f = &m.objects[k];''','''    // Build at most one snapshot per search, never shared across commands.
    // The first actor wins even when two workers were ordered to one field.
    let mut reservations = None;
    let mut best: Option<usize> = None;
    for k in (0..m.objects.len()).rev() {
        let f = &m.objects[k];''')
s=once(s,'''            || field_worker(sim, k).is_some_and(|w| w != i)
            || (computer && f.owner != o.owner)
            || gap(k) > 20''','''            || (computer && f.owner != o.owner)
            || gap(k) > 20
            || reservations.get_or_insert_with(|| field_reservations(sim, m.objects.len(), i))[k]''')
s=once(s,'/// The peasant digging a field: one at a time (0x44d020).','''fn field_reservations(sim: &Simulation, count: usize, worker: usize) -> Vec<bool> {
    let mut taken = vec![false; count];
    for (n, actor) in sim.gameplay.actors.iter().enumerate().rev() {
        if let Some(Intent::Harvest(field)) = actor.intent
            && field < count
        {
            taken[field] = n != worker;
        }
    }
    taken
}
/// The peasant digging a field: one at a time (0x44d020).''')
# Check only the tag and index, no need to construct and drop a full Intent.
for kind,key,n in [('Trade','j',2),('Harvest','field',1),('Harvest','j',2),('Harvest','cow',1),('Harvest','k',1)]:
    pattern=f'a.intent == Some(Intent::{kind}({key}))'
    assert s.count(pattern)==n,pattern
    s=s.replace(pattern,f'matches!(a.intent, Some(Intent::{kind}(target)) if target == {key})')
p.write_text(s,encoding="utf-8")
p=base/'src/gameplay/ai/units.rs'
s=p.read_text(encoding="utf-8")
anchor='    for cy in (y - 1).max(0)..=(y + 1).min(last) {'
s=once(s,anchor,'''    // Most cells have nothing to collect. Reject that case in one pass.
    // A hit still takes the exact row-major path, rechecking after each pickup.
    if !m.objects.iter().enumerate().any(|(j, item)| {
        item.x.abs_diff(o.x) <= 1 && item.y.abs_diff(o.y) <= 1
            && idle::fighter_item(item.class) && alive(item)
            && sim.objects[j].holder.is_none()
    }) {
        return;
    }
'''+anchor)
p.write_text(s,encoding="utf-8")
p=base/'Cargo.toml'
s=p.read_text(encoding='utf-8')
assert '[profile.release.package.retzar]' not in s
p.write_text(s+'\n[profile.release.package.retzar]\nopt-level = 3\n',encoding='utf-8')

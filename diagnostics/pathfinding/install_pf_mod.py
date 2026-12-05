"""Install the optional module and equal instrumentation on both A/B variants."""
from pathlib import Path
import shutil
import sys

root = Path(sys.argv[1]) / 'src' / 'src'
here = Path(__file__).parent

def edit(path, old, new):
    p = root / path
    raw = p.read_bytes()
    text = raw.decode('utf-8').replace('\r\n', '\n')
    n = text.count(old)
    if n != 1:
        raise RuntimeError(f'{path}: expected one anchor, found {n}: {old[:130]}')
    text = text.replace(old, new, 1)
    p.write_bytes(text.encode('utf-8'))

g = 'gameplay.rs'
edit(g, 'mod pf_diag;', '''mod pf_diag;
mod pf_mod;
mod pf_perf;

pub fn configure_pathfinding_mod(root: &std::path::Path) { pf_mod::configure(root); }
pub fn pathfinding_profile_frame() { pf_perf::frame(); }
pub fn pathfinding_profile_flush() { pf_perf::flush(); }''')
edit(g, '    let mut selected: Vec<_> = req\n', '''    let _profile = (!script && !req.append && req.target.is_none() && req.cell.is_some()
        && matches!(req.order.as_str(), "context" | "move"))
        .then(|| pf_perf::order(req.selected.len()));
    let mut selected: Vec<_> = req
''')
edit(g, '        let mut group = if let Some(p) = req.cell.filter(|_| req.target.is_none()) {',
  '        let mut group = if pf_mod::enabled() && let Some(p) = req.cell.filter(|_| req.target.is_none()) {')

m = 'gameplay/movement.rs'
edit(m,'fn point_slot(sim:&Simulation,i:usize)->Option<[u16;2]> {',
    'fn point_slot(sim:&Simulation,i:usize)->Option<[u16;2]> {\n    if !pf_mod::enabled() { return None; }')
edit(m,'    let o = &m.objects[i];\n    if let Some(slot) = point_slot(sim,i)',
    '    let _profile = pf_perf::route();\n    let o = &m.objects[i];\n    if let Some(slot) = point_slot(sim,i)')
edit(m,'    if range == 0 && o.class != class::NINJA && lib.layer(o) == 1',
    '    if pf_mod::enabled() && range == 0 && o.class != class::NINJA && lib.layer(o) == 1')
edit(m,'super::ground_move::prefer_wall_route(', 'super::ground_move::prefer_clearance_route(')
edit(m,'    let q = query(lib, o, start, rect, range, repath);',
    '    let _profile = pf_perf::route();\n    let q = query(lib, o, start, rect, range, repath);')
edit('gameplay/pathing.rs',
    '        if q.cost == Cost::Land && let Some(p) = from && p[0]!=to[0] && p[1]!=to[1] {',
    '        if super::pf_mod::enabled() && q.cost == Cost::Land && let Some(p) = from && p[0]!=to[0] && p[1]!=to[1] {')
edit('gameplay/pathing.rs', '        assert!(path.len()>1);\n        assert_eq!(path.last(),Some(&[6,5]));',
    '''        if super::super::pf_mod::enabled() {
            assert!(path.len() > 1);
            assert_eq!(path.last(), Some(&[6,5]));
        } else {
            assert_eq!(path, [[6, 5]]);
        }''')
edit('main.rs','    retzar::world::mod_objects::initialize(&locations.root)?;',
    '    retzar::world::mod_objects::initialize(&locations.root)?;\n    retzar::gameplay::configure_pathfinding_mod(&locations.root);')
edit('main.rs','        run(&l, &args)\n','        let result = run(&l, &args);\n        retzar::gameplay::pathfinding_profile_flush();\n        result\n')
edit('frontend/mod.rs','fn pace_frame(menu: Res<MenuState>, mut pacer: ResMut<FramePacer>) {',
    '''fn pace_frame(menu: Res<MenuState>, mode: Res<State<Mode>>, mut pacer: ResMut<FramePacer>) {
    if *mode.get() == Mode::Mission {
        retzar::gameplay::pathfinding_profile_frame();
    }''')
for name in ['pf_mod.rs', 'pf_perf.rs']:
    shutil.copyfile(here / name, root / 'gameplay' / name)
print('Pathfinding module and A/B hooks installed')

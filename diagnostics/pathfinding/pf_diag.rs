use std::{
    collections::{BTreeMap, VecDeque},
    fmt, fs::File, io::Write,
    sync::{Mutex, OnceLock},
};

struct Trace {
    file: File,
    units: BTreeMap<usize, u16>,
    order: u64,
    tick: u64,
    lines: usize,
}

const MAX_LINES: usize = 12_000;
const WATCH_TICKS: u64 = 1_800;
static TRACE: OnceLock<Option<Mutex<Trace>>> = OnceLock::new();

pub(super) fn start(tick: u64, click: [u16; 2], units: &[(usize,u16)],
                    requested: usize, accepted: usize, order_name: &str) {
    let Some(lock) = TRACE.get_or_init(|| {
        let path = std::env::var_os("OT_PF_DIAG_LOG")?;
        let mut file = File::create(path).ok()?;
        writeln!(file, "OT_PF_DIAG v1; base=cad3c03fc8558a1e82110467f4216fd1d2226f70; tick_ms=50").ok()?;
        Some(Mutex::new(Trace { file, units: BTreeMap::new(), order: 0, tick, lines: 0 }))
    }) else { return };
    let Ok(mut s) = lock.lock() else { return };
    s.units = units.iter().copied().collect();
    s.order += 1;
    s.tick = tick;
    let order = s.order;
    let _ = writeln!(s.file, "ORDER n={order} tick={tick} requested={requested} accepted={accepted} click={click:?} input={order_name}");
}

pub(super) fn event(tick: u64, idx: usize, id: u16, kind: &str, data: fmt::Arguments<'_>) {
    let Some(Some(lock)) = TRACE.get() else { return };
    let Ok(mut s) = lock.lock() else { return };
    if tick < s.tick || tick - s.tick > WATCH_TICKS || s.units.get(&idx) != Some(&id) { return }
    let order = s.order;
    if s.lines >= MAX_LINES {
        if s.lines == MAX_LINES {
            let _ = writeln!(s.file, "LIMIT: {MAX_LINES} events reached");
            s.lines += 1;
        }
        return
    }
    let _ = writeln!(s.file, "{order}\t{tick}\t{id}\t{kind}\t{data}");
    s.lines += 1;
}

pub(super) fn route(tick: u64, idx: usize, id: u16, kind: &str,
                    here: [u16;2], rect: [i32;4], repath: bool,
                    path: Option<&VecDeque<[u16;2]>>) {
    let Some(Some(lock)) = TRACE.get() else { return };
    let active = lock.lock().is_ok_and(|s| tick >= s.tick && tick - s.tick <= WATCH_TICKS
        && s.units.get(&idx) == Some(&id));
    if !active { return }
    let head: Vec<_> = path.into_iter().flatten().take(48).copied().collect();
    event(tick, idx, id, kind, format_args!(
        "from={here:?} goal={rect:?} repath={repath} len={:?} first={head:?} last={:?}",
        path.map(VecDeque::len), path.and_then(VecDeque::back)
    ));
}

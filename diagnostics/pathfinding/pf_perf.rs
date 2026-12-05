//! Opt-in wall-clock timings for point orders and their subsequent route requests.
use std::{
    env,
    fs::File,
    io::{BufWriter, Write},
    sync::{Mutex, OnceLock},
    time::{Duration, Instant},
};

const WINDOW: Duration = Duration::from_secs(60);
const SNAPSHOT: Duration = Duration::from_secs(1);
static SESSION: OnceLock<Option<Mutex<Session>>> = OnceLock::new();

#[derive(Default)]
struct Timing {
    count: u64,
    sum: u64,
    max: u64,
    over_33: u64,
    over_50: u64,
}

impl Timing {
    fn push(&mut self, us: u64) {
        self.count += 1;
        self.sum = self.sum.saturating_add(us);
        self.max = self.max.max(us);
        self.over_33 += u64::from(us > 33_333);
        self.over_50 += u64::from(us > 50_000);
    }

    fn avg(&self) -> u64 {
        self.sum.checked_div(self.count).unwrap_or(0)
    }
}

struct Sample {
    id: u64,
    units: usize,
    start: Instant,
    last_row: Instant,
    prior_frame: Option<Instant>,
    order_us: u64,
    assign: Timing,
    route: Timing,
    frames: Timing,
}

struct Session {
    file: BufWriter<File>,
    mode: &'static str,
    sequence: u64,
    active: Option<Sample>,
}

fn us(d: Duration) -> u64 {
    d.as_micros().min(u128::from(u64::MAX)) as u64
}

fn session() -> Option<&'static Mutex<Session>> {
    SESSION.get_or_init(|| {
        let path = env::var_os("OT_PF_PERF_LOG").filter(|p| !p.is_empty())?;
        let file = File::create(path).ok()?;
        let mut file = BufWriter::with_capacity(4096, file);
        writeln!(
            file,
            "event,mode,order,units,elapsed_ms,order_us,assign_count,assign_sum_us,assign_max_us,route_count,route_sum_us,route_max_us,frame_count,frame_avg_us,frame_max_us,frame_over_33,frame_over_50,frame_coverage_ms"
        ).ok()?;
        file.flush().ok()?;
        let mode = if env::var("OT_PF_MOD").as_deref() == Ok("1") { "ON" } else { "OFF" };
        Some(Mutex::new(Session { file, mode, sequence: 0, active: None }))
    }).as_ref()
}

impl Session {
    fn row(&mut self, event: &'static str, now: Instant) {
        let Some(s) = &mut self.active else { return };
        let _ = writeln!(
            self.file,
            "{event},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
            self.mode, s.id, s.units,
            now.saturating_duration_since(s.start).min(WINDOW).as_millis(),
            s.order_us, s.assign.count, s.assign.sum, s.assign.max,
            s.route.count, s.route.sum, s.route.max,
            s.frames.count, s.frames.avg(), s.frames.max,
            s.frames.over_33, s.frames.over_50, s.frames.sum / 1_000,
        );
        let _ = self.file.flush();
        s.last_row = now;
    }

    fn sample_if_due(&mut self, now: Instant) {
        let Some(s) = &self.active else { return };
        let age = now.saturating_duration_since(s.start);
        if age >= WINDOW {
            self.row("END", now);
            self.active = None;
        } else if now.saturating_duration_since(s.last_row) >= SNAPSHOT {
            self.row("SAMPLE", now);
        }
    }
}

#[derive(Clone, Copy)]
enum Scope { Order, Assign, Route }

#[must_use]
pub(crate) struct Guard(Option<(u64, Instant, Scope)>);

pub(crate) fn order(units: usize) -> Guard {
    let Some(lock) = session() else { return Guard(None) };
    let Ok(mut state) = lock.lock() else { return Guard(None) };
    state.row("END", Instant::now());
    state.sequence += 1;
    let id = state.sequence;
    let now = Instant::now();
    state.active = Some(Sample {
        id, units, start: now, last_row: now, prior_frame: None, order_us: 0,
        assign: Timing::default(), route: Timing::default(), frames: Timing::default(),
    });
    Guard(Some((id, now, Scope::Order)))
}

fn measure(scope: Scope) -> Guard {
    let Some(lock) = session() else { return Guard(None) };
    let Ok(state) = lock.lock() else { return Guard(None) };
    let Some(s) = &state.active else { return Guard(None) };
    let now = Instant::now();
    if now.saturating_duration_since(s.start) >= WINDOW { return Guard(None) }
    Guard(Some((s.id, now, scope)))
}

pub(crate) fn assign() -> Guard { measure(Scope::Assign) }
pub(crate) fn route() -> Guard { measure(Scope::Route) }

impl Drop for Guard {
    fn drop(&mut self) {
        let Some((id, start, scope)) = self.0 else { return };
        let now = Instant::now();
        let Some(lock) = session() else { return };
        let Ok(mut state) = lock.lock() else { return };
        let Some(active) = &mut state.active else { return };
        if active.id != id { return }
        let elapsed = us(now.saturating_duration_since(start));
        match scope {
            Scope::Order => {
                active.order_us = elapsed;
                state.row("ORDER", now);
            }
            Scope::Assign => active.assign.push(elapsed),
            Scope::Route => {
                active.route.push(elapsed);
                state.sample_if_due(now);
            }
        }
    }
}

/// Call once per outer rendered mission update, never for fixed simulation ticks.
pub(crate) fn frame() {
    let Some(lock) = session() else { return };
    let Ok(mut state) = lock.lock() else { return };
    let Some(active) = &mut state.active else { return };
    let now = Instant::now();
    if now.saturating_duration_since(active.start) < WINDOW {
        if let Some(prior) = active.prior_frame.replace(now) {
            active.frames.push(us(now.saturating_duration_since(prior)));
        }
    }
    state.sample_if_due(now);
}

/// Optional final snapshot at shutdown; periodic rows survive a forced exit.
pub(crate) fn flush() {
    let Some(lock) = session() else { return };
    if let Ok(mut state) = lock.lock() {
        state.row("END", Instant::now());
        state.active = None;
    }
}

//! Test-only trace of committed game actions and card coverage.
//!
//! `DTCG_TRACE` receives tab-separated test, sequence, kind, source and payload
//! records. Run buffers discard unfinished drafts and hypothetical answers.
//! Registry, effect-box and modifier records identify the measured population.

use std::cell::{Cell, RefCell};
use std::fmt::Debug;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

static SINK: OnceLock<Option<PathBuf>> = OnceLock::new();

thread_local! {
    static SEQ: Cell<u64> = const { Cell::new(0) };
    /// C-01: the per-run buffer. `Some` exactly while an `Engine::advance` run is on this
    /// thread's stack; `None` = no run in flight, records land immediately. Thread-local like
    /// `SEQ`: libtest runs each test on its own named thread, so runs never share a buffer.
    static RUN_BUF: RefCell<Option<Vec<String>>> = const { RefCell::new(None) };
    /// C-00: suppression depth. Non-zero silences the module — records vanish, run hooks
    /// no-op — so a probe's replay leaves no mark. A depth, not a flag, so scopes nest.
    static SUPPRESS: Cell<u32> = const { Cell::new(0) };
    /// This module's own test instrument: when set, lines that would land in the file sink
    /// land here instead. The `DTCG_TRACE` sink is a process-wide `OnceLock` a unit test
    /// cannot safely repoint; it repoints the LANDING site for its own thread instead.
    static CAPTURE: RefCell<Option<Vec<String>>> = const { RefCell::new(None) };
}

fn sink() -> Option<&'static Path> {
    SINK.get_or_init(|| std::env::var_os("DTCG_TRACE").map(PathBuf::from))
        .as_deref()
}

fn suppressed() -> bool {
    SUPPRESS.with(|c| c.get() > 0)
}

fn capture_active() -> bool {
    CAPTURE.with(|c| c.try_borrow().map(|s| s.is_some()).unwrap_or(false))
}

/// Whether any sink exists at all — the cheap "don't even format" check. In a normal untraced
/// run this is one atomic load, one thread-local flag read, and a return.
fn listening() -> bool {
    sink().is_some() || capture_active()
}

/// Whether anything is listening. For callers that must do extra WORK to attribute a record (walk
/// a board, snapshot a def before it moves) — `record` alone only saves them the formatting.
/// `false` while [`suppress`]ed: a probe must not pay for attributing records that vanish.
pub(crate) fn enabled() -> bool {
    listening() && !suppressed()
}

/// C-00: silence the trace for the current scope (RAII). Everything on this thread — `record`,
/// `record_field`, the run hooks — is a no-op until the guard drops.
pub(crate) fn suppress() -> Quiet {
    SUPPRESS.with(|c| c.set(c.get().saturating_add(1)));
    Quiet(())
}

/// The [`suppress`] scope guard. Holds no data; its drop is the un-suppress.
pub(crate) struct Quiet(());

impl Drop for Quiet {
    fn drop(&mut self) {
        SUPPRESS.with(|c| c.set(c.get().saturating_sub(1)));
    }
}

/// C-01: open a fresh run buffer. Called on entry to `Engine::advance`; whatever an earlier
/// paused run left unflushed is discarded here (that run's draft was thrown away, and the next
/// resume replays — and re-records — the whole action from scratch).
pub(crate) fn run_begin() {
    if !enabled() {
        return;
    }
    RUN_BUF.with(|b| {
        if let Ok(mut slot) = b.try_borrow_mut() {
            *slot = Some(Vec::new());
        }
    });
}

/// C-01: the run reached a commit — DRAIN the buffer to the sink. Drain, not close: one external
/// input can commit twice (a turn-ending action then its chained `OpenTurn`), and the second
/// commit must flush only its own increment. No-op when no run is open or while suppressed (a
/// probe's commit must stay silent).
pub(crate) fn run_commit() {
    if !enabled() {
        return;
    }
    let drained = RUN_BUF.with(|b| {
        b.try_borrow_mut()
            .ok()
            .and_then(|mut slot| slot.as_mut().map(std::mem::take))
    });
    if let Some(lines) = drained {
        land(&lines);
    }
}

/// C-01: the run paused — its draft is dropped, and every record the draft made goes with it.
/// Closes the buffer so records between runs land immediately again.
pub(crate) fn run_abandon() {
    if suppressed() {
        return;
    }
    RUN_BUF.with(|b| {
        if let Ok(mut slot) = b.try_borrow_mut() {
            *slot = None;
        }
    });
}

/// C-01: the run ended at `Idle` — flush any remainder (structurally empty today: the last thing
/// a completing run does is commit, which drained) and close the buffer. Flush rather than drop:
/// a future post-commit record would belong to the state that DID commit, and a close that ate
/// it would be this module's own "discarded silently" bug.
pub(crate) fn run_end() {
    if suppressed() {
        return;
    }
    let closed = RUN_BUF.with(|b| b.try_borrow_mut().ok().and_then(|mut slot| slot.take()));
    if let Some(lines) = closed {
        land(&lines);
    }
}

/// Park `line` in the run buffer if one is open; `false` = no run in flight, the caller lands it
/// directly. The `Err` arm is structurally unreachable (no `RUN_BUF` borrow in this module spans
/// a call back into `record`) and falls back to `false` — the failure direction that could only
/// ever land a line early, never eat one.
fn buffered(line: &str) -> bool {
    RUN_BUF.with(|b| match b.try_borrow_mut() {
        Ok(mut slot) => match slot.as_mut() {
            Some(buf) => {
                buf.push(line.to_string());
                true
            }
            None => false,
        },
        Err(_) => false,
    })
}

/// The single landing site — every line DONE being withheld goes through here, from the no-run
/// direct path and `run_commit`'s drain alike.
fn land(lines: &[String]) {
    if lines.is_empty() {
        return;
    }
    let redirected = CAPTURE.with(|c| match c.try_borrow_mut() {
        Ok(mut slot) => match slot.as_mut() {
            Some(cap) => {
                cap.extend(lines.iter().cloned());
                true
            }
            None => false,
        },
        Err(_) => false,
    });
    if redirected {
        return;
    }
    let Some(path) = sink() else {
        return;
    };
    // One `write_all` per landing to an O_APPEND handle: short appends from the test threads do
    // not interleave mid-line, and there is no buffer left to lose when the process exits.
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let _ = f.write_all(lines.concat().as_bytes());
    }
}

/// Record one line. `payload` is taken as `&dyn Debug` so that a disabled trace never pays for
/// formatting the (large) `Decision` it was handed. `src` is the card whose effect produced this
/// record, `None` for an engine/rule one. Inside a run the record is provisional (see module
/// docs); outside one it lands immediately.
pub(crate) fn record(kind: &str, src: Option<&str>, payload: &dyn Debug) {
    if !listening() {
        return;
    }
    // C-00: a suppressed record vanishes before it even takes a sequence number.
    if suppressed() {
        return;
    }
    let seq = SEQ.with(|c| {
        let n = c.get();
        c.set(n + 1);
        n
    });
    let thread = std::thread::current().name().unwrap_or("?").to_string();
    let line = format!(
        "{thread}\t{seq:06}\t{kind}\t{}\t{payload:?}\n",
        src.unwrap_or("-")
    );
    // C-01: parked in the run buffer for `run_commit`/`run_abandon` to settle.
    if buffered(&line) {
        return;
    }
    land(&[line]);
}

/// a `CardDef` FIELD predicate — the fourth path by which a card's printed text reaches
/// the board, and the only one the records above cannot see. `effects[].run` produces ops, a
/// replacement produces a `Prevent`; these fields are read by the engine directly and never pass
/// through an `Effect` at all, so a card whose whole text is one of them leaves no trace otherwise.
///
/// Its own trace kind, because the coverage question is per-DIMENSION: a card with both a handler
/// and a field must not have the handler's records vouch for the field.
///
/// Called only where the field CHANGED the outcome — memory actually paid, a digivolution actually
/// completed on that line, a lock that actually bit. Recording at the point of EVALUATION would be
/// worthless: `legal_actions` prices every hand card and walks every digivolution line each time it
/// runs, so a card would earn coverage by sitting in a hand.
pub(crate) fn record_field(field: &str, card: &str) {
    record("FLD", Some(card), &field);
}

/// `card`'s `CardDef::persistent[index]` contributed — the `PersistentScan` fold appended at
/// least one modifier sourced from it (see the module docs' MOD section for what that does and
/// does not prove). Buffer-ONLY, the one behavioural difference from [`record`]: with no run
/// open the fold was `legal_actions`/`player_view` idling on the committed game, and a record
/// landed from there would be coverage no action ever consulted — so it vanishes instead of
/// landing directly. Sink check first: this sits on the hottest read path in the engine, and an
/// untraced run must pay one atomic load and a return.
pub(crate) fn record_mod(card: &str, index: usize) {
    if !listening() {
        return;
    }
    if suppressed() {
        return;
    }
    // The no-run no-op, checked before a sequence number is spent or a line formatted.
    let open = RUN_BUF.with(|b| b.try_borrow().map(|slot| slot.is_some()).unwrap_or(false));
    if !open {
        return;
    }
    let seq = SEQ.with(|c| {
        let n = c.get();
        c.set(n + 1);
        n
    });
    let thread = std::thread::current().name().unwrap_or("?").to_string();
    let line = format!("{thread}\t{seq:06}\tMOD\t{card}#p{index}\t\"persistent\"\n");
    let _ = buffered(&line);
}

/// Route this THREAD's landed lines into an in-memory capture instead of the file sink (RAII;
/// restored on drop). For the acceptance tests of the buffering itself: they must observe what
/// actually LANDED — a buffer-only assertion would stay green under the very mutation
/// ("append immediately") these tests exist to catch.
pub(crate) fn capture() -> Capture {
    CAPTURE.with(|c| {
        if let Ok(mut slot) = c.try_borrow_mut() {
            *slot = Some(Vec::new());
        }
    });
    Capture(())
}

/// The [`capture`] scope guard; [`Capture::lines`] reads what has landed so far.
pub(crate) struct Capture(());

impl Capture {
    pub(crate) fn lines(&self) -> Vec<String> {
        CAPTURE.with(|c| {
            c.try_borrow()
                .ok()
                .and_then(|slot| slot.clone())
                .unwrap_or_default()
        })
    }
}

impl Drop for Capture {
    fn drop(&mut self) {
        CAPTURE.with(|c| {
            if let Ok(mut slot) = c.try_borrow_mut() {
                *slot = None;
            }
        });
    }
}

#[cfg(test)]
mod tests {
    //! The buffer/suppression state machine in isolation — thread-local state, so each test's
    //! libtest thread is its own world. The engine-level acceptance tests (a paused `Engine`
    //! run landing nothing; a probe staying silent) live in `sim/committed_effect_coverage_tests.rs`, where a
    //! real `Engine` drives these hooks.

    use super::*;

    #[test]
    fn outside_a_run_records_land_immediately() {
        let cap = capture();
        record("OP", Some("TST-01#0"), &"x");
        assert_eq!(
            cap.lines().len(),
            1,
            "no run open: the record must not wait"
        );
        assert!(cap.lines()[0].contains("TST-01#0"));
    }

    #[test]
    fn a_run_lands_only_on_commit_and_in_order() {
        let cap = capture();
        run_begin();
        record("OP", Some("TST-02#0"), &"a");
        record("OP", Some("TST-02#1"), &"b");
        assert!(
            cap.lines().is_empty(),
            "buffered records must not land early"
        );
        run_commit();
        let lines = cap.lines();
        assert_eq!(lines.len(), 2);
        // Same order they were recorded in — the two-run diff depends on it.
        assert!(lines[0].contains("TST-02#0") && lines[1].contains("TST-02#1"));
        // Drain semantics: a second commit in the same run flushes only its increment.
        record("OP", Some("TST-02#2"), &"c");
        run_commit();
        assert_eq!(cap.lines().len(), 3);
        run_end();
        assert_eq!(
            cap.lines().len(),
            3,
            "run_end after a drain has nothing left to add"
        );
    }

    #[test]
    fn an_abandoned_run_lands_nothing() {
        let cap = capture();
        run_begin();
        record("OP", Some("TST-03#0"), &"a");
        run_abandon();
        assert!(
            cap.lines().is_empty(),
            "a paused run's records die with its draft"
        );
        // The buffer is closed, not merely emptied: later records land immediately again.
        record("OP", Some("TST-03#1"), &"b");
        assert_eq!(cap.lines().len(), 1);
    }

    #[test]
    fn record_mod_is_buffer_only() {
        let cap = capture();
        // No run open: unlike `record`, a MOD vanishes instead of landing directly — an idle
        // `legal_actions`/`player_view` read must not buy coverage.
        record_mod("TSTM-1", 0);
        assert!(
            cap.lines().is_empty(),
            "a MOD outside a run must vanish, not land"
        );
        run_begin();
        record_mod("TSTM-2", 0);
        assert!(cap.lines().is_empty(), "buffered, not landed early");
        run_commit();
        run_end();
        let lines = cap.lines();
        assert_eq!(lines.len(), 1);
        assert!(lines[0].contains("\tMOD\tTSTM-2#p0\t"));
    }

    #[test]
    fn record_mod_dies_with_an_abandoned_run() {
        let cap = capture();
        run_begin();
        record_mod("TSTM-3", 0);
        run_abandon();
        assert!(
            cap.lines().is_empty(),
            "a paused run's MOD records die with its draft"
        );
    }

    #[test]
    fn record_mod_respects_suppression() {
        let cap = capture();
        run_begin();
        {
            let _quiet = suppress();
            record_mod("TSTM-4", 0);
        }
        run_commit();
        run_end();
        assert!(
            cap.lines().is_empty(),
            "a probe's fold must leave no MOD record"
        );
    }

    #[test]
    fn suppressed_records_never_land() {
        let cap = capture();
        {
            let _quiet = suppress();
            record("OP", Some("TST-04#0"), &"probe");
            // Even a commit inside the suppressed scope stays silent.
            run_begin();
            record("OP", Some("TST-04#1"), &"probe");
            run_commit();
            run_end();
        }
        assert!(
            cap.lines().is_empty(),
            "suppressed records must vanish entirely"
        );
        record("OP", Some("TST-04#2"), &"after");
        assert_eq!(cap.lines().len(), 1, "suppression ends with its scope");
    }
}

//! The calling convention compiled typelisp code uses: how a `Value` is
//! spelled as a machine word, which `Heap` a shim operates on, and how a
//! shim fails.
//!
//! # Why this is its own crate
//!
//! Everything here used to live in `typelisp-rt`, which was fine while
//! `typelisp-rt` was the only crate defining `rt_*` shims. It no longer is:
//! `typelisp-print` defines the printer's shims, and it defines them *itself*
//! rather than letting `typelisp-rt` wrap them, because a wrapper in
//! `typelisp-rt` would be linked into every program and would drag the whole
//! directive engine in behind it (see that crate's doc comment).
//!
//! Those shims need exactly what is in this file — `encode`, `active_heap`,
//! `fatal` — and `typelisp-rt` already depends on `typelisp-print`, so they
//! cannot come from there. Hence a crate below both.
//!
//! Nothing here is re-implemented on either side. In particular
//! [`ACTIVE_HEAP`](set_active_heap) must be *one* thread-local: two copies
//! would mean a printer shim looking for a heap the interpreter registered in
//! the other one.

#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

pub mod dribble;
pub mod interrupt;

// The ABI version: which `docs/dev/api_version/history/api_<VERSION>.md`
// describes everything compiled code assumes about the archive it links.
// Written `MAJOR, MINOR, PATCH`: MAJOR.MINOR is the typelisp version's, and
// PATCH counts the descriptions written under it. Literals in a macro rather
// than a `const`, because the symbol name below is built from them and
// `concat!` takes literals only. `scripts/regen-abi-version.sh` is what
// rewrites them, and only when that description changed or the typelisp
// version's MAJOR.MINOR did.
macro_rules! with_abi_version { ($then:ident) => { $then!(0, 3, 97) }; }

macro_rules! dotted { ($major:literal, $minor:literal, $patch:literal) => { concat!($major, ".", $minor, ".", $patch) }; }

macro_rules! marker_symbol {
    ($major:literal, $minor:literal, $patch:literal) => {
        concat!("typelisp_abi_v", $major, "_", $minor, "_", $patch)
    };
}

/// See the comment on `with_abi_version!` above. `MAJOR.MINOR.PATCH`.
pub const ABI_VERSION: &str = with_abi_version!(dotted);

/// The symbol an archive of ABI version [`ABI_VERSION`] defines, and every
/// AOT executable refers to (`compile::aot::build_main_wrapper`).
///
/// A reference rather than a value read and compared at startup: linking an
/// archive of another version fails with this name undefined, before there is
/// an executable to run, and there is no path to the program that skips it.
pub const ABI_SYMBOL: &str = with_abi_version!(marker_symbol);

#[export_name = with_abi_version!(marker_symbol)]
pub static ABI_MARKER: u8 = 0;

use core::cell::{Cell, RefCell};

use typelisp_mem::prelude::*;

use typelisp_mem::Heap;


// The `Heap` every other `rt_*` function in this crate (from Stage 3
// onward) implicitly operates on — see the module doc comment's framing of
// this as CL/Scheme-style "the heap is one implicit, process-wide thing",
// not something compiled code ever holds or passes a handle to itself.
//
// `thread_local!`, not a plain `static`: `cargo test` runs many tests
// concurrently on different OS threads within *one process*, and each test
// that exercises `compile`/`compile-file` owns its own independent `Heap`.
// A single global pointer would let two tests' compiled code race on each
// other's heap. Each real OS thread only ever drives one `Interp`/`Heap`
// at a time (compiling and running compiled code is synchronous, never
// handed off mid-call to another thread), so a thread-local slot gives the
// same "implicit, no handle passed around" ergonomics with no cross-test
// hazard. A single-threaded AOT-compiled executable (its own OS process)
// just has the one thread's slot — behaves identically to a plain global
// there.
typelisp_mem::thread_local! {
    static THREAD: ThreadState = const {
        ThreadState { heap: Cell::new(core::ptr::null_mut()), call: RefCell::new(call_state::State::new()) }
    };
}

/// Everything compiled code reaches implicitly on this thread: the active
/// heap, and what crosses the coroutine ABI ([`call_state`]). One
/// thread-local for both, so the paths every call takes reach them in one
/// access (see `call_state`'s doc).
struct ThreadState {
    heap: Cell<*mut Heap>,
    call: RefCell<call_state::State>,
}

/// Registers `heap` as this thread's active `Heap` for any `rt_*` call that
/// follows. The JIT path (`typelisp::eval::Interp::eval`'s compiled-call
/// dispatch) calls this with its own `heap: &mut Heap` immediately before
/// every call into compiled code — cheap enough (one pointer store) to just
/// always do, rather than trying to detect whether the callee might
/// transitively touch the heap. The AOT path has no Rust caller to do this
/// for it, so [`rt_heap_init`] does the equivalent at process startup
/// instead (see its doc comment).
///
/// `pub`, not `pub(crate)`: the `typelisp` crate is a different crate from
/// this one and has to call this directly — there is no "visible to one
/// specific dependent crate" visibility in Rust narrower than plain `pub`.
///
/// The registration ends by itself when that `Heap` is dropped
/// ([`forget_dropped_heap`]), so it never outlives what it points at.
pub fn set_active_heap(heap: *mut Heap) {
    typelisp_mem::heap::on_view_dropped(forget_dropped_heap);
    THREAD.with(|t| t.heap.set(heap));
}

/// What a `Heap` being dropped tells this crate: if it is the one this
/// thread has registered, the registration ends with it.
///
/// `try_with`, because a `Heap` can be dropped while this thread's
/// thread-locals are being destroyed — there is then nothing left to clear.
fn forget_dropped_heap(heap: *const Heap) {
    let _ = THREAD.try_with(|t| {
        if t.heap.get() as *const Heap == heap {
            t.heap.set(core::ptr::null_mut());
        }
    });
}

/// Whether this thread has an active `Heap` registered — asked by the one
/// entry point that can be reached from a thread typelisp never ran on (a C
/// callback), where [`active_heap`] would dereference nothing.
///
/// `false` too once this thread's thread-locals have been destroyed: C can
/// call back while the process exits (a function given to `atexit`), after
/// they are gone.
pub fn heap_registered() -> bool {
    THREAD.try_with(|t| !t.heap.get().is_null()).unwrap_or(false)
}

/// Dereferences the current thread's active `Heap`.
///
/// # Safety
///
/// Some prior call on this thread — [`set_active_heap`] (JIT) or
/// [`rt_heap_init`] (AOT) — must have registered a still-valid `Heap`
/// pointer, and no other reference to that same `Heap` may be live (this
/// produces an exclusive `&mut`). Every `rt_*` function below calls this
/// exactly once per invocation and lets the borrow end with the call, so
/// two `rt_*` calls never alias each other's borrow.
pub unsafe fn active_heap() -> &'static mut Heap {
    let ptr = THREAD.with(|t| t.heap.get());
    debug_assert!(!ptr.is_null(), "rt_* function called with no active Heap registered on this thread");
    &mut *ptr
}

/// Prints `msg` to stderr and aborts the process — how an `rt_*` function
/// fails when the *runtime itself* has been violated.
///
/// **Runtime corruption only.** Everything that reaches here is a contract
/// violation by `compiler.rs` or by whoever built the call: a wrong argument
/// count, an argument carrying the wrong tag, a root-stack invariant broken.
/// None of it is expressible as a typelisp-level error, because a program
/// that reaches one is no longer the program the checker approved — the same
/// division of labor SBCL draws between `lose()` (the runtime is broken) and
/// signalling a condition (the *program* did something the language defines
/// an error for).
///
/// A language-level failure — a zero divisor, an index past the end of a
/// vector or string, a non-positive `random` bound, an explicit
/// `(panic ...)` — is the other kind, and goes to [`raise`] instead, which
/// unwinds and is catchable. Those callers moved off this function on
/// 2026-08-17; what is left here is the ~190 sites that genuinely mean the
/// runtime is broken.
pub fn fatal(msg: &str) -> ! {
    typelisp_mem::host::eprintln(format_args!("typelisp runtime error: {}", msg));
    typelisp_mem::host::abort();
}

/// The payload a compiled `(panic ...)` unwinds with, so the interpreter can
/// tell *its* panic apart from a genuine Rust bug that happens to cross the
/// same boundary.
///
/// A plain `String` payload would be ambiguous — any `panic!("...")` inside
/// the runtime produces one — and swallowing a real bug as if it were a
/// typelisp-level `panic` would turn a crash into a silently wrong
/// `EvalError`. Catchers downcast to this type and re-raise anything else.
#[derive(Debug)]
pub struct CompiledPanic {
    /// The message the `(panic ...)` form was given, without the `"panic: "`
    /// prefix `EvalError::Panic`'s `Display` adds.
    pub message: String,
}

/// The payload marking an unwind that carries an *interpreted* callee's
/// error, raised when compiled code called into the interpreter and got an
/// error back (a compiled `apply` or `:dyn` call reaching its interpreter
/// hooks).
///
/// **Carries nothing.** The error is a `typelisp::EvalError`, which is
/// not nameable from this crate (it depends on `typelisp-mem` alone). So the
/// `typelisp` crate parks the error in a thread-local and this type only says
/// *which* thread-local to look in: the error never leaves the thread that
/// raised it, which is the interpreter's.
#[derive(Debug)]
pub struct InterpretedUnwind;

/// The payload marking an unwind raised by a compiled `(throw 'tag value)`.
///
/// Carries nothing, for the same reason [`InterpretedUnwind`] does not: the
/// tag and the thrown value wait in [`take_throw`]'s slot on this thread while
/// the unwind travels. Unlike an interpreted error, though, the reason is not
/// that they are unnameable here — a `String` and a `Value` both are — but
/// that the *value* needs a GC root for the whole flight
/// (`Heap::set_in_flight_throw`), and a panic payload is invisible to the
/// collector. Keeping both halves in one place keeps them from disagreeing.
#[derive(Debug)]
pub struct CompiledThrow;

typelisp_mem::thread_local! {
    /// The unwind raised on this thread that no driver or boundary has taken
    /// yet — see [`raise`].
    static RAISED: core::cell::RefCell<Option<Box<dyn core::any::Any + Send>>> = const { core::cell::RefCell::new(None) };
}

/// Proof that an unwind has been raised on this thread and is waiting to be
/// taken ([`take_raised`]). What a function that can raise returns, so the
/// fact travels in its type up to the shim boundary: a shim that receives
/// one returns at once, and the compiled code that called it sees the raise
/// (`rt_unwinding`) and leaves its activation with `STATUS_UNWIND`.
#[must_use = "a raised unwind must be returned to the caller, not dropped"]
#[derive(Debug)]
pub struct Raised(());

impl Raised {
    /// What a shim returns once it has raised. No compiled code reads it:
    /// the caller checks for the raise before it uses the value.
    pub fn into_word(self) -> Word {
        0
    }

    /// [`into_word`](Self::into_word) for a shim whose result is not a word.
    pub fn into_zero<T: Default>(self) -> T {
        T::default()
    }
}

/// Raises `msg` as a recoverable typelisp-level failure — the counterpart of
/// [`fatal`] for everything the *language* defines an error for rather than
/// the runtime.
///
/// Raising does not leave the function: it parks a [`CompiledPanic`] and
/// returns. The caller returns the [`Raised`] it gets, and so on up to the
/// shim, which returns to compiled code; that code checks, and the driver
/// takes the parked payload and carries it to the `catch`/`unwind-protect`
/// region that should see it. The boundary that entered compiled code turns
/// it back into the `EvalError::Panic` the interpreted path produces for the
/// same form.
pub fn raise(msg: String) -> Raised {
    raise_payload(Box::new(CompiledPanic { message: msg }))
}

/// [`raise`] for an exit whose payload is already made: a [`CompiledThrow`]
/// or [`InterpretedUnwind`] (whose halves the caller parked first), or one a
/// driver carried out and hands on unchanged.
///
/// An unwind raised while another waits replaces it — a cleanup that fails
/// while an exit travels wins, as CLHS says.
pub fn raise_payload(payload: Box<dyn core::any::Any + Send>) -> Raised {
    RAISED.with(|r| *r.borrow_mut() = Some(payload));
    Raised(())
}

/// What crosses between compiled code and its driver on this thread — the
/// [`call_state`] and an unwind not yet taken — set aside by
/// [`set_aside_crossing`].
pub struct Crossing {
    call: call_state::State,
    raised: Option<Box<dyn core::any::Any + Send>>,
}

/// Takes what crosses between compiled code and its driver on this thread,
/// leaving nothing in flight, for code that runs between two instructions of
/// the program — an interrupt handler — to cross on its own. The program may
/// have been stopped after it published a call and before its driver took
/// it. [`restore_crossing`] puts it back.
pub fn set_aside_crossing() -> Crossing {
    let call = THREAD.with(|t| core::mem::replace(&mut *t.call.borrow_mut(), call_state::State::new()));
    let raised = RAISED.with(|r| r.borrow_mut().take());
    Crossing { call, raised }
}

/// Puts back what [`set_aside_crossing`] took.
pub fn restore_crossing(saved: Crossing) {
    THREAD.with(|t| *t.call.borrow_mut() = saved.call);
    RAISED.with(|r| *r.borrow_mut() = saved.raised);
}

/// Whether an unwind is waiting on this thread. Does not take it: the code
/// that asks only decides to leave, and the driver it returns to takes it.
pub fn is_raised() -> bool {
    RAISED.with(|r| r.borrow().is_some())
}

/// `Err` when an unwind is waiting on this thread: what Rust code asks after
/// calling something that may have raised and answered with a plain word —
/// compiled code, or a hook into the interpreter.
pub fn raised() -> Result<(), Raised> {
    if is_raised() {
        Err(Raised(()))
    } else {
        Ok(())
    }
}

/// Takes the unwind waiting on this thread — what a driver does when an
/// activation returns, and a boundary when the compiled code it called does.
pub fn take_raised() -> Option<Box<dyn core::any::Any + Send>> {
    RAISED.with(|r| r.borrow_mut().take())
}

/// Raises the exit of an interpreted callee: compiled code called into the
/// interpreter, and the interpreter failed. The caller must have parked the
/// error where its catcher will look for it *before* calling this; see
/// [`InterpretedUnwind`] for why it does not travel in the payload.
pub fn unwind_interpreted_error() -> Raised {
    raise_payload(Box::new(InterpretedUnwind))
}

// ---- the driver protocol (Phase C2) -------------------------------------
//
// A compiled function under the coroutine ABI is `i64 f(i64 frame)`, and what
// it returns is not its value but a **status word** saying why it stopped.
// Its value, when it has one, is in the frame. The argument is `0` on first
// entry and, on every later one, the address of the frame's words — which is
// what names a frame — so a resuming body loads where to resume
// ([`FRAME_PC_SLOT`]) without calling anything.
//
// The status is what makes suspension possible at all. Under the old ABI a
// function could only stop by returning, so "stop here and come back later"
// had nowhere to be said — the machine stack held the rest of the work and
// nothing could put it down. A frame plus a status word is exactly the pair
// that can: the frame is the work, the status is why it paused.
//
// The value rides in **frame slot 0**, reserved by the prologue and never
// handed out to a local. It carries the returned value on `RETURN`, and on
// resumption it carries the value the call produced — the same slot, because
// from the resuming function's side those are the same thing: the answer it
// was waiting for.

/// The function is finished; its value is in frame slot 0.
pub const STATUS_RETURN: Word = 0;
/// The function wants to call another; the driver runs the callee and
/// resumes this frame with the result in slot 0.
pub const STATUS_CALL: Word = 1;
/// The function is suspending (a task yielded, slept, or blocked). The
/// scheduler decides when its frame runs again.
pub const STATUS_SUSPEND: Word = 2;
/// The function is unwinding — a `throw`, a `panic`, or a non-local exit
/// that leaves this frame. Phase C4 gives this a payload; until then no
/// compiled function produces it.
pub const STATUS_UNWIND: Word = 3;

/// A compiled body under the original ABI: `i64 f(const i64 *args, u32 argc)`,
/// running to completion and returning its value.
pub const BODY_ABI_CLASSIC: u8 = 0;
/// A body under [`BODY_ABI_CLASSIC`], whatever its typelisp-level arity: the
/// arguments as one array.
///
/// `extern "C-unwind"`, not `extern "C"`: `rt_panic` unwinds, and an
/// `extern "C"` pointer would promise Rust that the callee cannot — a promise
/// broken the moment a `(panic ...)` fires.
pub type ClassicFn = unsafe extern "C-unwind" fn(*const Word, u32) -> Word;
/// A closure body under [`BODY_ABI_CLASSIC`]: arguments and captures as two
/// arrays.
pub type ClassicClosureFn = unsafe extern "C-unwind" fn(*const Word, u32, *const Word, u32) -> Word;
/// A compiled body under the coroutine ABI: `i64 f(i64 frame)`, returning a
/// status word.
pub const BODY_ABI_COROUTINE: u8 = 1;

/// The frame slot the driver protocol reserves for the value in flight —
/// a function's result, and the result of a call it is waiting on: as many
/// words as the widest value takes (`typelisp_mem::VALUE_WORDS`). The
/// island's slot allocator hands out [`FRAME_RESERVED_SLOTS`] upward.
pub const FRAME_VALUE_SLOT: usize = 0;

/// The frame slot that says where an unwind reaching this frame resumes: the
/// `pc` of the enclosing `catch`/`unwind-protect` region's dispatch block, or
/// `0` for "this frame catches nothing".
///
/// The driver reads it on [`STATUS_UNWIND`] to decide whether to re-enter the
/// frame or pop it. A *slot* rather than a static table keyed by the call's
/// `pc`, because the answer is not a fact about the call — it is a fact about
/// the region the call is written in, and the island already knows which that
/// is at every point it emits. Written on entering and leaving a region, and
/// on entering any block that leaves one (a loop's exit, a named block's
/// exit, a cleanup copy), which is the whole discipline: a frame with no
/// region never touches it, and `rt_frame_open` zero-fills.
///
/// Never masked: a `pc` is a raw integer, not a tagged value.
pub const FRAME_HANDLER_SLOT: usize = frame_handler_slot(typelisp_mem::VALUE_WORDS);

/// The frame slot holding where the function resumes: 0 on entry, a call
/// site's id afterwards.
///
/// A slot rather than a field the runtime keeps beside the words, so that
/// compiled code sets it with a plain store before handing control back, and
/// reads it with a plain load on resuming — no call either way. Never masked.
pub const FRAME_PC_SLOT: usize = frame_pc_slot(typelisp_mem::VALUE_WORDS);

/// How many slots at the bottom of a frame the driver protocol owns:
/// [`FRAME_VALUE_SLOT`], [`FRAME_HANDLER_SLOT`] and [`FRAME_PC_SLOT`].
///
/// **Every frame a driver drives must have at least this many**, whoever
/// built it — the island's prologue hands locals out from here upward, and a
/// hand-written entry shim has to reserve them even when it uses neither.
/// `FrameStack::unwind` reads the handler slot of every frame it walks, so a
/// frame one word short is a frame the driver cannot ask; it says so rather
/// than reading past the end.
pub const FRAME_RESERVED_SLOTS: usize = frame_reserved_slots(typelisp_mem::VALUE_WORDS);

/// [`FRAME_HANDLER_SLOT`] on a machine whose widest value takes `value_words`
/// words — what the compiler, which may be building for another machine than
/// its own, asks.
pub const fn frame_handler_slot(value_words: usize) -> usize {
    FRAME_VALUE_SLOT + value_words
}

/// [`FRAME_PC_SLOT`], as [`frame_handler_slot`].
pub const fn frame_pc_slot(value_words: usize) -> usize {
    frame_handler_slot(value_words) + 1
}

/// [`FRAME_RESERVED_SLOTS`], as [`frame_handler_slot`].
pub const fn frame_reserved_slots(value_words: usize) -> usize {
    frame_pc_slot(value_words) + 1
}

/// The state one coroutine-ABI call is in flight through.
///
/// Thread-local, for the same reason the active heap is: the ABI has exactly
/// **one** parameter — `0` on first entry, the frame's words afterwards — and
/// it must, so that entering a function and resuming it are the same call.
/// Anything else that has to cross that boundary has nowhere to ride but here.
///
/// **One thread-local, with the active heap beside it** ([`THREAD`]). On
/// macOS every access to a thread-local is a call into the dynamic linker
/// (`_tlv_get_addr`), and a compiled call used to make some twenty of them,
/// one per field touched. The paths every call takes ([`with`], and
/// [`with_heap`] for the one that also allocates) touch everything they need
/// in one access.
///
/// Each piece is live across exactly one call, between adjacent statements on
/// the two sides. Nothing may allocate in those windows: the words are raw and
/// tagged, sitting in Rust `Vec`s the collector does not trace.
pub mod call_state {
    use typelisp_mem::prelude::*;
    use typelisp_mem::{Heap, Word};

    /// How many emptied argument vectors [`State`] keeps.
    const SPARE_ARGS_LEN: usize = 8;

    /// What crosses the coroutine ABI on this thread. See the module doc.
    pub struct State {
        /// The arguments a not-yet-entered function will copy into its own
        /// frame. Handed over by the driver ([`State::enter`]), read by that
        /// function's prologue.
        ///
        /// The callee allocates its own frame, not the caller: only the callee
        /// knows how many slots it needs, and under mutual recursion the
        /// caller may be compiled before the callee exists at all.
        pending_args: Vec<Word>,
        /// The captured values a not-yet-entered closure body will copy into
        /// its own frame, alongside `pending_args`.
        ///
        /// Separate from the arguments because the callee reads the two by
        /// separate indices — a capture and a parameter are different names in
        /// different lists, and concatenating them would make every prologue
        /// know how long the other list was.
        pending_env: Vec<Word>,
        /// The frames prologues have opened on their way in, innermost last,
        /// by the address of their words. The driver cannot learn one any
        /// other way — it is made inside the callee, after the call has
        /// started.
        ///
        /// **A stack, not a slot.** The driver takes the frame only once the
        /// entering call has *returned*, and a callee can start a driver of
        /// its own before then: `rt_drive_body`, the C FFI thunk and a body
        /// the interpreter calls from a Rust frame all run a nested
        /// `FrameStack` on the machine stack. Every one of those publishes and
        /// takes in balanced pairs within the outer callee's own activation,
        /// so LIFO hands each driver back exactly the frame its own entry
        /// made. A single slot let the innermost driver consume the
        /// outermost's, which surfaced as "a coroutine function did not
        /// publish its frame on entry" — blamed on the callee, whose prologue
        /// had in fact published.
        current_frames: Vec<Word>,
        /// What a frame is asking the driver to call, set immediately before
        /// it returns `STATUS_CALL`.
        pending_call: Option<Pending>,
        /// Emptied argument vectors of calls already made, for the next
        /// calls' ([`State::args_buffer`]) — a call that does not allocate
        /// one of its own.
        ///
        /// More than one, because a callee usually names its own first call
        /// before its entry has returned to the driver, and so before its
        /// arguments' vector has come back here.
        spare_args: Vec<Vec<Word>>,
        /// What a frame is asking to wait for, set immediately before it
        /// returns `STATUS_SUSPEND`: a `SUSPEND_*` kind and up to two payload
        /// words.
        ///
        /// The payloads are 64 bits whatever the word is: a `sleep`'s seconds
        /// are an `f64`'s bits.
        ///
        /// **Raw words, not a `Waiting`.** The scheduler's own type names a
        /// `TaskId` and an `Instant`, both of which live in the front end;
        /// this crate is below it and below `typelisp-rt` (see this module's
        /// doc comment), and a compiled body has nothing but words to hand
        /// over anyway. The front end turns them back into a `Waiting`, which
        /// is the same division `pending_call` makes between an address and a
        /// `CoroutineFn`.
        pending_suspend: Option<(Word, i64, i64)>,
        /// The arms a `select` is waiting on, when the kind is
        /// [`SUSPEND_CHAN_SELECT`]. Its own field because the number of them
        /// is the program's, and the payload has room for two words.
        pending_select: Vec<Word>,
    }

    impl State {
        pub(crate) const fn new() -> State {
            State {
                pending_args: Vec::new(),
                pending_env: Vec::new(),
                current_frames: Vec::new(),
                pending_call: None,
                spare_args: Vec::new(),
                pending_suspend: None,
                pending_select: Vec::new(),
            }
        }

        /// Hands a callee about to be entered its arguments and captures,
        /// and answers how many frames are published, for
        /// [`entered`](Self::entered). The vectors are moved in, not copied.
        pub fn enter(&mut self, args: Vec<Word>, env: Vec<Word>) -> usize {
            self.pending_args = args;
            self.pending_env = env;
            self.current_frames.len()
        }

        /// After an entry: the frame it published, if it published one above
        /// `published` ([`enter`](Self::enter)'s answer), with everything a
        /// nested entry left above that dropped — an unwind travels between
        /// a publish and its take, so such entries are owned by nobody. The
        /// argument vector, read by now, goes back for the next call.
        pub fn entered(&mut self, published: usize) -> Option<Word> {
            let frame = if self.current_frames.len() > published { self.current_frames.pop() } else { None };
            self.current_frames.truncate(published);
            if self.spare_args.len() < SPARE_ARGS_LEN {
                self.spare_args.push(core::mem::take(&mut self.pending_args));
            }
            frame
        }

        /// Publishes the frame a prologue just opened, by the address of its
        /// words, for its driver to take.
        pub fn publish_frame(&mut self, data: Word) {
            self.current_frames.push(data);
        }

        /// The `i`th pending argument, or `Err` with how many there are. A
        /// prologue reads exactly as many as it has parameters, so a miss is
        /// a broken calling convention rather than a case to paper over — the
        /// caller turns it into a fatal error rather than a zero.
        pub fn pending_arg(&self, i: usize) -> Result<Word, usize> {
            self.pending_args.get(i).copied().ok_or(self.pending_args.len())
        }

        pub fn pending_argc(&self) -> usize {
            self.pending_args.len()
        }

        pub fn pending_envc(&self) -> usize {
            self.pending_env.len()
        }

        /// The `i`th pending capture — same contract as
        /// [`pending_arg`](Self::pending_arg).
        pub fn pending_env(&self, i: usize) -> Result<Word, usize> {
            self.pending_env.get(i).copied().ok_or(self.pending_env.len())
        }

        /// An empty vector to gather a call's arguments in, reusing the last
        /// one [`entered`](Self::entered) gave back.
        pub fn args_buffer(&mut self, capacity: usize) -> Vec<Word> {
            let mut v = self.spare_args.pop().unwrap_or_default();
            v.clear();
            v.reserve(capacity);
            v
        }

        pub fn set_pending_call(&mut self, call: Pending) {
            self.pending_call = Some(call);
        }
    }

    /// Runs `f` on this thread's state, in one thread-local access.
    ///
    /// Panics if `f` reaches this thread's state again — nothing that runs
    /// inside it may.
    pub fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
        crate::THREAD.with(|t| f(&mut t.call.borrow_mut()))
    }

    /// [`with`], also handing over the active heap — for the prologue, which
    /// allocates its frame and publishes it in the same access.
    ///
    /// # Safety
    ///
    /// As for [`crate::active_heap`].
    pub unsafe fn with_heap<R>(f: impl FnOnce(&mut Heap, &mut State) -> R) -> R {
        crate::THREAD.with(|t| {
            let heap = t.heap.get();
            debug_assert!(!heap.is_null(), "rt_* function called with no active Heap registered on this thread");
            f(&mut *heap, &mut t.call.borrow_mut())
        })
    }

    /// `(yield)` — nothing to wait for; the task gives up the rest of its
    /// turn. Payload unused.
    pub const SUSPEND_YIELD: Word = 0;
    /// `(sleep secs)` — the clock. Payload: the seconds as `f64::to_bits`.
    pub const SUSPEND_SLEEP: Word = 1;
    /// `(wait t)` — another task's result. Payload: its scheduler id.
    pub const SUSPEND_WAIT: Word = 2;
    /// A loop's own safepoint (Phase C7) — nobody asked; the back edge of a
    /// compiled `loop` offered. Payload unused.
    ///
    /// **Distinct from [`SUSPEND_YIELD`] on purpose.** A driver standing on a
    /// machine frame cannot honour a real wait, and says so; but this one it
    /// can honour by resuming at once, because nothing is being waited for.
    /// Folding it into `SUSPEND_YIELD` would have made an explicit `(yield)`
    /// silently do nothing in a `print-object` method or a reader macro,
    /// which is a different promise from the one `(yield)` makes.
    pub const SUSPEND_SAFEPOINT: Word = 3;

    /// `(Chan::new cap)` — make a channel. Payload: the capacity.
    ///
    /// The five channel operations are suspensions for a reason that has
    /// nothing to do with waiting: the table of channels belongs to the
    /// **scheduler**, which lives in the front end and is created per
    /// session, and only the driver can reach it. A table in this crate or in
    /// `typelisp-rt` would outlive the `Heap` whose root stack holds the
    /// buffered values — the dangling-`ACTIVE_HEAP` bug, with values in it.
    ///
    /// So three of these six always resume at once (`new`/`len`/`cap`, and
    /// `close` unless it is a second one), exactly as
    /// [`SUSPEND_SAFEPOINT`] does. Only `send` and `recv` can really park.
    pub const SUSPEND_CHAN_NEW: Word = 4;
    /// `(len ch)` — how many values are buffered. Payload: the handle.
    pub const SUSPEND_CHAN_LEN: Word = 5;
    /// `(cap ch)` — the channel's capacity. Payload: the handle.
    pub const SUSPEND_CHAN_CAP: Word = 6;
    /// `(close ch)` — close it. Payload: the handle.
    pub const SUSPEND_CHAN_CLOSE: Word = 7;
    /// `(send ch v)` — hand a value over, waiting for room. Payloads: the
    /// handle and the value, **both tagged** (the value by the suspension
    /// site, per its own `Repr::field_kind`, because a raw word does not say
    /// what it is).
    pub const SUSPEND_CHAN_SEND: Word = 8;
    /// `(recv ch)` — take a value, waiting for one. Payloads: the handle and
    /// the `Option<T>` type form the answer is built with.
    pub const SUSPEND_CHAN_RECV: Word = 9;
    /// `(select ...)` — any one of several channel operations. The arms
    /// travel in [`take_pending_select`] rather than in the payload words:
    /// how many there are is the program's business.
    pub const SUSPEND_CHAN_SELECT: Word = 10;
    /// `(net-wait h interest)` — a socket becoming ready. Payloads: the
    /// stream handle and the interest code (`typelisp_rt::os::Interest`),
    /// **both raw** — two plain integers, like `sleep`'s bits. The front end
    /// resolves the handle to a descriptor, exactly as it does for the
    /// interpreted call.
    pub const SUSPEND_IO: Word = 11;
    /// `(net-wait-for h interest secs)` — a socket becoming ready **or** the
    /// clock running out. Payloads: `(handle << 1) | interest` and the
    /// seconds as `f64::to_bits`. Answers with a tagged `bool`.
    pub const SUSPEND_IO_FOR: Word = 12;
    /// `(task (f a b))` — start a task. Payload: a **tagged** compiled closure
    /// that makes the call and answers with the result tagged, built by the
    /// site that wrote the `task` (`core_bridge::translate_spawn_call`).
    ///
    /// A suspension rather than a call for the reason the channel operations
    /// are: the table of tasks belongs to the scheduler, and only the driver
    /// can reach it. It always resumes at once, like `SUSPEND_CHAN_NEW`, and
    /// the answer is the `Task<T>` handle.
    pub const SUSPEND_TASK: Word = 13;
    /// `(thread (f a b))` — start a task on an OS thread of its own. Payload:
    /// the same closure [`SUSPEND_TASK`] carries, built by the same site; only
    /// where the scheduler runs it differs. Resumes at once with the
    /// `Thread<T>` handle.
    pub const SUSPEND_THREAD: Word = 14;
    /// Before a call only the interpreter can answer (`eval`, `read`, ...):
    /// go on on the thread the interpreter runs on. Payload unused. Answered
    /// at once — by the interpreter's own task, and by every driver that has
    /// nowhere to move to — except in a compiled task a worker is stepping,
    /// which stops there and moves (`sched::Progress::NeedsMain`).
    pub const SUSPEND_MAIN: Word = 15;

    /// Records the arms of a `select`, as `[n, has-else, kind, chan, extra]...`
    /// with every word **tagged** — the array is a compiled frame's slots,
    /// which the collector walks, so a raw integer in one would be read as a
    /// pointer.
    pub fn set_pending_select(words: &[Word]) {
        with(|s| {
            s.pending_select.clear();
            s.pending_select.extend_from_slice(words);
        });
    }

    /// Takes them back out.
    pub fn take_pending_select() -> Vec<Word> {
        with(|s| core::mem::take(&mut s.pending_select))
    }

    /// Records what the frame about to return `STATUS_SUSPEND` is waiting for.
    pub fn set_pending_suspend(kind: Word, payload: i64) {
        with(|s| s.pending_suspend = Some((kind, payload, 0)));
    }

    /// [`set_pending_suspend`] for the kinds that need two words.
    ///
    /// Two and not a slice: the pair is what a channel operation needs (a
    /// handle and one other word), and a `Vec` here would allocate on a path
    /// that must not — the shim runs with a compiled frame's arguments in
    /// slots the collector is not looking at.
    pub fn set_pending_suspend_2(kind: Word, first: i64, second: i64) {
        with(|s| s.pending_suspend = Some((kind, first, second)));
    }

    /// Takes it back out. `None` means a frame returned `STATUS_SUSPEND`
    /// without saying what it was waiting for, which is a broken convention
    /// rather than "waiting for nothing" — the caller says so and stops.
    pub fn take_pending_suspend() -> Option<(Word, i64, i64)> {
        with(|s| s.pending_suspend.take())
    }

    /// How many entering calls have published a frame that nobody has taken
    /// yet — the depth a catcher records so it can put the stack back.
    pub fn current_frame_depth() -> usize {
        with(|s| s.current_frames.len())
    }

    /// Drops everything published above `depth`.
    ///
    /// An unwind travels *between* a prologue's publish and the driver's
    /// take, so the entries in that window are never taken: the compiled
    /// frame that raised, and every frame below it in the same driver. A
    /// catcher restores this the same way it restores the GC root stack —
    /// without it, the next [`entered`](State::entered) hands the caller a frame
    /// belonging to a call that has already left, and the value read out of
    /// it is whatever that frame happened to hold.
    pub fn truncate_current_frames(depth: usize) {
        with(|s| s.current_frames.truncate(depth));
    }

    /// What one `STATUS_CALL` is asking for.
    ///
    /// Two shapes, because compiled code knows two different amounts about
    /// its callee. A direct call knows the address — the checker resolved the
    /// name. An `apply` knows only a *value*, and what that value turns out
    /// to be (a compiled body under either ABI, or an interpreted closure)
    /// decides who runs it. **That decision belongs to the driver**: it is
    /// the only party that can push a frame onto the chain, and for an
    /// interpreted callee it is the only party that can hand the call to the
    /// continuation stack instead of running it on a machine frame.
    #[derive(Debug)]
    pub enum Pending {
        /// A statically-known compiled callee: its address, its arguments,
        /// and its captures.
        Direct { target: usize, args: Vec<Word>, env: Vec<Word> },
        /// A function *value*, tagged, with its arguments in its own
        /// declared representations.
        Apply { closure: Word, args: Vec<Word> },
        /// A `:dyn` method: the vtable the trait object dispatches through,
        /// the slot the checker picked, and the arguments with the *concrete*
        /// receiver first. What the slot holds decides who runs it, exactly
        /// as for [`Pending::Apply`] — and it can hold nothing at all, when
        /// the concrete type's method is interpreted.
        Dyn { vtable: u32, slot: u32, args: Vec<Word> },
    }

    pub fn take_pending_call() -> Option<Pending> {
        with(|s| s.pending_call.take())
    }
}

/// The tagged-`i64` representation compiled code uses for a `Value`.
///
/// **Defined in `typelisp-mem`** ([`typelisp_mem::tagged`]) and re-exported
/// here, where every caller has always named it. It moved down for the
/// compiled-CPS work: a compiled frame holds tagged *words* rather than
/// `Value`s, so the collector — which lives in `typelisp-mem`, below this
/// crate — has to be able to decode them.
pub use typelisp_mem::tagged::{decode, Word};

/// The word of `v` (`typelisp_mem::tagged::encode`). A fixed-width integer
/// the interpreter holds (`Value::Int`) can be wider than a fixnum where a
/// word is 32 bits: its word is the `int`'s it is worth, as compiled code
/// holds it in a field.
#[cfg(target_pointer_width = "64")]
pub use typelisp_mem::tagged::encode;
#[cfg(not(target_pointer_width = "64"))]
pub fn encode(v: typelisp_mem::Value) -> Word {
    match typelisp_mem::try_encode(v) {
        Ok(w) => w,
        // SAFETY: a program has a heap by the time it has a value.
        Err(n) => typelisp_mem::encode(unsafe { active_heap() }.canonical_int(i128::from(n))),
    }
}


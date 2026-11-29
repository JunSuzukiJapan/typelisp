//! The `process-*` builtins as *values*, over [`crate::process`]: one
//! implementation for the interpreter and for the compiled-code shims.
//!
//! Every one answers `Result<_, string>`: the prelude's `std::process` turns
//! a failed start into a `ProcessError` and a failure of the others, which
//! means the program used a handle it should not have, into a panic. Waiting
//! is not here: the prelude waits on a child's handle with `net-wait`, the
//! one builtin that parks a task, as it waits on a socket.

use typelisp_mem::prelude::*;
use typelisp_mem::{spec, wk, Heap, StdModule, SymRef, TypeSpec, Value};

use crate::net::Sockets;
use typelisp_rt::result_value::{ok_in, option_in, type_in, vector_in, TypeTable};
use typelisp_rt::stream::with_streams;
use typelisp_rt::stream_builtin::{int, text, ArgError};

const VECTOR_OF_INT: TypeSpec = TypeSpec::Named(StdModule::VEC, "Vector", &[spec::INT]);
const OPTION_OF_INT: TypeSpec = TypeSpec::Named(StdModule::OPTION, "Option", &[spec::INT]);

/// The runtime type each builtin's *result* carries
/// (`typelisp_rt::result_value`).
pub const RESULT_TYPES: TypeTable = &[
    (wk::F_PROCESS_SPAWN, TypeSpec::Named(StdModule::RESULT, "Result", &[VECTOR_OF_INT, spec::STRING])),
    (wk::F_PROCESS_WAIT_FINISH, TypeSpec::Named(StdModule::RESULT, "Result", &[OPTION_OF_INT, spec::STRING])),
    (wk::F_PROCESS_KILL, TypeSpec::Named(StdModule::RESULT, "Result", &[spec::UNIT, spec::STRING])),
    (wk::F_PROCESS_ID, TypeSpec::Named(StdModule::RESULT, "Result", &[spec::INT, spec::STRING])),
];

/// The type of the value *inside* the `Result`, for the builtins whose
/// payload is itself a box.
pub const INNER_TYPES: TypeTable = &[(wk::F_PROCESS_SPAWN, VECTOR_OF_INT), (wk::F_PROCESS_WAIT_FINISH, OPTION_OF_INT)];

fn result_ok(heap: &mut Heap, name: u32, v: Value) -> Value {
    ok_in(heap, RESULT_TYPES, name, v)
}

/// `Err(msg)`, the message itself being the error.
fn result_err(heap: &mut Heap, name: u32, msg: String) -> Value {
    let msg = heap.alloc_string(msg);
    heap.alloc_enum(type_in(RESULT_TYPES, name), 1, vec![msg])
}

/// The elements of a `Vector<string>` argument. A `Vector<T>`'s box is a
/// struct whose fields are its elements.
fn strings(heap: &Heap, args: &[Value], i: usize, who: &str) -> Result<Vec<String>, ArgError> {
    let id = match args.get(i) {
        Some(Value::Boxed(id)) => *id,
        other => return Err(format!("{}: argument {} is not a vector, got {:?}", who, i, other)),
    };
    (0..heap.struct_field_count(id))
        .map(|k| match heap.struct_field(id, k) {
            Value::Str(s) => Ok(heap.string(s).to_string()),
            other => Err(format!("{}: element {} is not a string, got {:?}", who, k, other)),
        })
        .collect()
}

/// The elements of a `Vector<int>` argument.
fn ints(heap: &Heap, args: &[Value], i: usize, who: &str) -> Result<Vec<i64>, ArgError> {
    let id = match args.get(i) {
        Some(Value::Boxed(id)) => *id,
        other => return Err(format!("{}: argument {} is not a vector, got {:?}", who, i, other)),
    };
    (0..heap.struct_field_count(id))
        .map(|k| match heap.struct_field(id, k) {
            Value::Int(n) => Ok(n),
            other => Err(format!("{}: element {} is not an integer, got {:?}", who, k, other)),
        })
        .collect()
}

/// An `Option<string>` argument: `None` is the niche, `Value::Empty`.
fn optional_text(heap: &Heap, args: &[Value], i: usize, who: &str) -> Result<Option<String>, ArgError> {
    match args.get(i) {
        Some(Value::Empty) => Ok(None),
        _ => text(heap, args, i, who).map(Some),
    }
}

/// Every `process-*` builtin, or `None` if `sym` isn't one. The `Err` of the
/// return is a wrongly-shaped argument, which the checker rules out.
pub fn process_builtin(heap: &mut Heap, sym: SymRef, args: &[Value]) -> Option<Result<Value, ArgError>> {
    let name = sym.name();
    let k = sym.well_known();
    macro_rules! arg {
        ($e:expr) => {
            match $e {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            }
        };
    }

    Some(match k {
        // `(process-spawn program args env dir modes)`: the handles of the
        // child and of its stdin, stdout and stderr, `-1` for one not piped.
        wk::F_PROCESS_SPAWN => {
            let program = arg!(text(heap, args, 0, name));
            let argv = arg!(strings(heap, args, 1, name));
            let env = arg!(strings(heap, args, 2, name));
            let dir = arg!(optional_text(heap, args, 3, name));
            let modes = arg!(ints(heap, args, 4, name));
            match with_streams(heap, |t| Sockets(t).process_spawn(&program, &argv, &env, dir.as_deref(), &modes)) {
                Ok(handles) => {
                    let v = vector_in(heap, INNER_TYPES, k, handles.iter().map(|h| Value::Int(*h)).collect());
                    Ok(result_ok(heap, k, v))
                }
                Err(m) => Ok(result_err(heap, k, m)),
            }
        }
        // `(process-wait-finish h)`: the exit status once the child has
        // exited (the code, or the signal negated), `None` before.
        wk::F_PROCESS_WAIT_FINISH => {
            let h = arg!(int(args, 0, name));
            match with_streams(heap, |t| Sockets(t).process_wait_finish(h)) {
                Ok(status) => {
                    let v = option_in(heap, INNER_TYPES, k, status.map(Value::Int));
                    Ok(result_ok(heap, k, v))
                }
                Err(m) => Ok(result_err(heap, k, m)),
            }
        }
        wk::F_PROCESS_KILL => {
            let h = arg!(int(args, 0, name));
            match with_streams(heap, |t| Sockets(t).process_kill(h)) {
                Ok(()) => Ok(result_ok(heap, k, Value::Empty)),
                Err(m) => Ok(result_err(heap, k, m)),
            }
        }
        wk::F_PROCESS_ID => {
            let h = arg!(int(args, 0, name));
            match with_streams(heap, |t| Sockets(t).process_id(h)) {
                Ok(pid) => Ok(result_ok(heap, k, Value::Int(pid))),
                Err(m) => Ok(result_err(heap, k, m)),
            }
        }
        _ => return None,
    })
}

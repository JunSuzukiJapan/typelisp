//! The regex builtins as *values*, called from both sides of the compile
//! boundary: the interpreter calls [`regex_builtin`], and so do the shims.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use regex::Regex;
use typelisp_mem::{spec, wk, Heap, StdModule, SymRef, TypeSpec, Value};
use typelisp_rt::result_value::{ok_in, option_in, type_in, vector_in, TypeTable};
use typelisp_rt::stream_builtin::{int, text, ArgError};

const VECTOR_OF_INT: TypeSpec = TypeSpec::Named(StdModule::VEC, "Vector", &[spec::INT]);

/// The runtime type each builtin's *result* carries
/// (`typelisp_rt::result_value`).
pub const RESULT_TYPES: TypeTable = &[
    (wk::F_REGEX_COMPILE, TypeSpec::Named(StdModule::RESULT, "Result", &[spec::I32, spec::STRING])),
    (wk::F_REGEX_MATCH_FIRST, TypeSpec::Named(StdModule::OPTION, "Option", &[VECTOR_OF_INT])),
    (wk::F_REGEX_MATCH_ALL, VECTOR_OF_INT),
    (wk::F_REGEX_GROUP_INDEX, TypeSpec::Named(StdModule::OPTION, "Option", &[spec::INT])),
];

/// The type of the value *inside* the `Option`, for the builtin whose
/// payload is itself a box.
pub const INNER_TYPES: TypeTable = &[(wk::F_REGEX_MATCH_FIRST, VECTOR_OF_INT)];

/// Every expression compiled so far, and the handle of each pattern.
struct Table {
    compiled: Vec<Arc<Regex>>,
    by_pattern: HashMap<String, i32>,
}

/// The process's one table. Behind a `Mutex` because tasks run on several OS
/// threads; the lock is held only to find or add an expression, never while
/// one matches.
static REGEXES: Mutex<Option<Table>> = Mutex::new(None);

/// The handle of `pattern`'s expression, compiling it the first time, or the
/// `regex` crate's description of why it is not one.
fn compile(pattern: &str) -> Result<i32, String> {
    let mut guard = REGEXES.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let table = guard.get_or_insert_with(|| Table { compiled: Vec::new(), by_pattern: HashMap::new() });
    if let Some(h) = table.by_pattern.get(pattern) {
        return Ok(*h);
    }
    let re = Regex::new(pattern).map_err(|e| e.to_string())?;
    let h = match i32::try_from(table.compiled.len()) {
        Ok(h) => h,
        Err(_) => typelisp_rt::fatal("regex: more distinct patterns than an i32 handle can number"),
    };
    table.compiled.push(Arc::new(re));
    table.by_pattern.insert(pattern.to_string(), h);
    Ok(h)
}

/// The expression behind handle `h`. Only [`compile`] makes handles, and the
/// prelude's `Regex` is the only holder of one, so an unknown handle is a bug
/// in the prelude.
fn expression(h: i64, who: &str) -> Result<Arc<Regex>, ArgError> {
    let guard = REGEXES.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let found = guard.as_ref().and_then(|t| usize::try_from(h).ok().and_then(|i| t.compiled.get(i)));
    match found {
        Some(re) => Ok(Arc::clone(re)),
        None => Err(format!("{}: {} is not a regex handle", who, h)),
    }
}

/// Byte offsets into one string, as character indices.
enum CharIndex {
    /// Every character is one byte.
    Ascii,
    /// The character index of each byte offset that starts a character, and
    /// of the end.
    Table(Vec<u32>),
}

impl CharIndex {
    fn new(s: &str) -> CharIndex {
        if s.is_ascii() {
            return CharIndex::Ascii;
        }
        let mut table = vec![0u32; s.len() + 1];
        let mut n = 0u32;
        for (b, _) in s.char_indices() {
            table[b] = n;
            n += 1;
        }
        table[s.len()] = n;
        CharIndex::Table(table)
    }

    /// The character index of byte offset `b`, which the `regex` crate only
    /// ever reports at a character boundary.
    fn at(&self, b: usize) -> i64 {
        match self {
            CharIndex::Ascii => b as i64,
            CharIndex::Table(t) => i64::from(t[b]),
        }
    }
}

/// One match's positions, appended to `out`: start and end of group 0, then
/// of each group after it when `groups`, with `-1 -1` for a group that took
/// no part in the match.
fn push_positions(out: &mut Vec<Value>, caps: &regex::Captures, groups: bool, index: &CharIndex) {
    let count = if groups { caps.len() } else { 1 };
    for i in 0..count {
        match caps.get(i) {
            Some(m) => {
                out.push(Value::Int(index.at(m.start())));
                out.push(Value::Int(index.at(m.end())));
            }
            None => {
                out.push(Value::Int(-1));
                out.push(Value::Int(-1));
            }
        }
    }
}

fn flag(args: &[Value], i: usize, who: &str) -> Result<bool, ArgError> {
    match args.get(i) {
        Some(Value::Bool(b)) => Ok(*b),
        other => Err(format!("{}: argument {} is not a bool, got {:?}", who, i, other)),
    }
}

/// Every regex builtin, or `None` if `sym` isn't one.
///
/// A pattern that is not a regular expression is an ordinary `Err` value of
/// `regex-compile`; only a wrongly-shaped argument, which the checker rules
/// out, reaches the `Err` arm of the return.
pub fn regex_builtin(heap: &mut Heap, sym: SymRef, args: &[Value]) -> Option<Result<Value, ArgError>> {
    let name = sym.name();
    macro_rules! arg {
        ($e:expr) => {
            match $e {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            }
        };
    }

    Some(match sym.well_known() {
        // `(regex-compile pattern)`: `Ok` handle, or `Err` with the `regex`
        // crate's message, which points at the place in the pattern.
        wk::F_REGEX_COMPILE => {
            let pattern = arg!(text(heap, args, 0, name));
            match compile(&pattern) {
                Ok(h) => Ok(ok_in(heap, RESULT_TYPES, wk::F_REGEX_COMPILE, Value::Int(i64::from(h)))),
                Err(msg) => {
                    let msg = heap.alloc_string(msg);
                    Ok(heap.alloc_enum(type_in(RESULT_TYPES, wk::F_REGEX_COMPILE), 1, vec![msg]))
                }
            }
        }
        // `(regex-is-match h s)`: whether the expression matches anywhere in `s`.
        wk::F_REGEX_IS_MATCH => {
            let re = arg!(expression(arg!(int(args, 0, name)), name));
            let s = arg!(text(heap, args, 1, name));
            Ok(Value::Bool(re.is_match(&s)))
        }
        // `(regex-match-first h s groups)`: the leftmost match's positions
        // ([`push_positions`]), or `None`.
        wk::F_REGEX_MATCH_FIRST => {
            let re = arg!(expression(arg!(int(args, 0, name)), name));
            let s = arg!(text(heap, args, 1, name));
            let groups = arg!(flag(args, 2, name));
            let found = if groups {
                re.captures(&s).map(|caps| {
                    let mut out = Vec::new();
                    push_positions(&mut out, &caps, true, &CharIndex::new(&s));
                    out
                })
            } else {
                re.find(&s).map(|m| {
                    let index = CharIndex::new(&s);
                    vec![Value::Int(index.at(m.start())), Value::Int(index.at(m.end()))]
                })
            };
            let v = found.map(|positions| vector_in(heap, INNER_TYPES, wk::F_REGEX_MATCH_FIRST, positions));
            Ok(option_in(heap, RESULT_TYPES, wk::F_REGEX_MATCH_FIRST, v))
        }
        // `(regex-match-all h s groups)`: every non-overlapping match's
        // positions, one after another — two per match without `groups`, two
        // per group with them.
        wk::F_REGEX_MATCH_ALL => {
            let re = arg!(expression(arg!(int(args, 0, name)), name));
            let s = arg!(text(heap, args, 1, name));
            let groups = arg!(flag(args, 2, name));
            let index = CharIndex::new(&s);
            let mut out = Vec::new();
            if groups {
                for caps in re.captures_iter(&s) {
                    push_positions(&mut out, &caps, true, &index);
                }
            } else {
                for m in re.find_iter(&s) {
                    out.push(Value::Int(index.at(m.start())));
                    out.push(Value::Int(index.at(m.end())));
                }
            }
            Ok(vector_in(heap, RESULT_TYPES, wk::F_REGEX_MATCH_ALL, out))
        }
        // `(regex-group-count h)`: how many groups the expression has, the
        // whole match (group 0) included.
        wk::F_REGEX_GROUP_COUNT => {
            let re = arg!(expression(arg!(int(args, 0, name)), name));
            Ok(Value::Int(re.captures_len() as i64))
        }
        // `(regex-group-index h group-name)`: the number of the group
        // `(?<group-name>...)` names, or `None`.
        wk::F_REGEX_GROUP_INDEX => {
            let re = arg!(expression(arg!(int(args, 0, name)), name));
            let group = arg!(text(heap, args, 1, name));
            let i = re.capture_names().position(|n| n == Some(group.as_str()));
            Ok(option_in(heap, RESULT_TYPES, wk::F_REGEX_GROUP_INDEX, i.map(|i| Value::Int(i as i64))))
        }
        // `(regex-replace h s replacement limit)`: `s` with its first `limit`
        // matches replaced, every match when `limit` is 0. `$1`, `${name}`
        // and `$$` in `replacement` are the `regex` crate's.
        wk::F_REGEX_REPLACE => {
            let re = arg!(expression(arg!(int(args, 0, name)), name));
            let s = arg!(text(heap, args, 1, name));
            let replacement = arg!(text(heap, args, 2, name));
            let limit = arg!(int(args, 3, name));
            let limit = match usize::try_from(limit) {
                Ok(n) => n,
                Err(_) => return Some(Err(format!("{}: the limit {} is negative", name, limit))),
            };
            let out = re.replacen(&s, limit, replacement.as_str()).into_owned();
            Ok(heap.alloc_string(out))
        }
        _ => return None,
    })
}

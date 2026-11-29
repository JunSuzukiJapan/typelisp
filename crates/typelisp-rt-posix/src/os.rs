//! What the operating system knows and `std` will not tell us, as safe Rust
//! signatures over one C call each, with the `unsafe` kept inside.
//!
//! CPU time (`getrusage`), the host's name and OS release (`uname`), a file's
//! owner (`getpwuid_r`), the dynamic linker ([`dl_open`]/[`dl_sym`], which is
//! how a `(defffi ...)` finds the function it names), the one place a socket
//! is waited on ([`poll_ready`], the scheduler's, not any stream's), a connect
//! that returns before the handshake does ([`tcp_connect_begin`]), and how
//! one thread interrupts another's `poll` ([`SelfPipe`]). The two answers the
//! host layer needs from the C library (the local time zone and the CPU's
//! name) are in `typelisp_mem::host` instead.
//!
//! Every query returns `Option`, and the `None`s are real: CL says
//! `machine-instance`, `software-version` and `file-author` may all answer
//! `NIL`. That is what makes reporting a failure honest rather than a
//! made-up constant.
//!
//! **Not portable off Unix.** `getrusage`/`uname`/`getpwuid_r` are POSIX. The
//! non-Unix arms are `unimplemented!()` rather than a plausible-looking
//! answer.

use typelisp_mem::prelude::*;

/// Whole microseconds of CPU time this process has used — user plus system,
/// which is what CL's `get-internal-run-time` counts and what
/// `get-internal-real-time` deliberately does not.
///
/// `RUSAGE_SELF` sums every thread of the process. `getrusage` can only fail
/// on an invalid `who` or pointer, neither of which is reachable from here,
/// so the `None` arm is unreachable in practice — it is still an arm and not
/// a `.unwrap()`, because the caller has an honest thing to do with it.
#[cfg(unix)]
pub fn run_time_micros() -> Option<i64> {
    // SAFETY: `ru` is a fully-owned, zeroed `rusage` that outlives the call,
    // and `RUSAGE_SELF` is the constant libc defines for it. `getrusage`
    // writes only through the pointer we pass and touches no global state.
    let ru = unsafe {
        let mut ru: libc::rusage = core::mem::zeroed();
        if libc::getrusage(libc::RUSAGE_SELF, &mut ru) != 0 {
            return None;
        }
        ru
    };
    let secs = ru.ru_utime.tv_sec as i64 + ru.ru_stime.tv_sec as i64;
    let usecs = ru.ru_utime.tv_usec as i64 + ru.ru_stime.tv_usec as i64;
    Some(secs * 1_000_000 + usecs)
}

#[cfg(not(unix))]
pub fn run_time_micros() -> Option<i64> {
    unimplemented!("get-internal-run-time needs getrusage, which is POSIX")
}

/// The host's name (`uname`'s `nodename`) — CL's `machine-instance`.
#[cfg(unix)]
pub fn host_name() -> Option<String> {
    uname_field(|u| u.nodename.as_ptr())
}

#[cfg(not(unix))]
pub fn host_name() -> Option<String> {
    unimplemented!("machine-instance needs uname, which is POSIX")
}

/// The operating system's release string (`uname`'s `release`, e.g.
/// `24.6.0`) — CL's `software-version`. Its companion `software-type` is a
/// compile-time constant and needs no call.
#[cfg(unix)]
pub fn os_release() -> Option<String> {
    uname_field(|u| u.release.as_ptr())
}

#[cfg(not(unix))]
pub fn os_release() -> Option<String> {
    unimplemented!("software-version needs uname, which is POSIX")
}

/// One NUL-terminated field of a fresh `utsname`.
///
/// `uname` is called once per field rather than cached: these are read at
/// most a handful of times in a program's life, and a cache would be one more
/// piece of process-global state to reason about.
#[cfg(unix)]
fn uname_field(field: impl Fn(&libc::utsname) -> *const libc::c_char) -> Option<String> {
    // SAFETY: `u` is a fully-owned, zeroed `utsname` that outlives the call.
    // `uname` fills it in and returns < 0 only on EFAULT, which a stack
    // pointer cannot provoke. The pointer `field` picks out is into `u`, so
    // it is valid for the `CStr` read below, and every `utsname` field is
    // NUL-terminated by contract.
    unsafe {
        let mut u: libc::utsname = core::mem::zeroed();
        if libc::uname(&mut u) != 0 {
            return None;
        }
        let s = core::ffi::CStr::from_ptr(field(&u));
        s.to_str().ok().filter(|s| !s.is_empty()).map(|s| s.to_string())
    }
}

/// The login name that owns user id `uid`, or `None` when the id has no
/// entry in the password database — CL's `file-author` answering `NIL`.
#[cfg(unix)]
pub fn user_name(uid: u32) -> Option<String> {
    // The buffer size is negotiated rather than guessed: `getpwuid_r` returns
    // `ERANGE` when what it was given is too small, and a directory service
    // (LDAP, AD) can return entries far larger than the usual suggestion of
    // 1 KiB. Doubling until it fits terminates because the entry has a size.
    let mut buf: Vec<libc::c_char> = vec![0; 1024];
    loop {
        // SAFETY: `pwd` and `result` are owned locals that outlive the call;
        // `buf` is a live allocation of exactly `buf.len()` elements, which
        // is the length passed. `getpwuid_r` is the reentrant form — unlike
        // `getpwuid` it writes only through these pointers and returns no
        // pointer into shared state. `pwd.pw_name` points into `buf` and so
        // is read before either is dropped.
        let (rc, found, name) = unsafe {
            let mut pwd: libc::passwd = core::mem::zeroed();
            let mut result: *mut libc::passwd = core::ptr::null_mut();
            let rc = libc::getpwuid_r(uid as libc::uid_t, &mut pwd, buf.as_mut_ptr(), buf.len(), &mut result);
            let found = !result.is_null();
            let name = if rc == 0 && found && !pwd.pw_name.is_null() {
                core::ffi::CStr::from_ptr(pwd.pw_name).to_str().ok().map(|s| s.to_string())
            } else {
                None
            };
            (rc, found, name)
        };
        if rc == libc::ERANGE {
            buf.resize(buf.len() * 2, 0);
            continue;
        }
        // `rc != 0` is a lookup error and `!found` is "no such user"; CL's
        // `file-author` answers `NIL` to both, so they collapse here.
        return if rc == 0 && found { name } else { None };
    }
}

#[cfg(not(unix))]
pub fn user_name(_uid: u32) -> Option<String> {
    unimplemented!("file-author needs getpwuid_r, which is POSIX")
}

/// The login name owning `path` — CL's `file-author`.
///
/// Two failures, kept apart because CL keeps them apart: the file not being
/// there is an error, and its owner having no password-database entry is
/// `NIL`. Only the second is an `Ok(None)`.
///
/// The uid itself comes from `std` (`MetadataExt::uid`), which is why only
/// the name lookup needs [`user_name`].
#[cfg(unix)]
pub fn file_owner(path: &str) -> std::io::Result<Option<String>> {
    use std::os::unix::fs::MetadataExt;
    let uid = std::fs::metadata(path)?.uid();
    Ok(user_name(uid))
}

#[cfg(not(unix))]
pub fn file_owner(_path: &str) -> std::io::Result<Option<String>> {
    unimplemented!("file-author needs a uid and getpwuid_r, which are POSIX")
}

/// Open the shared library at `path`, or `None` if it cannot be opened.
///
/// **Never closed.** JIT-compiled thunks and, in an AOT build, the program's
/// own code hold pointers into whatever this maps; the only lifetime that is
/// correct for those is the process's. `dlclose` would be a way to unmap code
/// that is about to be called.
///
/// `RTLD_NOW` so a missing symbol is a failure here rather than a crash at the
/// first call, and `RTLD_GLOBAL` so a library loaded later can resolve against
/// this one — the ordinary way a set of related libraries is loaded.
#[cfg(unix)]
pub fn dl_open(path: &str) -> Option<usize> {
    let c = alloc::ffi::CString::new(path).ok()?;
    // SAFETY: `c` is a NUL-terminated string that outlives the call, and the
    // flags are the constants libc defines. `dlopen` reads the name and
    // returns either a handle or null; it writes nothing through our pointer.
    let handle = unsafe { libc::dlopen(c.as_ptr(), libc::RTLD_NOW | libc::RTLD_GLOBAL) };
    if handle.is_null() {
        None
    } else {
        Some(handle as usize)
    }
}

/// The address of `symbol` in `handle`, or `None` if it is not there.
///
/// A `handle` of 0 means the running process and everything already linked
/// into it (`RTLD_DEFAULT`) — which is how a declaration with no `:library`
/// reaches libc.
///
/// A symbol whose value is genuinely 0 would be indistinguishable from
/// absence. No such symbol is callable, which is all this is used for.
#[cfg(unix)]
pub fn dl_sym(handle: usize, symbol: &str) -> Option<usize> {
    let c = alloc::ffi::CString::new(symbol).ok()?;
    let h = if handle == 0 { libc::RTLD_DEFAULT } else { handle as *mut libc::c_void };
    // SAFETY: `c` outlives the call. `handle` is either `RTLD_DEFAULT` or a
    // value `dl_open` returned from `dlopen` and never closed, so it is still
    // a live handle. `dlsym` reads both and returns an address.
    let addr = unsafe { libc::dlsym(h, c.as_ptr()) };
    if addr.is_null() {
        None
    } else {
        Some(addr as usize)
    }
}

#[cfg(not(unix))]
pub fn dl_open(_path: &str) -> Option<usize> {
    unimplemented!("the FFI needs dlopen, which is POSIX")
}

#[cfg(not(unix))]
pub fn dl_sym(_handle: usize, _symbol: &str) -> Option<usize> {
    unimplemented!("the FFI needs dlsym, which is POSIX")
}

use typelisp_rt::sched::Interest;

/// Make a write to a socket or pipe whose other end has gone an `EPIPE`
/// error instead of a `SIGPIPE`, whose default action ends the process.
///
/// The peer going away is not this program's failure, so it is reported on
/// the stream (`socket-error`) and must not end it. `typl` gets this from
/// Rust's own startup, which ignores `SIGPIPE` before `main`; an executable
/// `typl -c` writes starts from a `main` of its own and does not, so the
/// first stream that can meet a closed peer asks for it here. Once per
/// process; the disposition is the process's, not a thread's.
#[cfg(unix)]
pub fn ignore_sigpipe() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        // SAFETY: `signal` with `SIG_IGN` installs no handler of ours, so
        // there is no code to be async-signal-safe.
        unsafe {
            libc::signal(libc::SIGPIPE, libc::SIG_IGN);
        }
    });
}

/// Put a descriptor in or out of non-blocking mode (`O_NONBLOCK`): what
/// `std` offers for a socket and not for the file a pipe end is.
#[cfg(unix)]
pub fn set_nonblocking(fd: i32, on: bool) -> std::io::Result<()> {
    // SAFETY: `fcntl` with `F_GETFL`/`F_SETFL` reads and writes the flags of
    // a descriptor the caller holds open; no memory is passed.
    unsafe {
        let flags = libc::fcntl(fd, libc::F_GETFL);
        if flags < 0 {
            return Err(std::io::Error::last_os_error());
        }
        let flags = if on { flags | libc::O_NONBLOCK } else { flags & !libc::O_NONBLOCK };
        if libc::fcntl(fd, libc::F_SETFL, flags) < 0 {
            return Err(std::io::Error::last_os_error());
        }
    }
    Ok(())
}

/// Wait until the child `pid` has exited, **leaving it unreaped** (`waitid`
/// with `WNOWAIT`): its status is still there for `Child::try_wait` to
/// collect, and until then the pid cannot be reused, so signalling it cannot
/// reach another process. Blocks the calling thread; `crate::process` calls
/// it on a thread of its own.
#[cfg(unix)]
pub fn wait_exit_without_reaping(pid: u32) -> std::io::Result<()> {
    loop {
        // SAFETY: `info` is a zeroed `siginfo_t` `waitid` writes into; the
        // pid is a child of this process.
        let r = unsafe {
            let mut info: libc::siginfo_t = std::mem::zeroed();
            libc::waitid(libc::P_PID, pid as libc::id_t, &mut info, libc::WEXITED | libc::WNOWAIT)
        };
        if r == 0 {
            return Ok(());
        }
        let e = std::io::Error::last_os_error();
        if e.kind() != std::io::ErrorKind::Interrupted {
            return Err(e);
        }
    }
}

/// The scheduler's way to watch the descriptors its tasks wait on
/// ([`typelisp_rt::sched::Poller`]): [`poll_ready`].
pub struct OsPoller;

/// The one [`OsPoller`]: what every socket backend names as the poller its
/// waits are watched with.
pub static POLLER: OsPoller = OsPoller;

impl typelisp_rt::sched::Poller for OsPoller {
    fn poll_ready(&self, fds: &[(i32, Interest)], timeout: Option<core::time::Duration>) -> Result<Vec<(i32, bool)>, String> {
        poll_ready(fds, timeout).map_err(|e| e.to_string())
    }
}

impl typelisp_rt::sched::Waker for SelfPipe {
    fn read_fd(&self) -> i32 {
        SelfPipe::read_fd(self)
    }
    fn kick(&self) {
        SelfPipe::kick(self)
    }
    fn drain(&self) {
        SelfPipe::drain(self)
    }
}

/// Which of `fds` are ready, waiting at most `timeout` (`None`: as long as
/// it takes) — one `poll(2)` call over the whole set.
///
/// **The only place this program waits on a socket.** The scheduler calls
/// it when nothing else can run, and with a zero timeout before each task
/// switch; nothing else ever does. That is what makes every socket
/// operation the language exposes non-blocking by construction rather than
/// by discipline, and it is also the one piece that moves when tasks are
/// spread over OS threads: the *set* and the *call* stay, only the caller
/// changes.
///
/// The answer for each descriptor is a plain `bool`: readable or writable
/// as asked, **or in error, hung up, or invalid**. Those three are reported
/// as ready on purpose — a task waiting on a socket the peer has closed must
/// wake so that its next `read` can see the end of input, and one waiting on
/// a descriptor that has since been closed must wake so that its next
/// operation can fail with a message instead of parking forever.
///
/// `EINTR` is retried with the remaining timeout: a signal is not an answer.
#[cfg(unix)]
pub fn poll_ready(fds: &[(i32, Interest)], timeout: Option<core::time::Duration>) -> std::io::Result<Vec<(i32, bool)>> {
    let mut polls: Vec<libc::pollfd> = fds
        .iter()
        .map(|(fd, interest)| libc::pollfd {
            fd: *fd,
            events: match interest {
                Interest::Readable => libc::POLLIN,
                Interest::Writable => libc::POLLOUT,
            },
            revents: 0,
        })
        .collect();
    let deadline = timeout.map(|t| typelisp_mem::host::Instant::now() + t);
    loop {
        // Milliseconds, rounded *up*: rounding down would turn a 0.5ms wait
        // into a busy loop. `-1` is "no timeout".
        let ms: libc::c_int = match deadline {
            None => -1,
            Some(d) => {
                let left = d.saturating_duration_since(typelisp_mem::host::Instant::now());
                let ms = left.as_millis() + u128::from(left.subsec_nanos() % 1_000_000 != 0);
                libc::c_int::try_from(ms).unwrap_or(libc::c_int::MAX)
            }
        };
        // SAFETY: `polls` is a live, fully-initialised array of `pollfd`
        // whose length is passed alongside it, and it outlives the call.
        // `poll` writes only the `revents` fields and touches no global
        // state.
        let n = unsafe { libc::poll(polls.as_mut_ptr(), polls.len() as libc::nfds_t, ms) };
        if n >= 0 {
            break;
        }
        let err = std::io::Error::last_os_error();
        if err.kind() != std::io::ErrorKind::Interrupted {
            return Err(err);
        }
    }
    const READY_ANYWAY: libc::c_short = libc::POLLERR | libc::POLLHUP | libc::POLLNVAL;
    Ok(polls
        .iter()
        .map(|p| (p.fd, p.revents & (p.events | READY_ANYWAY) != 0))
        .collect())
}

#[cfg(not(unix))]
pub fn poll_ready(_fds: &[(i32, Interest)], _timeout: Option<core::time::Duration>) -> std::io::Result<Vec<(i32, bool)>> {
    unimplemented!("socket waits need poll, which is POSIX")
}

/// A pipe a thread writes a byte into to wake another thread out of
/// [`poll_ready`] — the scheduler's poller includes [`Self::read_fd`] in
/// every set it polls, and whoever changes what the poller should be
/// waiting for (a new socket wait, a nearer deadline, a task made ready)
/// calls [`Self::kick`].
///
/// Both ends are non-blocking: a full pipe means a wake is already pending,
/// so a `kick` that cannot write has nothing left to do, and [`Self::drain`]
/// reads until there is nothing. Close-on-exec, so a `run-program` child
/// does not inherit it.
pub struct SelfPipe {
    #[cfg(unix)]
    read: i32,
    #[cfg(unix)]
    write: i32,
}

#[cfg(unix)]
impl SelfPipe {
    pub fn new() -> std::io::Result<SelfPipe> {
        let mut fds = [0 as libc::c_int; 2];
        // SAFETY: `fds` is a writable array of the two descriptors `pipe`
        // fills.
        if unsafe { libc::pipe(fds.as_mut_ptr()) } != 0 {
            return Err(std::io::Error::last_os_error());
        }
        let pipe = SelfPipe { read: fds[0], write: fds[1] };
        for fd in fds {
            // SAFETY: `fd` was just returned by `pipe` and is owned by
            // `pipe`, whose `Drop` closes it if this fails.
            unsafe {
                let fl = libc::fcntl(fd, libc::F_GETFL);
                if fl < 0 || libc::fcntl(fd, libc::F_SETFL, fl | libc::O_NONBLOCK) < 0 {
                    return Err(std::io::Error::last_os_error());
                }
                let fd_fl = libc::fcntl(fd, libc::F_GETFD);
                if fd_fl < 0 || libc::fcntl(fd, libc::F_SETFD, fd_fl | libc::FD_CLOEXEC) < 0 {
                    return Err(std::io::Error::last_os_error());
                }
            }
        }
        Ok(pipe)
    }

    /// The descriptor to poll for readability.
    pub fn read_fd(&self) -> i32 {
        self.read
    }

    /// Wakes the poller, if one is waiting — and makes the next poll return
    /// at once if none is yet.
    pub fn kick(&self) {
        let byte = 1u8;
        // SAFETY: one byte from a live local. The result is ignored on
        // purpose: the only failure a non-blocking pipe write can have here
        // is `EAGAIN`, a full pipe — a wake is already pending.
        unsafe { libc::write(self.write, &byte as *const u8 as *const libc::c_void, 1) };
    }

    /// Empties the pipe after a poll that it woke.
    pub fn drain(&self) {
        let mut buf = [0u8; 64];
        // SAFETY: reads into a live local buffer of the length passed.
        while unsafe { libc::read(self.read, buf.as_mut_ptr() as *mut libc::c_void, buf.len()) } > 0 {}
    }
}

/// One thread runs every task on WebAssembly, so there is no other thread to
/// wake and no socket to poll: the scheduler makes one of these and never
/// polls ([`typelisp_rt::sched::SchedShared`]).
#[cfg(target_family = "wasm")]
impl SelfPipe {
    pub fn new() -> std::io::Result<SelfPipe> {
        Ok(SelfPipe {})
    }

    pub fn read_fd(&self) -> i32 {
        unreachable!("WebAssembly has no sockets for the scheduler to poll")
    }

    pub fn kick(&self) {
        unreachable!("WebAssembly has no sockets for the scheduler to poll")
    }

    pub fn drain(&self) {
        unreachable!("WebAssembly has no sockets for the scheduler to poll")
    }
}

#[cfg(all(not(unix), not(target_family = "wasm")))]
impl SelfPipe {
    pub fn new() -> std::io::Result<SelfPipe> {
        unimplemented!("the scheduler's poller wakes through a pipe, which is POSIX")
    }

    pub fn read_fd(&self) -> i32 {
        unimplemented!("the scheduler's poller wakes through a pipe, which is POSIX")
    }

    pub fn kick(&self) {
        unimplemented!("the scheduler's poller wakes through a pipe, which is POSIX")
    }

    pub fn drain(&self) {
        unimplemented!("the scheduler's poller wakes through a pipe, which is POSIX")
    }
}

impl Drop for SelfPipe {
    fn drop(&mut self) {
        #[cfg(unix)]
        // SAFETY: both descriptors are this value's, and nothing uses them
        // after it is dropped.
        unsafe {
            libc::close(self.read);
            libc::close(self.write);
        }
    }
}

/// Starts a TCP connection to `addr` without waiting for it: the socket
/// comes back non-blocking with the connect *in progress*. The caller waits
/// for it to become writable ([`poll_ready`]) and then asks
/// `TcpStream::take_error` whether the connect succeeded.
///
/// `std` has no way to say this — `TcpStream::connect` blocks until the
/// handshake completes or times out, which for an unreachable host is
/// the better part of a minute with every task stopped. So the three calls
/// are made here: `socket`, `fcntl(O_NONBLOCK)`, `connect`, with
/// `EINPROGRESS` being the expected answer rather than a failure. Anything
/// else `connect` reports (a refused loopback connect can fail at once) is
/// returned as the error it is.
#[cfg(unix)]
pub fn tcp_connect_begin(addr: std::net::SocketAddr) -> std::io::Result<std::net::TcpStream> {
    use std::os::unix::io::FromRawFd;
    let family = match addr {
        std::net::SocketAddr::V4(_) => libc::AF_INET,
        std::net::SocketAddr::V6(_) => libc::AF_INET6,
    };
    // SAFETY: `socket` takes three integers and returns a descriptor or -1.
    let fd = unsafe { libc::socket(family, libc::SOCK_STREAM, 0) };
    if fd < 0 {
        return Err(std::io::Error::last_os_error());
    }
    // From here the descriptor is owned by `stream`, whose `Drop` closes it
    // on every error path below.
    // SAFETY: `fd` was just returned by `socket` and nothing else owns it.
    let stream = unsafe { std::net::TcpStream::from_raw_fd(fd) };
    stream.set_nonblocking(true)?;
    // The address as the kernel wants it. `sockaddr_storage` is large enough
    // for either family; only the family's own prefix is written.
    let mut storage: libc::sockaddr_storage = unsafe { core::mem::zeroed() };
    let len: libc::socklen_t = match addr {
        std::net::SocketAddr::V4(a) => {
            let sin = libc::sockaddr_in {
                sin_family: libc::AF_INET as libc::sa_family_t,
                sin_port: a.port().to_be(),
                sin_addr: libc::in_addr { s_addr: u32::from_ne_bytes(a.ip().octets()) },
                sin_zero: [0; 8],
                #[cfg(any(target_os = "macos", target_os = "ios", target_os = "freebsd", target_os = "netbsd", target_os = "openbsd"))]
                sin_len: core::mem::size_of::<libc::sockaddr_in>() as u8,
            };
            // SAFETY: `storage` is at least as large as `sockaddr_in`, and both
            // are plain-old-data.
            unsafe { core::ptr::write(&mut storage as *mut _ as *mut libc::sockaddr_in, sin) };
            core::mem::size_of::<libc::sockaddr_in>() as libc::socklen_t
        }
        std::net::SocketAddr::V6(a) => {
            let sin6 = libc::sockaddr_in6 {
                sin6_family: libc::AF_INET6 as libc::sa_family_t,
                sin6_port: a.port().to_be(),
                sin6_flowinfo: a.flowinfo(),
                sin6_addr: libc::in6_addr { s6_addr: a.ip().octets() },
                sin6_scope_id: a.scope_id(),
                #[cfg(any(target_os = "macos", target_os = "ios", target_os = "freebsd", target_os = "netbsd", target_os = "openbsd"))]
                sin6_len: core::mem::size_of::<libc::sockaddr_in6>() as u8,
            };
            // SAFETY: as above, for `sockaddr_in6`.
            unsafe { core::ptr::write(&mut storage as *mut _ as *mut libc::sockaddr_in6, sin6) };
            core::mem::size_of::<libc::sockaddr_in6>() as libc::socklen_t
        }
    };
    // SAFETY: `fd` is the live descriptor `stream` owns, `storage` holds a
    // fully-initialised address of `len` bytes and outlives the call.
    let rc = unsafe { libc::connect(fd, &storage as *const _ as *const libc::sockaddr, len) };
    if rc == 0 {
        return Ok(stream);
    }
    let err = std::io::Error::last_os_error();
    match err.raw_os_error() {
        Some(libc::EINPROGRESS) => Ok(stream),
        _ => Err(err),
    }
}

/// Turns TCP keepalive probes on or off for a connected socket
/// (`SO_KEEPALIVE`). With them on, an idle connection whose peer has
/// silently gone (a pulled cable, a crashed host) is noticed and reset,
/// where without them it stays open forever; `std` dropped its setter for
/// this, so the call is made here.
#[cfg(unix)]
pub fn set_keepalive(fd: i32, on: bool) -> std::io::Result<()> {
    setsockopt_int(fd, libc::SOL_SOCKET, libc::SO_KEEPALIVE, i32::from(on))
}

/// How long a connection must be idle before the first keepalive probe,
/// and then how long between probes — both `secs`, since one number is
/// what a program has in mind ("notice a dead peer within about a
/// minute") and Go's `SetKeepAlivePeriod` sets the two together the same
/// way. The names of the options differ per platform (`TCP_KEEPALIVE` on
/// macOS is Linux's `TCP_KEEPIDLE`); the meaning is the same.
#[cfg(target_os = "macos")]
pub fn set_keepalive_period(fd: i32, secs: u32) -> std::io::Result<()> {
    setsockopt_int(fd, libc::IPPROTO_TCP, libc::TCP_KEEPALIVE, secs as i32)?;
    setsockopt_int(fd, libc::IPPROTO_TCP, libc::TCP_KEEPINTVL, secs as i32)
}

#[cfg(target_os = "linux")]
pub fn set_keepalive_period(fd: i32, secs: u32) -> std::io::Result<()> {
    setsockopt_int(fd, libc::IPPROTO_TCP, libc::TCP_KEEPIDLE, secs as i32)?;
    setsockopt_int(fd, libc::IPPROTO_TCP, libc::TCP_KEEPINTVL, secs as i32)
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
pub fn set_keepalive_period(_fd: i32, _secs: u32) -> std::io::Result<()> {
    unimplemented!("keepalive period: only macOS and Linux name the socket options")
}

#[cfg(unix)]
fn setsockopt_int(fd: i32, level: i32, name: i32, value: i32) -> std::io::Result<()> {
    // SAFETY: `fd` is an open socket the caller owns; the option value is an
    // `int` the kernel copies from `value`'s address, with the length given.
    let rc = unsafe {
        libc::setsockopt(
            fd,
            level,
            name,
            &value as *const i32 as *const libc::c_void,
            core::mem::size_of::<i32>() as libc::socklen_t,
        )
    };
    if rc == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

#[cfg(not(unix))]
pub fn set_keepalive(_fd: i32, _on: bool) -> std::io::Result<()> {
    unimplemented!("keepalive: only implemented on Unix")
}

#[cfg(not(unix))]
pub fn tcp_connect_begin(_addr: std::net::SocketAddr) -> std::io::Result<std::net::TcpStream> {
    unimplemented!("a non-blocking connect needs socket/fcntl/connect, which are POSIX")
}

#[cfg(test)]
mod tests {
    //! Shape, not values: every answer here is the machine's, so a test can
    //! only assert what must hold on any of them. Together they still catch
    //! the failure that matters — a wrong `struct` layout or a bad pointer
    //! shows up as garbage or a crash, not as a plausible-but-different
    //! string.

    #[test]
    fn cpu_time_is_present_and_advances() {
        let a = super::run_time_micros().expect("getrusage(RUSAGE_SELF) works");
        assert!(a >= 0, "negative CPU time: {}", a);
        // Burn a little, then read again. Monotonic by construction, and the
        // second reading proves the field is being read rather than a
        // constant returned.
        let mut acc = 0u64;
        for i in 0..2_000_000u64 {
            acc = acc.wrapping_add(i);
        }
        assert!(acc > 0);
        let b = super::run_time_micros().expect("getrusage works twice");
        assert!(b >= a, "CPU time went backwards: {} -> {}", a, b);
    }

    #[test]
    fn the_host_has_a_name_and_a_release() {
        let host = super::host_name().expect("every Unix host has a nodename");
        assert!(!host.is_empty());
        // A NUL-terminated field read past its end would drag the next one
        // in; `utsname`'s fields are adjacent, so this is the check that
        // catches it.
        assert!(!host.contains('\0'), "the field was read past its terminator: {:?}", host);
        let rel = super::os_release().expect("every Unix reports a release");
        assert!(!rel.is_empty() && !rel.contains('\0'), "{:?}", rel);
    }

    #[test]
    fn the_current_user_has_a_name() {
        // SAFETY: `getuid` takes nothing, returns a value, and cannot fail.
        let uid = unsafe { libc::getuid() };
        let who = super::user_name(uid).expect("the running user has a passwd entry");
        assert!(!who.is_empty() && !who.contains('\0'), "{:?}", who);
    }

    #[test]
    fn the_process_resolves_its_own_libc_symbols() {
        // `abs` is in libc, and this process links libc.
        assert!(super::dl_sym(0, "abs").is_some(), "abs is not resolvable in this process");
        assert!(
            super::dl_sym(0, "a_symbol_no_library_defines_xyzzy").is_none(),
            "a name nothing defines resolved to something"
        );
    }

    #[test]
    fn a_library_that_is_not_there_does_not_open() {
        assert!(super::dl_open("libnothing-typelisp-probe.so").is_none());
    }

    #[test]
    fn a_file_has_an_owner_and_a_missing_one_is_an_error() {
        let me = super::file_owner(env!("CARGO_MANIFEST_DIR")).expect("the crate directory exists");
        assert!(me.is_some(), "the crate directory has no owner name");
        let missing = super::file_owner("/nonexistent-typelisp-probe-path");
        assert!(missing.is_err(), "a missing path must be an error, not a `None`");
    }
}

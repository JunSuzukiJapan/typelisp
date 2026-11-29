//! Child processes in the stream table: starting one, and everything about
//! it that can be known **right now** — the same rule `crate::net` follows.
//!
//! A child's standard input, output and error, when piped, are pipe ends in
//! the table as `NetBackend::Tcp` entries over `Sock::Pipe`: read, written,
//! buffered and waited on the way a socket is, so the prelude's socket loops
//! (`tcp-read-char`, `tcp-drain`, ...) serve them as they are. The child
//! itself is a `NetBackend::Child` entry. Its exit is waited for the way a
//! name resolution is: a helper thread blocks until the child has exited and
//! then writes one byte into a pipe, and the task waits on that pipe's read
//! end. The thread waits *without reaping* (`os::wait_exit_without_reaping`);
//! the status is collected here, by `try_wait`, so the pid stays this
//! process's child — safe to signal — until the program has read its status.

use std::io::Write;
use std::process::{Command, Stdio};

use typelisp_rt::stream::{Handle, StreamResult};

use crate::net::{other_entry, tcp_entry, NetBackend, Sock, Sockets};

/// How a child's standard stream is connected, as the prelude's `Stdio`
/// numbers it.
const INHERIT: i64 = 0;
const PIPED: i64 = 1;
const NULL: i64 = 2;

fn stdio(mode: i64, which: &str) -> StreamResult<Stdio> {
    match mode {
        INHERIT => Ok(Stdio::inherit()),
        PIPED => Ok(Stdio::piped()),
        NULL => Ok(Stdio::null()),
        other => Err(format!("spawn: {} is not a way to connect {} (0, 1 or 2)", other, which)),
    }
}

/// A child's exit status as one integer: the exit code when it exited, the
/// signal's number negated when a signal ended it. The prelude's
/// `ExitStatus` reads it back apart.
pub(crate) fn encode_status(status: std::process::ExitStatus) -> i64 {
    use std::os::unix::process::ExitStatusExt;
    match (status.code(), status.signal()) {
        (Some(code), _) => i64::from(code),
        (None, Some(signal)) => -i64::from(signal),
        (None, None) => typelisp_rt::fatal("wait: a child ended with neither an exit code nor a signal"),
    }
}

/// A pipe end of a child as a stream entry, non-blocking.
fn pipe_entry(fd: std::os::fd::OwnedFd) -> StreamResult<typelisp_rt::stream::StreamObj> {
    let sock = Sock::Pipe(Some(std::fs::File::from(fd)));
    sock.set_nonblocking(true).map_err(|e| format!("spawn: {}", e))?;
    Ok(tcp_entry(sock, None))
}

impl Sockets<'_> {
    /// Start `program` with `args`, the environment variables `env` added
    /// (name, value, name, value, ...), in `dir` when given, its standard
    /// input, output and error connected as `modes` says. Answers the
    /// handles of the child and of its three streams, `-1` for one that is
    /// not piped. The program is run directly, not through a shell.
    pub fn process_spawn(&mut self, program: &str, args: &[String], env: &[String], dir: Option<&str>, modes: &[i64]) -> StreamResult<[i64; 4]> {
        let [stdin_mode, stdout_mode, stderr_mode] = match modes {
            [a, b, c] => [*a, *b, *c],
            _ => return Err(format!("spawn: {} stream modes, expected 3", modes.len())),
        };
        if env.len() % 2 != 0 {
            return Err("spawn: the environment is not name/value pairs".to_string());
        }
        crate::os::ignore_sigpipe();
        let mut command = Command::new(program);
        command.args(args);
        for pair in env.chunks(2) {
            command.env(&pair[0], &pair[1]);
        }
        if let Some(dir) = dir {
            command.current_dir(dir);
        }
        command.stdin(stdio(stdin_mode, "stdin")?).stdout(stdio(stdout_mode, "stdout")?).stderr(stdio(stderr_mode, "stderr")?);
        let mut child = command.spawn().map_err(|e| format!("spawn: {}: {}", program, e))?;

        let stdin = child.stdin.take().map(std::os::fd::OwnedFd::from);
        let stdout = child.stdout.take().map(std::os::fd::OwnedFd::from);
        let stderr = child.stderr.take().map(std::os::fd::OwnedFd::from);
        let mut handles = [-1i64; 4];
        for (slot, fd) in [stdin, stdout, stderr].into_iter().enumerate() {
            if let Some(fd) = fd {
                handles[slot + 1] = i64::from(self.0.insert(pipe_entry(fd)?));
            }
        }

        let (reader, mut writer) = std::io::pipe().map_err(|e| format!("spawn: {}", e))?;
        let pid = child.id();
        std::thread::Builder::new()
            .name(format!("wait {}", pid))
            .spawn(move || {
                // An error here means the child is not waitable, which
                // `try_wait` will say when the waiter wakes: wake it either way.
                let _ = crate::os::wait_exit_without_reaping(pid);
                // The waiter may already have closed its handle: then there is
                // nobody to tell.
                let _ = writer.write_all(&[1]);
            })
            .map_err(|e| format!("spawn: cannot start a thread to wait for {}: {}", program, e))?;
        handles[0] = i64::from(self.0.insert(other_entry(NetBackend::Child { child, pipe: Some(reader), status: None })));
        Ok(handles)
    }

    /// The child behind `h`.
    fn child(&mut self, h: Handle, who: &str) -> StreamResult<(&mut std::process::Child, &mut Option<std::io::PipeReader>, &mut Option<i64>)> {
        let s = self.0.get(h)?;
        if s.is_closed() {
            return Err(format!("{}: the process handle is closed", who));
        }
        match s.ext_parts::<NetBackend>() {
            Some(parts) => match parts.backend {
                NetBackend::Child { child, pipe, status } => Ok((child, pipe, status)),
                _ => Err(format!("{}: not a process handle", who)),
            },
            None => Err(format!("{}: not a process handle", who)),
        }
    }

    /// The child's exit status ([`encode_status`]) once it has exited, `None`
    /// before — the answer after the waiter's pipe is readable, and asked
    /// again after a spurious wake. The first answer reaps the child and
    /// closes the pipe; later ones repeat it.
    pub fn process_wait_finish(&mut self, h: Handle) -> StreamResult<Option<i64>> {
        let (child, pipe, status) = self.child(h, "wait")?;
        if let Some(s) = status {
            return Ok(Some(*s));
        }
        match child.try_wait().map_err(|e| format!("wait: {}", e))? {
            None => Ok(None),
            Some(exit) => {
                let code = encode_status(exit);
                *status = Some(code);
                *pipe = None;
                Ok(Some(code))
            }
        }
    }

    /// End the child (`SIGKILL`). A child that has already exited is left as
    /// it is.
    pub fn process_kill(&mut self, h: Handle) -> StreamResult<()> {
        let (child, _, status) = self.child(h, "kill")?;
        if status.is_some() {
            return Ok(());
        }
        child.kill().map_err(|e| format!("kill: {}", e))
    }

    /// The child's process id.
    pub fn process_id(&mut self, h: Handle) -> StreamResult<i64> {
        let (child, _, _) = self.child(h, "id")?;
        Ok(i64::from(child.id()))
    }
}

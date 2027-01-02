//! Runs each case under `days/` against a built chips, from outside: files and arguments in,
//! output and exit code out. `days/README.md` gives the form of a case.
//!
//! `CHIPS_BIN` names another build to test, in any language. `CHIPS_DAY` is the number of one day, and
//! then only the cases of that day run.
//!
//! Some cases have a file `server`. Then a false server runs for this case, on this computer only. So no
//! case sends a byte to the network, and no case costs money.
//!
//! Some cases have a script `linux.sh`. It makes what Git cannot hold on each computer, such as a pipe,
//! so these cases run only on Linux.
//!
//! It takes no code from the build that it tests: chips is never the judge.

use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::{ErrorKind, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, Instant, SystemTime};
use std::{env, fs, thread};

/// How long a case with a script can take. A build that waits for a pipe waits for ever.
const LIMIT: Duration = Duration::from_secs(20);

fn folders(dir: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    let mut all: Vec<PathBuf> = entries.map(|e| e.unwrap().path()).collect();
    all.retain(|p| p.is_dir());
    all.sort();
    all
}

fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let path = entry.unwrap().path();
        let target = to.join(path.file_name().unwrap());
        if path.is_dir() {
            copy(&path, &target);
        } else {
            fs::copy(&path, &target).unwrap();
        }
    }
}

/// Each file below `dir`, by its path with `/`, with its bytes. A folder has a `/` at the end and no
/// bytes. A link has its target, and a pipe has nothing, because a read of it can wait for ever. No
/// `dir` means no file.
fn contents(dir: &Path, start: &str) -> BTreeMap<String, Vec<u8>> {
    let mut all = BTreeMap::new();
    let Ok(entries) = fs::read_dir(dir) else {
        return all;
    };
    for entry in entries {
        let path = entry.unwrap().path();
        let name = format!("{start}{}", path.file_name().unwrap().to_string_lossy());
        let kind = fs::symlink_metadata(&path).unwrap().file_type();
        if kind.is_symlink() {
            let target = fs::read_link(&path).unwrap();
            all.insert(name, format!("a link to {}", target.display()).into());
        } else if kind.is_dir() {
            all.insert(format!("{name}/"), Vec::new());
            all.extend(contents(&path, &format!("{name}/")));
        } else if kind.is_file() {
            all.insert(name, fs::read(&path).unwrap());
        } else {
            all.insert(name, b"not a file".to_vec());
        }
    }
    all
}

/// The date that each file has before chips runs: the year 2001.
fn old() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000_000)
}

fn date(file: &Path) -> SystemTime {
    fs::metadata(file).unwrap().modified().unwrap()
}

/// Whether `path` is a regular file, and not a link to one.
fn is_file(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|meta| meta.is_file())
}

/// Runs `command`, and stops it after `limit`. No result means that it was stopped.
fn run_with_limit(command: &mut Command, limit: Duration) -> Option<Output> {
    let started = command.spawn();
    let mut child = started.unwrap_or_else(|e| panic!("{}: {e}", command.get_program().display()));
    let start = Instant::now();
    // These cases write a few lines, so the output fits in the pipes between the two programs.
    while child.try_wait().unwrap().is_none() {
        if start.elapsed() > limit {
            child.kill().unwrap();
            child.wait().unwrap();
            return None;
        }
        thread::sleep(Duration::from_millis(5));
    }
    Some(child.wait_with_output().unwrap())
}

/// What the false server of a case needs, and what it saw.
struct Server<'a> {
    answer: &'a [u8],
    key: Option<&'a str>,
    /// The folder in which chips runs.
    work: &'a Path,
}

struct Call {
    /// The first line of the request, the headers that a case can ask for, an empty line and the body.
    got: Vec<u8>,
    /// The folder in which chips runs, before the server answered.
    folder: BTreeMap<String, Vec<u8>>,
}

/// Reads one request, and sends the answer back as it is.
fn serve(mut stream: TcpStream, server: &Server) -> Call {
    stream.set_nonblocking(false).unwrap();
    stream.set_read_timeout(Some(LIMIT)).unwrap();
    let (mut all, mut part) = (Vec::new(), [0; 4096]);
    let mut ends_at = None;
    while ends_at.is_none_or(|end| all.len() < end) {
        let n = match stream.read(&mut part) {
            Ok(n @ 1..) => n,
            // A busy computer can pause this program. That ends the read, and not the request.
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            _ => break,
        };
        all.extend_from_slice(&part[..n]);
        if let Some(head) = all.windows(4).position(|w| w == b"\r\n\r\n") {
            let text = String::from_utf8_lossy(&all[..head]).to_lowercase();
            let length = text.lines().find_map(|l| l.strip_prefix("content-length:"));
            ends_at = Some(head + 4 + length.map_or(0, |n| n.trim().parse().unwrap()));
        }
    }
    let folder = contents(server.work, "");
    let _ = stream.write_all(server.answer);
    let end = ends_at.unwrap_or(all.len()).min(all.len());
    let head = all.windows(4).position(|w| w == b"\r\n\r\n");
    let (head, body) = head.map_or((&all[..end], &[][..]), |at| (&all[..at], &all[at + 4..end]));
    let head = String::from_utf8_lossy(head);
    let mut got = head.lines().next().unwrap_or_default().to_string() + "\n";
    for name in [
        "accept-encoding",
        "anthropic-version",
        "content-type",
        "x-api-key",
    ] {
        for (_, value) in head
            .lines()
            .filter_map(|line| line.split_once(':'))
            .filter(|(n, _)| n.eq_ignore_ascii_case(name))
            // This value asks for no compressed reply, so it is as good as no header.
            .filter(|(n, v)| !n.eq_ignore_ascii_case("accept-encoding") || v.trim() != "identity")
        {
            got += &format!("{name}: {}\n", value.trim());
        }
    }
    // The key belongs in one header only.
    let has_key = |line: &&str| {
        server
            .key
            .is_some_and(|k| !k.is_empty() && line.contains(k))
    };
    for line in head.lines().filter(has_key) {
        if !line.to_lowercase().starts_with("x-api-key:") {
            got += &format!("the key is here too: {line}\n");
        }
    }
    Call {
        got: [got.as_bytes(), b"\n", body].concat(),
        folder,
    }
}

/// Stops the false server, also when the test panics. Without that, the test waits for it for ever.
struct Stop<'a>(&'a AtomicBool);

impl Drop for Stop<'_> {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Release);
    }
}

/// Gives each caller the same answer until `done`. The result has each request.
fn false_server(listener: &TcpListener, server: &Server, done: &AtomicBool) -> Vec<Call> {
    listener.set_nonblocking(true).unwrap();
    let mut got = Vec::new();
    loop {
        let last = done.load(Ordering::Acquire);
        match listener.accept() {
            Ok((stream, _)) => got.push(serve(stream, server)),
            Err(_) if last => return got,
            Err(_) => thread::sleep(Duration::from_millis(1)),
        }
    }
}

/// `bytes` with `to` in each place of `from`.
fn replaced(bytes: &[u8], from: &str, to: &str) -> Vec<u8> {
    let (mut out, mut rest) = (Vec::new(), bytes);
    while let Some(at) = rest.windows(from.len()).position(|w| w == from.as_bytes()) {
        out.extend_from_slice(&rest[..at]);
        out.extend_from_slice(to.as_bytes());
        rest = &rest[at + from.len()..];
    }
    [&out, rest].concat()
}

fn sha256_hex(bytes: &[u8]) -> String {
    let hash = Sha256::digest(bytes);
    hash.iter().map(|b| format!("{b:02x}")).collect()
}

/// The argument with the byte FF in each place of `mark`.
#[cfg(unix)]
fn with_byte(arg: &str, mark: Option<&str>) -> OsString {
    use std::os::unix::ffi::OsStringExt;
    let Some(mark) = mark else {
        return arg.into();
    };
    let parts: Vec<&[u8]> = arg.split(mark).map(str::as_bytes).collect();
    OsString::from_vec(parts.join(&0xff))
}

/// Windows has no such argument, and no case with one runs there.
#[cfg(not(unix))]
fn with_byte(arg: &str, _: Option<&str>) -> OsString {
    arg.into()
}

/// Runs chips for this case. No result means that it did not end.
fn run(command: &mut Command, case: &Path, bin: &Path) -> Option<Output> {
    if !case.join("linux.sh").exists() && !case.join("server").exists() {
        let result = command.output();
        return Some(result.unwrap_or_else(|e| panic!("{}: {e}", bin.display())));
    }
    // The output of the case can go to a place that the script names, such as a full disk.
    let to = fs::read_to_string(case.join("stdout-to")).ok();
    // Nothing can wait there, and a slow language can need its time.
    let limit = if to.is_some() { Duration::MAX } else { LIMIT };
    let to = to.map(|to| fs::File::options().write(true).open(to.trim_end()));
    command.stdout(to.map_or_else(Stdio::piped, |file| file.unwrap().into()));
    command.stderr(Stdio::piped());
    run_with_limit(command, limit)
}

/// What is wrong with the case, or nothing when it passes.
fn check(bin: &Path, case: &Path, work: &Path) -> Vec<String> {
    let read = |name: &str| fs::read_to_string(case.join(name)).ok();
    let (Some(args), Some(exit)) = (read("args"), read("exit")) else {
        return vec!["the case needs the files 'args' and 'exit'".into()];
    };
    let _ = fs::remove_dir_all(work);
    fs::create_dir_all(work).unwrap();
    if case.join("files").is_dir() {
        copy(&case.join("files"), work);
    }
    let script = case.join("linux.sh");
    if script.exists() {
        let made = Command::new("sh").arg(script).current_dir(work).status();
        assert!(made.unwrap().success(), "{}: linux.sh", case.display());
    }
    // Each file gets an old date, so that each write shows, also one with the same bytes.
    let before = contents(work, "");
    for name in before.keys().filter(|name| is_file(&work.join(name))) {
        let file = fs::File::options().write(true).open(work.join(name));
        file.unwrap().set_modified(old()).unwrap();
    }
    // An argument with a line end in it cannot be on one line of `args`, so a mark stands for it.
    let mark = read("line-end").map(|m| m.trim_end().to_string());
    let args = args.lines().map(|arg| match &mark {
        Some(mark) => arg.replace(mark, "\n"),
        None => arg.to_string(),
    });
    // The same for a byte that is not UTF-8.
    let byte = read("not-utf8").map(|m| m.trim_end().to_string());
    let args = args.map(|arg| with_byte(&arg, byte.as_deref()));
    // The server has another port in each run, so `@SERVER@` stands for its address.
    let answer = fs::read(case.join("server")).ok();
    let listener = answer.map(|a| (TcpListener::bind("127.0.0.1:0").unwrap(), a));
    let address = listener
        .as_ref()
        .map(|(l, _)| format!("http://{}", l.local_addr().unwrap()));
    let args = args.map(|arg| match (&address, arg.to_str()) {
        (Some(address), Some(arg)) => arg.replace("@SERVER@", address).into(),
        _ => arg,
    });
    let mut command = Command::new(bin);
    command.args(args).current_dir(work).stdin(Stdio::null());
    command.env_remove("ANTHROPIC_API_KEY");
    let key = read("key").map(|k| k.strip_suffix('\n').unwrap_or(&k).to_string());
    if let Some(key) = &key {
        command.env("ANTHROPIC_API_KEY", key);
    }
    if listener.is_some() {
        // Nothing listens there, so a build that uses a proxy gets no reply.
        for name in [
            "http_proxy",
            "HTTP_PROXY",
            "https_proxy",
            "HTTPS_PROXY",
            "all_proxy",
            "ALL_PROXY",
        ] {
            command.env(name, "http://127.0.0.1:1");
        }
        command.env_remove("NO_PROXY").env_remove("no_proxy");
    }
    let done = AtomicBool::new(false);
    let (result, got) = thread::scope(|scope| {
        let server = listener.as_ref().map(|(l, answer)| {
            let server = Server {
                answer,
                key: key.as_deref(),
                work,
            };
            let done = &done;
            scope.spawn(move || false_server(l, &server, done))
        });
        let stop = Stop(&done);
        let result = run(&mut command, case, bin);
        drop(stop);
        (result, server.map(|s| s.join().unwrap()))
    });
    let Some(mut result) = result else {
        return vec!["chips did not end in 20 seconds".into()];
    };
    if let Some(address) = &address {
        result.stdout = replaced(&result.stdout, address, "@SERVER@");
        result.stderr = replaced(&result.stderr, address, "@SERVER@");
    }
    let text = |b: &[u8]| String::from_utf8_lossy(b).replace("\r\n", "\n");
    let (out, err) = (text(&result.stdout), text(&result.stderr));

    let mut wrong = Vec::new();
    let code = result
        .status
        .code()
        .map_or("none".into(), |c| c.to_string());
    if code != exit.trim() {
        wrong.push(format!("exit code {code}, expected {}", exit.trim()));
    }
    if let Some(expected) = read("stdout")
        && out != expected
    {
        wrong.push(format!("stdout is {out:?}, expected {expected:?}"));
    }
    // The comparison above does not see a Windows line end. This one sees each byte.
    if let Some(expected) = read("stdout-sha256")
        && sha256_hex(&result.stdout) != expected.trim()
    {
        wrong.push(format!(
            "the bytes of stdout are {:?}",
            String::from_utf8_lossy(&result.stdout)
        ));
    }
    for part in read("stderr-lacks").unwrap_or_default().lines() {
        if err.contains(part) {
            wrong.push(format!("stderr-lacks: {part:?} is in {err:?}"));
        }
    }
    for (name, actual) in [("stdout-has", &out), ("stderr-has", &err)] {
        for part in read(name).unwrap_or_default().lines() {
            if !actual.contains(part) {
                wrong.push(format!("{name}: {part:?} is not in {actual:?}"));
            }
        }
    }
    if let Some(count) = read("stderr-lines")
        && err.lines().count().to_string() != count.trim()
    {
        wrong.push(format!("stderr-lines: not {} lines: {err:?}", count.trim()));
    }
    let mut lines = err.lines();
    for start in read("stderr-starts").unwrap_or_default().lines() {
        if !lines.any(|line| line.starts_with(start)) {
            wrong.push(format!(
                "stderr-starts: no line starts with {start:?}, in this order, in {err:?}"
            ));
            break;
        }
    }
    // With no file `server-got`, chips must send nothing.
    if let Some(calls) = got {
        if case.join("at-call").is_dir() {
            let mut expected = before.clone();
            expected.extend(contents(&case.join("at-call"), ""));
            for call in calls.iter().filter(|call| call.folder != expected) {
                let names: Vec<&String> = call.folder.keys().collect();
                wrong.push(format!(
                    "at-call: the folder was another one when the call came: {names:?}"
                ));
            }
        }
        let got: Vec<Vec<u8>> = calls.into_iter().map(|call| call.got).collect();
        let expected = fs::read(case.join("server-got"));
        let expected: Vec<Vec<u8>> = expected.into_iter().collect();
        if got != expected {
            let text = |all: &[Vec<u8>]| -> Vec<String> {
                let each = all.iter().map(|b| String::from_utf8_lossy(b).into_owned());
                each.collect()
            };
            wrong.push(format!(
                "the server got {:?}, expected {:?}",
                text(&got),
                text(&expected)
            ));
        }
    }
    // chips writes the files of `after`, and nothing else.
    let written = contents(&case.join("after"), "");
    let mut expected = before.clone();
    expected.extend(written);
    let mut after = contents(work, "");
    if let Some(address) = &address {
        for bytes in after.values_mut() {
            *bytes = replaced(bytes, address, "@SERVER@");
        }
    }
    for (name, bytes) in &expected {
        match after.get(name) {
            None => wrong.push(format!("{name} is not there")),
            Some(now) if now != bytes => wrong.push(format!(
                "the file {name} has the bytes {:?}, expected {:?}",
                String::from_utf8_lossy(now),
                String::from_utf8_lossy(bytes)
            )),
            Some(_) if name.ends_with('/') => {}
            Some(_)
                if before.get(name) == Some(bytes)
                    && is_file(&work.join(name))
                    && date(&work.join(name)) != old() =>
            {
                wrong.push(format!(
                    "chips wrote the file {name}, and nothing changed in it"
                ));
            }
            Some(_) => {}
        }
    }
    for name in after.keys().filter(|name| !expected.contains_key(*name)) {
        wrong.push(format!("chips made {name}"));
    }
    wrong
}

#[test]
fn each_case_of_each_day_passes() {
    let days = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../days");
    let bin = env::var_os("CHIPS_BIN").map_or(env!("CARGO_BIN_EXE_chips").into(), PathBuf::from);
    let work = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let mut all = Vec::new();
    let mut chosen = folders(&days);
    if let Ok(day) = env::var("CHIPS_DAY") {
        let number: u32 = day.parse().expect("CHIPS_DAY is the number of a day");
        let start = format!("{number:02}-");
        chosen.retain(|d| d.file_name().unwrap().to_string_lossy().starts_with(&start));
    }
    for day in chosen {
        let cases = folders(&day.join("cases"));
        assert!(!cases.is_empty(), "{} has no case", day.display());
        all.extend(cases);
    }
    let linux = cfg!(target_os = "linux");
    all.retain(|case| linux || !case.join("linux.sh").exists());
    assert!(!all.is_empty(), "no case found");
    // Each thread takes the next case until there is none, and it has a folder of its own.
    let next = AtomicUsize::new(0);
    let threads = thread::available_parallelism().map_or(1, usize::from);
    let mut wrong: Vec<(usize, String)> = thread::scope(|scope| {
        let runs: Vec<_> = (0..threads)
            .map(|n| {
                let (all, bin, days, next) = (&all, &bin, &days, &next);
                scope.spawn(move || {
                    let mut wrong = Vec::new();
                    let work = work.join(format!("case-{n}"));
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        let Some(case) = all.get(i) else {
                            return wrong;
                        };
                        let name = case.strip_prefix(days).unwrap().display();
                        let found = check(bin, case, &work);
                        wrong.extend(found.iter().map(|w| (i, format!("{name}: {w}"))));
                    }
                })
            })
            .collect();
        runs.into_iter().flat_map(|r| r.join().unwrap()).collect()
    });
    wrong.sort();
    let lines: Vec<String> = wrong.into_iter().map(|(_, line)| line).collect();
    assert!(lines.is_empty(), "\n{}\n", lines.join("\n"));
}

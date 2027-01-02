//! The one hook through which a feature joins chips.
//!
//! A feature is a type that implements [`Plugin`]. It has a crate of its own, or it is a module of
//! the crate `chips` when it is a command of the core. A build of chips is a list of plugins, given
//! to [`main`]. The list is fixed when chips is compiled: chips loads no code at run time.
//!
//! A part of a build can also be a [`GateQuestion`]: a question that the full gate asks before it
//! answers. It can add to the answer, and it can never take anything away from it.

use std::ffi::OsString;
use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

/// How a command ended. The number is the exit code of the process.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exit {
    /// The command did its work, and the answer is yes.
    Pass = 0,
    /// The command did its work, and the answer is no.
    Fail = 1,
    /// The command line is wrong. Nothing was done.
    Usage = 2,
    /// chips could not do the work, so there is no answer.
    Error = 3,
}

/// A feature of chips. Each plugin adds one command.
pub trait Plugin {
    /// The word after `chips` that starts this plugin.
    fn name(&self) -> &'static str;

    /// One line for `chips --help`.
    fn summary(&self) -> &'static str;

    /// Runs the command. `args` holds the words after the name.
    ///
    /// # Errors
    ///
    /// An error means that there is no answer. chips prints it and ends with [`Exit::Error`].
    fn run(&self, args: &[OsString], out: &mut dyn Write, err: &mut dyn Write) -> io::Result<Exit>;
}

/// One line of a gate question: the id of a requirement, and the text that comes after it. The
/// full gate writes a finding as `<id>: <text>`, and a line of a yes as `<id>  <text>`.
///
/// The text of a finding starts with its word, as in `debt: due on 2027-06-30: ...`, and it has no
/// line end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    /// The id of the requirement, such as `RQ-fire-exit`.
    pub id: String,
    /// The text after the id, in the words of the question.
    pub text: String,
}

/// What a gate question gives back. Each list holds only what the question adds.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Answer {
    /// The lines for the files that the question refuses. Each line has the form of standard
    /// error: the path, `: ` and the reason, or `<path>:<line>: ` and the reason when a line is to
    /// blame. A line here means that the full gate has no answer: it ends with 3, and it shows no
    /// finding.
    ///
    /// The full gate does not sort these lines. It puts the lines of each question after those of
    /// the question before, in the order of the list of the build, and it keeps the order that each
    /// question gives. So a question gives its lines in the order that its output needs.
    pub unclear: Vec<String>,
    /// Each point that makes the answer no, by the id of its requirement.
    pub findings: Vec<Line>,
    /// Each line that a yes shows, by the id of its requirement. A line for an id that is not in
    /// the list becomes a finding in the full gate, and so it makes the answer no.
    pub yes: Vec<Line>,
}

/// One requirement of the list, with the fingerprint that the full gate read for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Requirement {
    /// The id of the requirement, such as `RQ-fire-exit`.
    pub id: String,
    /// The SHA-256 of the requirement, as 64 lowercase hex digits.
    pub sha256: String,
}

/// What the full gate gives to each gate question. A question gets these values and no others, and
/// the full gate reads each file one time, so a question never opens `<signers>` itself. Each
/// value that a later day needs is added here.
pub struct Input<'a> {
    /// `<folder>` of the command.
    pub folder: &'a Path,
    /// Each requirement of the list, in the order of the bytes of the ids.
    pub requirements: &'a [Requirement],
    /// The bytes of `<signers>`, as the full gate read them one time. They are empty when chips
    /// cannot read the file, and also when the file is empty.
    ///
    /// A question reads them with `chips_core::parse_signers`. For empty bytes that gives a list
    /// with nobody in it, so the answer is a normal one, with its findings, as for any list with no
    /// signer. For bytes of another form it gives no list. Then the question treats the list as
    /// one with nobody in it, and it still gives its findings: the full gate has a line for the
    /// list, and then it gives no answer, so those findings are not shown. In either case a
    /// question never gives a line for the list itself.
    pub signers: &'a [u8],
    /// The date of the command, as `YYYY-MM-DD`.
    pub today: &'a [u8],
}

/// A question that the full gate asks before it answers. It has one folder of its own in the
/// repository, such as `chips.debts`. It gets an [`Input`], and it returns an [`Answer`]. It gets no
/// finding of another question, and it can change no answer but its own.
pub trait GateQuestion {
    /// The name of its folder: `chips.` and then one or more small letters. For a name of another
    /// form, or for a name of a folder of chips itself, the full gate ends with 3 before it reads a
    /// file.
    fn folder(&self) -> &'static str;

    /// Asks the question about the folder of `input`.
    ///
    /// The question reads its own folder, and it must handle these cases itself, because the full
    /// gate leaves them to it. `chips_lock::read_folder` does them all, and it lists the folder one
    /// time, so a question asks it first and does not list the folder again:
    /// - when the folder is a link, a file, or has a capital in its name, it is a line in `unclear`;
    /// - a folder that is not there has `present` false, and then the question gives
    ///   [`Answer::default`];
    /// - a folder that cannot be listed is a line in `unclear`, and the question never reads it as
    ///   a folder with no approval;
    /// - a file that cannot be read, or that has the wrong form, is a line in `unclear`.
    ///
    /// A folder with signatures is read in two steps. `read_folder` names each signature and does
    /// not open it. `chips_lock::read_signed` opens each one and gives its problems too, and
    /// `chips_lock::read_signatures` calls it and keeps only the signatures.
    /// A question that checks a signature uses `chips_gate::check_signed`, as the receipts and the
    /// waivers do.
    ///
    /// `today` is already a date of the calendar. Compare dates with `chips_core::is_past`, and
    /// never ask the clock.
    fn ask(&self, input: &Input<'_>) -> Answer;
}

/// Runs a build of chips: the command line of this process, against these plugins.
pub fn main(version: &str, plugins: &[&dyn Plugin]) -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let (mut out, mut err) = (io::stdout(), io::stderr());
    let exit = run(version, plugins, &args, &mut out, &mut err).unwrap_or_else(|e| {
        // When stderr is closed too, the exit code still says it.
        let _ = writeln!(err, "chips: {e}");
        Exit::Error
    });
    ExitCode::from(exit as u8)
}

/// The same as [`main`], with the command line and the output given by the caller.
///
/// # Errors
///
/// The error of the plugin, a failed write, or two plugins with one name.
pub fn run(
    version: &str,
    plugins: &[&dyn Plugin],
    args: &[OsString],
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<Exit> {
    for (i, p) in plugins.iter().enumerate() {
        if plugins[..i].iter().any(|q| q.name() == p.name()) {
            let message = format!("this build has two plugins with the name '{}'", p.name());
            return Err(io::Error::other(message));
        }
    }
    let Some((name, rest)) = args.split_first() else {
        writeln!(err, "chips: no command. See 'chips --help'.")?;
        return Ok(Exit::Usage);
    };
    if name == "--help" {
        help(plugins, out)?;
        return Ok(Exit::Pass);
    }
    if name == "--version" {
        writeln!(out, "chips {version}")?;
        return Ok(Exit::Pass);
    }
    if let Some(plugin) = plugins.iter().find(|p| name == p.name()) {
        let exit = plugin.run(rest, out, err)?;
        // An answer that did not reach the reader is not an answer.
        out.flush()?;
        return Ok(exit);
    }
    writeln!(
        err,
        "chips: this build has no command '{}'. See 'chips --help'.",
        name.display()
    )?;
    Ok(Exit::Usage)
}

/// Writes each line of `lines` to standard error, and returns [`Exit::Error`]. A command uses it
/// when it has no answer, and the lines say why.
///
/// # Errors
///
/// A failed write to `err`.
pub fn report(err: &mut dyn Write, lines: &[String]) -> io::Result<Exit> {
    for line in lines {
        writeln!(err, "{line}")?;
    }
    Ok(Exit::Error)
}

fn help(plugins: &[&dyn Plugin], out: &mut dyn Write) -> io::Result<()> {
    writeln!(out, "Usage: chips <command> [arguments]\n")?;
    if plugins.is_empty() {
        return writeln!(out, "This build has no commands.");
    }
    writeln!(out, "Commands of this build:")?;
    let width = plugins.iter().map(|p| p.name().len()).max().unwrap_or(0);
    for p in plugins {
        writeln!(out, "  {:width$}  {}", p.name(), p.summary())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A plugin that prints its arguments and ends with the exit that it holds.
    struct Echo(&'static str, Exit);

    impl Plugin for Echo {
        fn name(&self) -> &'static str {
            self.0
        }
        fn summary(&self) -> &'static str {
            "Print the arguments"
        }
        fn run(
            &self,
            args: &[OsString],
            out: &mut dyn Write,
            _: &mut dyn Write,
        ) -> io::Result<Exit> {
            for a in args {
                writeln!(out, "{}", a.display())?;
            }
            Ok(self.1)
        }
    }

    fn call(plugins: &[&dyn Plugin], args: &[&str]) -> (io::Result<Exit>, String, String) {
        let args: Vec<OsString> = args.iter().map(OsString::from).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let exit = run("1.2.3", plugins, &args, &mut out, &mut err);
        let text = |b| String::from_utf8(b).unwrap();
        (exit, text(out), text(err))
    }

    #[test]
    fn a_plugin_gets_the_words_after_its_name_and_gives_the_exit() {
        let (exit, out, err) = call(&[&Echo("echo", Exit::Fail)], &["echo", "a", "--help"]);
        assert_eq!(exit.unwrap(), Exit::Fail);
        assert_eq!((out.as_str(), err.as_str()), ("a\n--help\n", ""));
    }

    #[test]
    fn help_lists_each_plugin() {
        let (a, b) = (Echo("a", Exit::Pass), Echo("long", Exit::Pass));
        let (exit, out, _) = call(&[&a, &b], &["--help"]);
        assert_eq!(exit.unwrap(), Exit::Pass);
        assert!(out.contains("  a     Print the arguments\n  long  Print"));
    }

    #[test]
    fn two_plugins_with_one_name_stop_each_command() {
        let (a, b) = (Echo("same", Exit::Pass), Echo("same", Exit::Pass));
        let (exit, out, _) = call(&[&a, &b], &["same"]);
        assert!(exit.unwrap_err().to_string().contains("'same'"));
        assert_eq!(out, "");
    }

    #[test]
    fn version_is_the_version_of_the_build() {
        assert_eq!(call(&[], &["--version"]).1, "chips 1.2.3\n");
    }
}

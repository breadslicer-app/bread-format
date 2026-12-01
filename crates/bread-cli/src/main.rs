/*
 * SPDX-FileCopyrightText: 2026 SynrgStudio
 * SPDX-License-Identifier: Apache-2.0
 */

//! `bread`: converts STL to `.bread` and back, looks inside `.bread` files,
//! and checks an edit of one. Run `bread --help` for how.

use std::ffi::OsString;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use bread_cli::{Error, StlFile, check, check_edit, from_stl, grouped, info, to_stl};
use bread_format::{Editor, is_program_name, read_file};

const HELP: &str = "\
bread: converts STL to .bread and back, and looks inside .bread files.

Usage:
  bread <file>...                     each .stl to .bread and each .bread to .stl,
                                      next to it (or drop files on bread)
  bread from-stl <file.stl>... [-o <out.bread>] [--name <name>]
                                      STL files as one .bread file, a part each
  bread to-stl <file.bread> [-o <out.stl>]
                                      everything a .bread file shows, as one STL
  bread info <file.bread>...          what a .bread file holds
  bread check <file.bread>...         whether a .bread file reads, and if not, why
  bread check-edit <original.bread> <edited.bread> (--as <program> | --mesh-repair)
                                      whether the edit changed only what the program
                                      may change (SPEC.md, 7.4): exits 0 if so, and
                                      otherwise 1, with one violation per line

Options:
  -o, --output <path>   where to write; by default, next to the first file
  --name <name>         a name for the scene (from-stl)
  --as <program>        the program that made the edit, such as nudl (check-edit)
  --mesh-repair         the edit is a mesh repair (check-edit)
  -f, --force           write over a file that is already there
  -h, --help            this help
  -V, --version         the version

Every conversion to .bread is read back and checked before it is written:
each mesh as read from its STL, and each corner of a binary STL, bit for bit.

check-edit expects every node and mesh to keep its index. A program that
removes or reorders nodes or meshes checks its edits with the crate instead,
telling it where each one went (bread_format::check_edit_remapped).
";

/// What went wrong: the arguments, or the work.
enum Failure {
    Usage(String),
    Work(Error),
}

impl From<Error> for Failure {
    fn from(e: Error) -> Self {
        Self::Work(e)
    }
}

#[derive(Default)]
struct Args {
    command: Option<String>,
    files: Vec<PathBuf>,
    output: Option<PathBuf>,
    name: Option<String>,
    program: Option<String>,
    mesh_repair: bool,
    force: bool,
}

const COMMANDS: [&str; 5] = ["from-stl", "to-stl", "info", "check", "check-edit"];

fn parse(raw: Vec<OsString>) -> Result<Args, Failure> {
    let mut args = Args::default();
    let mut raw = raw.into_iter();
    let mut options = true;
    while let Some(arg) = raw.next() {
        let text = arg.to_str();
        if options {
            match text {
                Some("--") => {
                    options = false;
                    continue;
                }
                Some("-o" | "--output") => {
                    let path = raw.next().ok_or_else(|| usage("-o needs a path"))?;
                    args.output = Some(path.into());
                    continue;
                }
                Some("--name") => {
                    let name = raw.next().ok_or_else(|| usage("--name needs a name"))?;
                    let name = name
                        .into_string()
                        .map_err(|_| usage("the name is not valid Unicode"))?;
                    args.name = Some(name);
                    continue;
                }
                Some("--as") => {
                    let name = raw
                        .next()
                        .ok_or_else(|| usage("--as needs a program name"))?;
                    let name = name
                        .into_string()
                        .ok()
                        .filter(|name| is_program_name(name))
                        .ok_or_else(|| {
                            usage("--as needs a program name, such as nudl (SPEC.md, 13.1)")
                        })?;
                    args.program = Some(name);
                    continue;
                }
                Some("--mesh-repair") => {
                    args.mesh_repair = true;
                    continue;
                }
                Some("-f" | "--force") => {
                    args.force = true;
                    continue;
                }
                Some(flag) if flag.starts_with('-') && flag.len() > 1 => {
                    return Err(usage(&format!("unknown option {flag}")));
                }
                _ => {}
            }
        }
        if args.command.is_none()
            && args.files.is_empty()
            && let Some(command) = text.filter(|t| COMMANDS.contains(t))
        {
            args.command = Some(command.to_owned());
            continue;
        }
        args.files.push(arg.into());
    }
    Ok(args)
}

fn usage(message: &str) -> Failure {
    Failure::Usage(message.to_owned())
}

fn main() -> ExitCode {
    let raw: Vec<OsString> = std::env::args_os().skip(1).collect();
    let first = raw.first().and_then(|a| a.to_str());
    if raw.is_empty() || matches!(first, Some("-h" | "--help" | "help")) {
        print!("{HELP}");
        return ExitCode::SUCCESS;
    }
    if matches!(first, Some("-V" | "--version")) {
        println!("bread {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    match parse(raw).and_then(|args| run(&args)) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(Failure::Usage(message)) => {
            eprintln!("bread: {message}\nRun bread --help for how to use it.");
            ExitCode::from(2)
        }
        Err(Failure::Work(e)) => {
            eprintln!("bread: {e}");
            ExitCode::FAILURE
        }
    }
}

/// Runs the command; `Ok(false)` when some file failed and was said so.
fn run(args: &Args) -> Result<bool, Failure> {
    if args.files.is_empty() {
        return Err(usage("no file given"));
    }
    if args.name.is_some() && args.command.as_deref() != Some("from-stl") {
        return Err(usage("--name is for from-stl"));
    }
    if (args.program.is_some() || args.mesh_repair) && args.command.as_deref() != Some("check-edit")
    {
        return Err(usage("--as and --mesh-repair are for check-edit"));
    }
    match args.command.as_deref() {
        Some("from-stl") => {
            stl_to_bread(
                &args.files,
                args.output.as_deref(),
                args.name.as_deref(),
                args.force,
            )?;
            Ok(true)
        }
        Some("to-stl") => {
            let [file] = args.files.as_slice() else {
                return Err(usage("to-stl takes one .bread file"));
            };
            bread_to_stl(file, args.output.as_deref(), args.force)?;
            Ok(true)
        }
        Some("info") => Ok(each(&args.files, |path| {
            let lines = info(&read(path)?)?;
            println!("{}", path.display());
            for line in lines {
                println!("  {line}");
            }
            Ok(())
        })),
        Some("check") => {
            let mut all = true;
            for path in &args.files {
                match read(path).and_then(|bytes| check(&bytes)) {
                    Ok(summary) => println!("reads    {}: {summary}", path.display()),
                    Err(e) => {
                        println!("refused  {}: {e}", path.display());
                        all = false;
                    }
                }
            }
            Ok(all)
        }
        Some("check-edit") => {
            let [original, edited] = args.files.as_slice() else {
                return Err(usage(
                    "check-edit takes the original file and the edited one",
                ));
            };
            let editor = match (&args.program, args.mesh_repair) {
                (Some(program), false) => Editor::Program(program),
                (None, true) => Editor::MeshRepair,
                _ => {
                    return Err(usage(
                        "check-edit needs one of --as <program> and --mesh-repair",
                    ));
                }
            };
            let violations = check_edit(&read(original)?, &read(edited)?, editor)?;
            if violations.is_empty() {
                println!(
                    "allowed  {}: changes only what {} may change",
                    edited.display(),
                    args.program.as_deref().unwrap_or("a mesh repair"),
                );
            }
            for violation in &violations {
                println!("{violation}");
            }
            Ok(violations.is_empty())
        }
        _ => {
            if args.output.is_some() && args.files.len() > 1 {
                return Err(usage("-o names one file: give one file to convert"));
            }
            Ok(each(&args.files, |path| match extension(path).as_deref() {
                Some("stl") => stl_to_bread(
                    &[path.to_path_buf()],
                    args.output.as_deref(),
                    None,
                    args.force,
                ),
                Some("bread") => bread_to_stl(path, args.output.as_deref(), args.force),
                _ => Err(Error(
                    "neither .stl nor .bread: use from-stl or to-stl".into(),
                )),
            }))
        }
    }
}

/// Runs `f` on every file, saying which failed and why; whether all went well.
fn each(files: &[PathBuf], mut f: impl FnMut(&Path) -> Result<(), Error>) -> bool {
    let mut all = true;
    for path in files {
        if let Err(e) = f(path) {
            eprintln!("bread: {}: {e}", path.display());
            all = false;
        }
    }
    all
}

fn extension(path: &Path) -> Option<String> {
    Some(path.extension()?.to_str()?.to_ascii_lowercase())
}

fn read(path: &Path) -> Result<Vec<u8>, Error> {
    fs::read(path).map_err(|e| Error(format!("cannot read {}: {e}", path.display())))
}

/// Writes `bytes` to `path`, but not over a file that is there unless
/// `force`.
fn write(path: &Path, bytes: &[u8], force: bool) -> Result<(), Error> {
    let cannot = |e: std::io::Error| Error(format!("cannot write {}: {e}", path.display()));
    let mut file = if force {
        fs::File::create(path)
    } else {
        fs::File::create_new(path)
    }
    .map_err(|e| {
        if e.kind() == std::io::ErrorKind::AlreadyExists {
            Error(format!(
                "{} is already there: --force writes over it",
                path.display()
            ))
        } else {
            cannot(e)
        }
    })?;
    file.write_all(bytes).map_err(cannot)
}

/// `path` with its extension changed: `kit.stl` to `kit.bread`.
fn next_to(path: &Path, extension: &str) -> PathBuf {
    path.with_extension(extension)
}

fn stl_to_bread(
    files: &[PathBuf],
    output: Option<&Path>,
    name: Option<&str>,
    force: bool,
) -> Result<(), Error> {
    let stls = files
        .iter()
        .map(|path| {
            Ok(StlFile {
                name: path
                    .file_name()
                    .map_or_else(String::new, |n| n.to_string_lossy().into_owned()),
                bytes: read(path)?,
            })
        })
        .collect::<Result<Vec<_>, Error>>()?;
    let (bytes, parts) = from_stl(&stls, name)?;
    let out = output.map_or_else(|| next_to(&files[0], "bread"), Path::to_path_buf);
    write(&out, &bytes, force)?;
    let stl_bytes: usize = stls.iter().map(|f| f.bytes.len()).sum();
    let triangles: usize = parts.iter().map(|p| p.triangles).sum();
    println!(
        "wrote {}: {} part{}, {} triangles, {} bytes from {} bytes of STL ({:.1}%), every corner checked",
        out.display(),
        parts.len(),
        if parts.len() == 1 { "" } else { "s" },
        grouped(triangles),
        grouped(bytes.len()),
        grouped(stl_bytes),
        percent(bytes.len(), stl_bytes),
    );
    Ok(())
}

#[expect(clippy::cast_precision_loss, reason = "a percentage to show")]
fn percent(part: usize, whole: usize) -> f64 {
    if whole == 0 {
        0.0
    } else {
        100.0 * part as f64 / whole as f64
    }
}

fn bread_to_stl(path: &Path, output: Option<&Path>, force: bool) -> Result<(), Error> {
    let file = read_file(read(path)?.as_slice()).map_err(|e| Error(e.to_string()))?;
    let (bytes, parts) = to_stl(&file)?;
    let out = output.map_or_else(|| next_to(path, "stl"), Path::to_path_buf);
    write(&out, &bytes, force)?;
    println!(
        "wrote {}: {} part{}, {} triangles, {} bytes",
        out.display(),
        parts,
        if parts == 1 { "" } else { "s" },
        grouped((bytes.len() - 84) / 50),
        grouped(bytes.len()),
    );
    Ok(())
}

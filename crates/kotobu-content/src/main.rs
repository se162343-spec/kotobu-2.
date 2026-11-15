//! kotobu-content check <content dir>
//! kotobu-content build <content dir> <out.db>
//! kotobu-content warnings <content dir>      (lists every error and warning)
//! kotobu-content web <content dir> <out dir> (small JSON files for the app's screens)

use std::collections::BTreeMap;
use std::path::Path;
use std::process::ExitCode;

use kotobu_content::check::{check, Finding};
use kotobu_content::{build, export, load};

fn summary(kind: &str, list: &[Finding], show: usize) {
    let mut by: BTreeMap<&str, Vec<&Finding>> = BTreeMap::new();
    for f in list {
        by.entry(f.check).or_default().push(f);
    }
    for (check, fs) in by {
        println!("  {kind} · {check}: {}", fs.len());
        for f in fs.iter().take(show) {
            println!("      {}: {}", f.at, f.msg);
        }
        if fs.len() > show {
            println!("      … and {} more", fs.len() - show);
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (cmd, dir) = match (args.first(), args.get(1)) {
        (Some(c), Some(d)) => (c.as_str(), Path::new(d)),
        _ => {
            eprintln!("usage: kotobu-content check|warnings|build|web <content dir> [out] [app src]");
            return ExitCode::from(2);
        }
    };
    let content = match load::load(dir) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Could not read the content: {e}");
            return ExitCode::FAILURE;
        }
    };
    let report = check(&content);
    println!("Checked:");
    for (what, n) in &report.counts {
        println!("  {n:>7}  {what}");
    }
    summary("ERROR", &report.errors, if cmd == "warnings" { usize::MAX } else { 12 });
    summary("warning", &report.warnings, if cmd == "warnings" { usize::MAX } else { 3 });
    println!("{} errors, {} warnings", report.errors.len(), report.warnings.len());
    if !report.errors.is_empty() {
        return ExitCode::FAILURE;
    }
    if cmd == "build" {
        let Some(out) = args.get(2) else {
            eprintln!("build needs an output file");
            return ExitCode::from(2);
        };
        if let Err(e) = build::build(&content, Path::new(out)) {
            eprintln!("Could not write the database: {e}");
            return ExitCode::FAILURE;
        }
        println!("Wrote {out} ({:.1} MB)", std::fs::metadata(out).map(|m| m.len() as f64 / 1e6).unwrap_or(0.0));
    }
    if cmd == "web" {
        let Some(out) = args.get(2) else {
            eprintln!("web needs an output folder");
            return ExitCode::from(2);
        };
        // the app's own text, when the app's source folder is given
        if let Some(src) = args.get(3) {
            match export::export_ui(&content, Path::new(src), Path::new(out)) {
                Ok(missing) if missing.is_empty() => {}
                Ok(missing) => {
                    eprintln!("{} app strings have no Spanish or Portuguese yet (content/i18n/app.tsv):", missing.len());
                    for m in &missing {
                        eprintln!("{m}");
                    }
                    // KOTOBU_DRAFT=1 lets a preview build go ahead in English while the text is still being written
                    if std::env::var_os("KOTOBU_DRAFT").is_none() {
                        return ExitCode::FAILURE;
                    }
                }
                Err(e) => {
                    eprintln!("Could not read the app's text: {e}");
                    return ExitCode::FAILURE;
                }
            }
        }
        match export::export_web(&content, Path::new(out)) {
            Ok(n) => println!("Wrote {n} files to {out}"),
            Err(e) => {
                eprintln!("Could not write the files: {e}");
                return ExitCode::FAILURE;
            }
        }
    }
    ExitCode::SUCCESS
}

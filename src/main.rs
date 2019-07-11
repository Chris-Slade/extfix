mod filetype;
mod opts;
mod transformations;

use filetype::FileType;
use std::ffi::{OsStr, OsString};
use std::fs::{rename, File};
use std::io::{self, Write};
use std::path::Path;
use std::time::{Duration, SystemTime};
use walkdir::{DirEntry, WalkDir};

struct Extensions<'a> {
    actual: &'a OsStr,
    expected: OsString,
}

fn main() {
    let now = SystemTime::now();
    let opts = opts::get();
    for dir in &opts.dirs {
        for entry in WalkDir::new(dir)
            .follow_links(opts.follow)
            .into_iter()
            .filter_entry(|e| !skip(&e, &opts, now))
        {
            let entry = entry.unwrap();
            if entry.file_type().is_file() {
                if opts.verbose || opts.dry_run {
                    println!("{}", entry.path().display());
                }
                if opts.dry_run {
                    continue;
                }
                process_entry(&entry, &opts);
            }
        }
    }
}

fn process_entry(entry: &DirEntry, opts: &opts::Opts) {
    let path = entry.path();
    if let Some(stem) = path.file_stem() {
        println!("{:?}", stem);
    }
    if let Some(extensions) = get_extensions(&path) {
        if extensions.actual != extensions.expected {
            match fix_file(&entry, &extensions, opts.interactive) {
                Ok(_) => {}
                Err(e) => println!("Error renaming file: {}", e),
            }
        }
    }
}

/**
 * Renames a file to fix its extension. Returns a result with an Ok value
 * indicating whether the file was renamed, or an IO error.
 *
 * In interactive mode this function will read from standard input to confirm
 * the operation. It will also prompt before overwriting existing files
 * regardless of whether `interactive` is true.
 */
fn fix_file(
    entry: &DirEntry,
    extensions: &Extensions,
    interactive: bool,
) -> io::Result<bool> {
    let old_path = entry.path();
    let mut new_path = old_path.with_extension(&extensions.expected);
    new_path.set_extension(&extensions.expected);
    let yes = if interactive {
        prompt(format!(
            "Rename {} to {}?",
            old_path.display(),
            new_path.display()
        ))?
    } else {
        true
    };
    Ok(if yes {
        rename(&old_path, &new_path)?;
        println!("Renamed {} -> {}", old_path.display(), new_path.display());
        true
    } else {
        false
    })
}

fn skip(entry: &DirEntry, opts: &opts::Opts, now: SystemTime) -> bool {
    if opts.skip_hidden && is_hidden(&entry) {
        return true;
    }
    if opts.max_time_delta.as_secs() == 0 {
        return false;
    }
    match check_mtime(&entry, opts.max_time_delta, now) {
        Ok(skip) => skip,
        Err(_) => {
            println!(
                "Error: Could not get info for {}",
                entry.path().display()
            );
            false
        }
    }
}

fn check_mtime(
    entry: &DirEntry,
    max_time_delta: Duration,
    now: SystemTime,
) -> io::Result<bool> {
    let metadata = entry.metadata()?;
    let mtime = metadata.modified()?;
    Ok(match now.duration_since(mtime) {
        Ok(delta) => delta > max_time_delta,
        Err(_) => true, // Skip files newer than when we started
    })
}

fn is_hidden(entry: &DirEntry) -> bool {
    entry
        .file_name()
        .to_str()
        .map(|s| s.starts_with("."))
        .unwrap_or(false)
}

fn get_extensions(path: &Path) -> Option<Extensions> {
    let extension = path.extension().unwrap_or(OsStr::new(""));
    match File::open(path) {
        Ok(mut file) => match FileType::get(&mut file) {
            Ok(Some(filetype)) => {
                return Some(Extensions {
                    actual: extension,
                    expected: filetype.extension().to_owned(),
                });
            }
            Ok(None) => {}
            Err(e) => println!("Error: Could not read file: {}", e),
        },
        Err(e) => println!("Error: Could not open file for reading: {}", e),
    };
    None
}

fn prompt(message: String) -> io::Result<bool> {
    print!("{} ", message);
    io::stdout().flush()?;
    let mut buf = String::new();
    io::stdin().read_line(&mut buf)?;
    Ok(match buf.trim() {
        "y" | "Y" | "yes" | "Yes" | "YES" => true,
        _ => false,
    })
}

extern crate strum;
extern crate walkdir;
#[macro_use]
extern crate strum_macros;

mod filetype;
mod opts;

use filetype::FileType;
use std::ffi::OsStr;
use std::fs::File;
use std::time::{Duration, SystemTime};
use walkdir::{DirEntry, WalkDir};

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
            if opts.dry_run {
                println!("{}", entry.path().display());
            } else if entry.file_type().is_file()
                && !has_valid_extension(&entry)
            {
                // TODO Handle fixing the file extension
                println!(
                    "Got file with invalid extension: {}",
                    entry.path().display()
                );
            } else {
                println!(
                    "Got file with valid extension: {}",
                    entry.path().display()
                );
            }
        }
    }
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
) -> Result<bool, std::io::Error> {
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

fn has_valid_extension(entry: &DirEntry) -> bool {
    let path = entry.path();
    let extension = path.extension().unwrap_or(OsStr::new(""));
    match File::open(path) {
        Ok(mut file) => match FileType::get(&mut file) {
            Ok(Some(filetype)) => {
                return extension == filetype.extension();
            }
            Ok(None) => {}
            Err(e) => println!("Error: Could not read file: {}", e),
        },
        Err(e) => println!("Error: Could not open file for reading: {}", e),
    };
    true
}

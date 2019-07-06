# Introduction

`extfix` is a command-line program that recursively descends into directory
trees and fixes invalid file extensions. It does this by comparing the starting
bytes of each file with a list of known file signatures.

# Usage

```
extfix [FLAGS] [OPTIONS] [directories]...
```

If no directories are specified, it will search in the current directory.

# Flags

```
-a, --all                Do not skip hidden files and directories.
-n, --dry-run            Dry run. Print filenames only; do not modify them.
-L, --follow-symlinks    Follow symbolic links.
-h, --help               Prints help information
-i, --interactive        Interactive mode. Prompt before renaming files.
-V, --version            Prints version information
```

# Options

```
-d, --days <days>    Like --time, but specified in days instead of hours.
-t, --time <time>    Skip files with an mtime greater than the one given in this option, in hours. If unset or set to 0, process all files.
```

# TODO

`extfix` is a work in progress.

- [x] Respect --time, --days
- [x] Respect directory args
- [x] Respect --dry-run
- [x] Respect -L
- [x] Respect --all
- [x] Add a bunch of filetypes
- [x] Respect wildcards
- [x] Interactive mode
- [ ] Fix other kinds of broken file extensions, like double extensions or Twitter's suffixes

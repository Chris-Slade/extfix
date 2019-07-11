use std::path::Path;

/**
 * Removes :small, :large, and :orig suffixes appended by Twitter.
 */
pub fn remove_twitter_suffixes(path: &Path) -> &Path {
    unimplemented!(); // TODO
}

/**
 * Removes duplicate extensions, leaving only the last one. For example,
 * `foo/bar.png.jpg` will become `foo/bar.jpg`.
 *
 * Only combinations of extensions that are likely to be erroneous are
 * replaced. This includes:
 * * Multiple instances of the same extension: `foo.png.png`
 * * Nonsensical combinations: `foo.png.jpg`, `foo.ogg.mp3`, etc.
 *
 * Some duplicate extensions are left alone:
 * * `foo.*.bak`
 * * `foo.*.orig`
 * * `foo.tar.*`
 * * `foo.tar.*`
 */
pub fn remove_duplicate_extensions(path: &Path) -> &Path {
    unimplemented!(); // TODO
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_twitter_suffixes() {
        let suffixes = ["small", "large", "orig"];
        for suffix in suffixes.iter() {
            let path_str = format!("./foo/bar/abcdefg.jpg:{}", suffix);
            let path = Path::new(&path_str);
            assert_eq!(
                remove_twitter_suffixes(path),
                Path::new("./foo/bar/abcedfg.jpg")
            );
        }
    }

    #[test]
    fn test_remove_duplicates() {
        let path =
            remove_duplicate_extensions(Path::new("./foo/bar/abcdefg.png.jpg"));
        assert_eq!(path, Path::new("./foo/bar/abcdefg.jpg"))
    }
}

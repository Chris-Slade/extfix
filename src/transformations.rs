use std::path::Path;

const ORIG: &str = ":orig";
const SMALL: &str = ":small";
const LARGE: &str = ":large";

/**
 * Removes :small, :large, and :orig suffixes appended by Twitter. Assumes
 * UTF-8 filename.
 */
pub fn remove_twitter_suffixes(path: &Path) -> &Path {
    let foo = path.file_name().and_then(|f| f.to_str());
    if let Some(filename) = foo {
        match filename {
            f if f.ends_with(SMALL) => remove_suffix(&path, SMALL),
            f if f.ends_with(LARGE) => remove_suffix(&path, LARGE),
            f if f.ends_with(ORIG) => remove_suffix(&path, ORIG),
            _ => path,
        }
    } else {
        path
    }
}

fn remove_suffix<'a>(path: &'a Path, suffix: &str) -> &'a Path {
    if let Some(path_str) = path.to_str() {
        Path::new(path_str.trim_end_matches(suffix))
    } else {
        path
    }
}

/**
 * Removes duplicate extensions, leaving only the last one. For example,
 * `foo/bar.png.jpg` will become `foo/bar.jpg`. Assumes UTF-8 filename.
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
    path // TODO
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::{assert_eq};

    #[test]
    fn test_twitter_suffixes() {
        let suffixes = [SMALL, LARGE, ORIG];
        for suffix in suffixes.iter() {
            let path_str = format!("./foo/bar/abcdefg.jpg{}", suffix);
            let path = Path::new(&path_str);
            let actual = remove_twitter_suffixes(path);
            let expected = Path::new("./foo/bar/abcdefg.jpg");
            println!(
                "{:?}\n{:?}\n{:?}",
                actual.components(),
                expected.components(),
                actual.components().eq(expected.components())
            );
            assert_eq!(actual, expected);
        }
    }

    #[test]
    fn test_remove_duplicates() {
        let path =
            remove_duplicate_extensions(Path::new("./foo/bar/abcdefg.png.jpg"));
        assert_eq!(path, Path::new("./foo/bar/abcdefg.jpg"))
    }
}

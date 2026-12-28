use pretty_assertions::assert_eq;

use super::*;

#[test]
fn file_name_keeps_the_extension_of_any_name() {
    assert_eq!(file_name_of(Path::new("/photos/Été.HEIC"), "upload.jpg"), "Été.HEIC");
    assert_eq!(file_name_of(Path::new("/photos/.."), "upload.jpg"), "upload.jpg");
}

#[cfg(unix)]
#[test]
fn file_name_that_is_not_utf8_keeps_its_extension() {
    use std::os::unix::ffi::OsStrExt;

    let path = Path::new(std::ffi::OsStr::from_bytes(b"/videos/\xE9t\xE9.mp4"));
    assert_eq!(file_name_of(path, "upload.jpg"), "\u{FFFD}t\u{FFFD}.mp4");
}

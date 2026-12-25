pub(crate) mod checksum;
pub(crate) mod mime;

use reqwest::Url;
use reqwest::header::HeaderMap;

/// Returns `url` without the username and password it may carry.
pub(crate) fn without_userinfo(url: &Url) -> Url {
    let mut url = url.clone();
    // Both setters only fail on URLs that cannot hold credentials.
    let _ = url.set_username("");
    let _ = url.set_password(None);
    url
}

/// Marks every value as sensitive, so that `Debug` (ours and `reqwest`'s) prints `Sensitive` in its place.
pub(crate) fn mark_sensitive(headers: &mut HeaderMap) {
    for value in headers.values_mut() {
        value.set_sensitive(true);
    }
}

pub(crate) trait IsTrue: Copy {
    fn is_true(self) -> bool;
}

impl IsTrue for bool {
    #[inline]
    fn is_true(self) -> bool {
        self
    }
}

impl IsTrue for Option<bool> {
    #[inline]
    fn is_true(self) -> bool {
        self.unwrap_or(false)
    }
}

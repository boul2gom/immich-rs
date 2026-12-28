//! Which redirects the client follows: it never gives its credentials to another server, nor turns a `POST` into a `GET`.

use reqwest::redirect::{Attempt, Policy};
use reqwest::{Method, StatusCode, Url};

tokio::task_local! {
    /// Method of the request being sent, which `reqwest` does not give to the policy.
    pub(crate) static METHOD: Method;
}

pub(crate) fn policy() -> Policy {
    Policy::custom(|attempt| match refusal(&attempt) {
        Some(reason) => attempt.error(reason),
        None => Policy::default().redirect(attempt),
    })
}

/// Why a redirect must not be followed, if it must not.
fn refusal(attempt: &Attempt<'_>) -> Option<String> {
    let (from, to) = (attempt.previous().last()?, attempt.url());

    // `reqwest` only removes the standard credential headers when the server changes, not `x-api-key`.
    let becomes_https = from.scheme() == "http" && to.scheme() == "https" && from.host_str() == to.host_str();
    if from.origin() != to.origin() && !becomes_https {
        return Some(format!(
            "the server redirects to {}, which would receive the credentials; use it as the base URL if you trust it",
            origin(to)
        ));
    }

    let drops_the_body = matches!(attempt.status(), StatusCode::MOVED_PERMANENTLY | StatusCode::FOUND);
    if drops_the_body && METHOD.try_with(|method| *method == Method::POST).unwrap_or(false) {
        return Some(moved(to));
    }
    None
}

/// Explains a redirect that would lose the content of the request.
pub(crate) fn moved(to: &Url) -> String {
    format!(
        "the server redirects to {}, but the content of the request would be lost; use it as the base URL",
        origin(to)
    )
}

/// The address without its path and query, which may hold secrets.
fn origin(url: &Url) -> String {
    url.origin().ascii_serialization()
}

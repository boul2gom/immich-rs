use std::time::{Duration, SystemTime};

use pretty_assertions::assert_eq;
use reqwest::header::{HeaderMap, HeaderValue, RETRY_AFTER};
use reqwest::{Method, StatusCode};

use super::*;

#[test]
fn retry_policy_delay_increases_exponentially_within_jitter_bounds() {
    let policy = RetryPolicy::default_with_max(5);

    for _ in 0..20 {
        let d1 = policy.delay(1);
        assert!(
            d1 >= Duration::from_millis(160) && d1 <= Duration::from_millis(240),
            "attempt 1 delay {d1:?} out of [160ms, 240ms]"
        );

        let d2 = policy.delay(2);
        assert!(
            d2 >= Duration::from_millis(320) && d2 <= Duration::from_millis(480),
            "attempt 2 delay {d2:?} out of [320ms, 480ms]"
        );

        let d3 = policy.delay(3);
        assert!(
            d3 >= Duration::from_millis(640) && d3 <= Duration::from_millis(960),
            "attempt 3 delay {d3:?} out of [640ms, 960ms]"
        );
    }
}

#[test]
fn retry_policy_delay_reaches_and_clamps_at_sixty_seconds() {
    let policy = RetryPolicy::default_with_max(12);
    // Attempt 10: 200ms * 512 = 102.4s * [0.8..1.2] = [81.92s..122.88s] -> always clamped to 60s
    for _ in 0..20 {
        assert_eq!(policy.delay(10), Duration::from_secs(60));
        assert_eq!(policy.delay(15), Duration::from_secs(60));
    }
}

#[test]
fn is_retryable_status_repeats_unsafe_methods_only_when_the_request_was_not_processed() {
    let idempotent = [Method::GET, Method::HEAD, Method::PUT, Method::DELETE, Method::OPTIONS];
    let others = [Some(&Method::POST), Some(&Method::PATCH), None];

    for (status, for_idempotent, for_others) in [
        (StatusCode::TOO_MANY_REQUESTS, true, true),
        (StatusCode::BAD_GATEWAY, true, true),
        (StatusCode::SERVICE_UNAVAILABLE, true, true),
        (StatusCode::INTERNAL_SERVER_ERROR, true, false),
        (StatusCode::GATEWAY_TIMEOUT, true, false),
        (StatusCode::OK, false, false),
        (StatusCode::BAD_REQUEST, false, false),
        (StatusCode::UNAUTHORIZED, false, false),
        (StatusCode::FORBIDDEN, false, false),
        (StatusCode::NOT_FOUND, false, false),
        (StatusCode::CONFLICT, false, false),
    ] {
        for method in &idempotent {
            assert_eq!(
                is_retryable_status(status, Some(method)),
                for_idempotent,
                "{status} {method}"
            );
        }
        for method in others {
            assert_eq!(is_retryable_status(status, method), for_others, "{status} {method:?}");
        }
    }
}

#[test]
fn parse_retry_after_handles_seconds_http_dates_and_past_dates() {
    let max_delay = Duration::from_secs(60);

    let mut headers = HeaderMap::new();
    headers.insert(RETRY_AFTER, HeaderValue::from_static("12"));
    assert_eq!(parse_retry_after(&headers, max_delay), Some(Duration::from_secs(12)));

    headers.insert(RETRY_AFTER, HeaderValue::from_static("300"));
    assert_eq!(parse_retry_after(&headers, max_delay), Some(Duration::from_secs(60)));

    let future_date = httpdate::fmt_http_date(SystemTime::now() + Duration::from_secs(25));
    headers.insert(RETRY_AFTER, HeaderValue::from_str(&future_date).unwrap());
    let parsed = parse_retry_after(&headers, max_delay).unwrap();
    assert!(
        parsed >= Duration::from_secs(23) && parsed <= Duration::from_secs(26),
        "expected ~25s from HTTP-date Retry-After, got {parsed:?}"
    );

    let past_date = httpdate::fmt_http_date(SystemTime::now() - Duration::from_secs(30));
    headers.insert(RETRY_AFTER, HeaderValue::from_str(&past_date).unwrap());
    assert_eq!(parse_retry_after(&headers, max_delay), Some(Duration::ZERO));

    headers.insert(RETRY_AFTER, HeaderValue::from_static("not-a-valid-date"));
    assert_eq!(parse_retry_after(&headers, max_delay), None);
}

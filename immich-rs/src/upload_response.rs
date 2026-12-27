use immich_models::assets::AssetMediaResponseDTO;
use immich_models::id::UploadId;
use reqwest::Response;
use reqwest::header::LOCATION;
use serde::de::Error as _;

use crate::error::{Error, Result};

/// Answer of the resumable upload routes, which is mostly in the headers.
///
/// A field is `None` when the server did not send it.
#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub struct UploadResponse {
    /// The asset, once the upload is complete.
    pub asset: Option<AssetMediaResponseDTO>,
    /// ID of the upload, taken from the `Location` header.
    pub upload_id: Option<UploadId>,
    /// Whether the upload is complete, from `Upload-Complete`.
    pub complete: Option<bool>,
    /// Number of bytes the server has stored, from `Upload-Offset`.
    pub offset: Option<i64>,
    /// Size of the whole file in bytes, from `Upload-Length`.
    pub length: Option<i64>,
    /// Limits of the server as sent in `Upload-Limit`, an RFC 9651 dictionary: `min-size=1, max-age=259200`.
    pub limit: Option<String>,
}

impl UploadResponse {
    pub(crate) async fn from_response(response: Response) -> Result<Self> {
        let mut parsed = Self {
            asset: None,
            upload_id: read_header(&response, LOCATION.as_str(), |location| {
                let url = response.url().join(location).ok()?;
                url.path().trim_end_matches('/').rsplit('/').next()?.parse().ok()
            })?,
            complete: read_header(&response, "upload-complete", |value| match value {
                "?1" => Some(true),
                "?0" => Some(false),
                _ => None,
            })?,
            offset: read_header(&response, "upload-offset", parse_size)?,
            length: read_header(&response, "upload-length", parse_size)?,
            limit: read_header(&response, "upload-limit", |value| Some(value.to_string()))?,
        };

        let body = response.bytes().await?;
        if !body.is_empty() {
            parsed.asset = Some(serde_json::from_slice(&body)?);
        }
        Ok(parsed)
    }
}

fn parse_size(value: &str) -> Option<i64> {
    value.parse().ok().filter(|size| *size >= 0)
}

/// Reads a header with `parse`. One that is present but unreadable is an error, not `None`.
fn read_header<T>(response: &Response, name: &str, parse: impl FnOnce(&str) -> Option<T>) -> Result<Option<T>> {
    let Some(value) = response.headers().get(name) else {
        return Ok(None);
    };
    match value.to_str().ok().and_then(parse) {
        Some(parsed) => Ok(Some(parsed)),
        None => Err(Error::Serialization(serde_json::Error::custom(format!(
            "unreadable `{name}` response header: {value:?}"
        )))),
    }
}

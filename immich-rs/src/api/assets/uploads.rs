// @generated Made by @boul2gom with `immich-rs` - do not edit by hand.
// Re-run `cargo xtask generate` to update.
#![allow(clippy::option_option, clippy::struct_excessive_bools, clippy::too_many_lines)]

//! API endpoints for `uploads`.

use immich_models::id::UploadId;

/// Fluent request builder for [`Uploads::cancel_upload`].
#[derive(Clone)]
#[must_use = "request builders are lazy and do nothing unless awaited or sent"]
pub struct CancelUploadBuilder<'a> {
    client: &'a crate::ImmichClient,
    request_config: crate::core::RequestConfig,
    id: UploadId,
    key: Option<String>,
    slug: Option<String>,
}

impl std::fmt::Debug for CancelUploadBuilder<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CancelUploadBuilder")
            .field("client", &self.client)
            .field("request_config", &self.request_config)
            .field("id", &self.id)
            .field("key", &self.key.as_ref().map(|_| "[REDACTED]"))
            .field("slug", &self.slug.as_ref().map(|_| "[REDACTED]"))
            .finish()
    }
}

impl CancelUploadBuilder<'_> {
    /// Overrides or sets the timeout for this specific request.
    pub fn timeout(mut self, timeout: std::time::Duration) -> Self {
        self.request_config.set_timeout(timeout);
        self
    }
    /// Adds a custom HTTP header to this specific request.
    ///
    /// Invalid header names or values are recorded and surfaced as [`Error::Validation`](crate::Error::Validation)
    /// when the request is sent.
    pub fn header(
        mut self,
        key: impl TryInto<reqwest::header::HeaderName>,
        value: impl TryInto<reqwest::header::HeaderValue>,
    ) -> Self {
        self.request_config.insert_header(key, value);
        self
    }
    /// Sets `key`.
    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }
    /// Sets or clears `key`.
    pub fn set_key(mut self, value: Option<String>) -> Self {
        self.key = value;
        self
    }
    /// Sets `slug`.
    pub fn slug(mut self, value: impl Into<String>) -> Self {
        self.slug = Some(value.into());
        self
    }
    /// Sets or clears `slug`.
    pub fn set_slug(mut self, value: Option<String>) -> Self {
        self.slug = value;
        self
    }
    /// Sends the HTTP request and awaits the server response.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`](crate::Error) if request validation fails, the API returns an HTTP 4xx/5xx status, or deserialization fails.
    pub async fn send(self) -> Result<(), crate::Error> {
        #[derive(serde::Serialize)]
        struct QueryParams<'b> {
            #[serde(rename = "key", skip_serializing_if = "Option::is_none")]
            key: Option<&'b String>,
            #[serde(rename = "slug", skip_serializing_if = "Option::is_none")]
            slug: Option<&'b String>,
        }
        tracing::trace!(
            module = "assets/uploads",
            method = "DELETE",
            path = "/uploads/{id}",
            "HTTP request"
        );
        let __seg_1 = self.id.to_string();
        let mut request = self.client.prepare_request_segments(
            reqwest::Method::DELETE,
            &[
                crate::core::PathSegment::Static("uploads"),
                crate::core::PathSegment::Param(__seg_1.as_str()),
            ],
        )?;
        request = self.request_config.apply(request)?;
        let query = QueryParams {
            key: self.key.as_ref(),
            slug: self.slug.as_ref(),
        };
        request = request.query(&query);
        self.client.execute_unit("assets/uploads", request).await?;
        Ok(())
    }
}

impl<'a> std::future::IntoFuture for CancelUploadBuilder<'a> {
    type Output = Result<(), crate::Error>;
    type IntoFuture = crate::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

/// Fluent request builder for [`Uploads::get_upload_options`].
#[derive(Debug, Clone)]
#[must_use = "request builders are lazy and do nothing unless awaited or sent"]
pub struct GetUploadOptionsBuilder<'a> {
    client: &'a crate::ImmichClient,
    request_config: crate::core::RequestConfig,
}

impl GetUploadOptionsBuilder<'_> {
    /// Overrides or sets the timeout for this specific request.
    pub fn timeout(mut self, timeout: std::time::Duration) -> Self {
        self.request_config.set_timeout(timeout);
        self
    }
    /// Adds a custom HTTP header to this specific request.
    ///
    /// Invalid header names or values are recorded and surfaced as [`Error::Validation`](crate::Error::Validation)
    /// when the request is sent.
    pub fn header(
        mut self,
        key: impl TryInto<reqwest::header::HeaderName>,
        value: impl TryInto<reqwest::header::HeaderValue>,
    ) -> Self {
        self.request_config.insert_header(key, value);
        self
    }
    /// Sends the HTTP request and awaits the server response.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`](crate::Error) if request validation fails, the API returns an HTTP 4xx/5xx status, or deserialization fails.
    pub async fn send(self) -> Result<crate::UploadResponse, crate::Error> {
        tracing::trace!(
            module = "assets/uploads",
            method = "OPTIONS",
            path = "/uploads",
            "HTTP request"
        );
        let mut request = self.client.prepare_request(reqwest::Method::OPTIONS, "/uploads")?;
        request = self.request_config.apply(request)?;
        let raw_response = self.client.execute_stream("assets/uploads", request).await?;
        crate::UploadResponse::from_response(raw_response).await
    }
}

impl<'a> std::future::IntoFuture for GetUploadOptionsBuilder<'a> {
    type Output = Result<crate::UploadResponse, crate::Error>;
    type IntoFuture = crate::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

/// Fluent request builder for [`Uploads::get_upload_status`].
#[derive(Clone)]
#[must_use = "request builders are lazy and do nothing unless awaited or sent"]
pub struct GetUploadStatusBuilder<'a> {
    client: &'a crate::ImmichClient,
    request_config: crate::core::RequestConfig,
    id: UploadId,
    key: Option<String>,
    slug: Option<String>,
}

impl std::fmt::Debug for GetUploadStatusBuilder<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GetUploadStatusBuilder")
            .field("client", &self.client)
            .field("request_config", &self.request_config)
            .field("id", &self.id)
            .field("key", &self.key.as_ref().map(|_| "[REDACTED]"))
            .field("slug", &self.slug.as_ref().map(|_| "[REDACTED]"))
            .finish()
    }
}

impl GetUploadStatusBuilder<'_> {
    /// Overrides or sets the timeout for this specific request.
    pub fn timeout(mut self, timeout: std::time::Duration) -> Self {
        self.request_config.set_timeout(timeout);
        self
    }
    /// Adds a custom HTTP header to this specific request.
    ///
    /// Invalid header names or values are recorded and surfaced as [`Error::Validation`](crate::Error::Validation)
    /// when the request is sent.
    pub fn header(
        mut self,
        key: impl TryInto<reqwest::header::HeaderName>,
        value: impl TryInto<reqwest::header::HeaderValue>,
    ) -> Self {
        self.request_config.insert_header(key, value);
        self
    }
    /// Sets `key`.
    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }
    /// Sets or clears `key`.
    pub fn set_key(mut self, value: Option<String>) -> Self {
        self.key = value;
        self
    }
    /// Sets `slug`.
    pub fn slug(mut self, value: impl Into<String>) -> Self {
        self.slug = Some(value.into());
        self
    }
    /// Sets or clears `slug`.
    pub fn set_slug(mut self, value: Option<String>) -> Self {
        self.slug = value;
        self
    }
    /// Sends the HTTP request and awaits the server response.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`](crate::Error) if request validation fails, the API returns an HTTP 4xx/5xx status, or deserialization fails.
    pub async fn send(self) -> Result<crate::UploadResponse, crate::Error> {
        #[derive(serde::Serialize)]
        struct QueryParams<'b> {
            #[serde(rename = "key", skip_serializing_if = "Option::is_none")]
            key: Option<&'b String>,
            #[serde(rename = "slug", skip_serializing_if = "Option::is_none")]
            slug: Option<&'b String>,
        }
        tracing::trace!(
            module = "assets/uploads",
            method = "GET",
            path = "/uploads/{id}",
            "HTTP request"
        );
        let __seg_1 = self.id.to_string();
        let mut request = self.client.prepare_request_segments(
            reqwest::Method::GET,
            &[
                crate::core::PathSegment::Static("uploads"),
                crate::core::PathSegment::Param(__seg_1.as_str()),
            ],
        )?;
        request = self.request_config.apply(request)?;
        let query = QueryParams {
            key: self.key.as_ref(),
            slug: self.slug.as_ref(),
        };
        request = request.query(&query);
        let raw_response = self.client.execute_stream("assets/uploads", request).await?;
        crate::UploadResponse::from_response(raw_response).await
    }
}

impl<'a> std::future::IntoFuture for GetUploadStatusBuilder<'a> {
    type Output = Result<crate::UploadResponse, crate::Error>;
    type IntoFuture = crate::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

/// Fluent request builder for [`Uploads::resume_upload`].
#[derive(Clone)]
#[must_use = "request builders are lazy and do nothing unless awaited or sent"]
pub struct ResumeUploadBuilder<'a> {
    client: &'a crate::ImmichClient,
    request_config: crate::core::RequestConfig,
    id: UploadId,
    key: Option<String>,
    slug: Option<String>,
    upload_complete: String,
    upload_length: Option<i64>,
    upload_offset: i64,
    body: bytes::Bytes,
}

impl std::fmt::Debug for ResumeUploadBuilder<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ResumeUploadBuilder")
            .field("client", &self.client)
            .field("request_config", &self.request_config)
            .field("id", &self.id)
            .field("key", &self.key.as_ref().map(|_| "[REDACTED]"))
            .field("slug", &self.slug.as_ref().map(|_| "[REDACTED]"))
            .field("upload_complete", &self.upload_complete)
            .field("upload_length", &self.upload_length)
            .field("upload_offset", &self.upload_offset)
            .field("body", &format_args!("{} bytes", self.body.len()))
            .finish()
    }
}

impl ResumeUploadBuilder<'_> {
    /// Overrides or sets the timeout for this specific request.
    pub fn timeout(mut self, timeout: std::time::Duration) -> Self {
        self.request_config.set_timeout(timeout);
        self
    }
    /// Adds a custom HTTP header to this specific request.
    ///
    /// Invalid header names or values are recorded and surfaced as [`Error::Validation`](crate::Error::Validation)
    /// when the request is sent.
    pub fn header(
        mut self,
        key: impl TryInto<reqwest::header::HeaderName>,
        value: impl TryInto<reqwest::header::HeaderValue>,
    ) -> Self {
        self.request_config.insert_header(key, value);
        self
    }
    /// Sets `key`.
    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }
    /// Sets or clears `key`.
    pub fn set_key(mut self, value: Option<String>) -> Self {
        self.key = value;
        self
    }
    /// Sets `slug`.
    pub fn slug(mut self, value: impl Into<String>) -> Self {
        self.slug = Some(value.into());
        self
    }
    /// Sets or clears `slug`.
    pub fn set_slug(mut self, value: Option<String>) -> Self {
        self.slug = value;
        self
    }
    /// Sets `upload-length`.
    pub fn upload_length(mut self, value: i64) -> Self {
        self.upload_length = Some(value);
        self
    }
    /// Sets or clears `upload-length`.
    pub fn set_upload_length(mut self, value: Option<i64>) -> Self {
        self.upload_length = value;
        self
    }
    /// Sends the HTTP request and awaits the server response.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`](crate::Error) if request validation fails, the API returns an HTTP 4xx/5xx status, or deserialization fails.
    pub async fn send(self) -> Result<crate::UploadResponse, crate::Error> {
        #[derive(serde::Serialize)]
        struct QueryParams<'b> {
            #[serde(rename = "key", skip_serializing_if = "Option::is_none")]
            key: Option<&'b String>,
            #[serde(rename = "slug", skip_serializing_if = "Option::is_none")]
            slug: Option<&'b String>,
        }
        tracing::trace!(
            module = "assets/uploads",
            method = "PATCH",
            path = "/uploads/{id}",
            "HTTP request"
        );
        let __seg_1 = self.id.to_string();
        let mut request = self.client.prepare_request_segments(
            reqwest::Method::PATCH,
            &[
                crate::core::PathSegment::Static("uploads"),
                crate::core::PathSegment::Param(__seg_1.as_str()),
            ],
        )?;
        request = self.request_config.apply(request)?;
        request = request.header("upload-complete", self.upload_complete.as_str());
        if let Some(v) = &self.upload_length {
            request = request.header("upload-length", v.to_string());
        }
        request = request.header("upload-offset", self.upload_offset.to_string());
        let query = QueryParams {
            key: self.key.as_ref(),
            slug: self.slug.as_ref(),
        };
        request = request.query(&query);
        request = request
            .header(reqwest::header::CONTENT_TYPE, "application/partial-upload")
            .body(self.body);
        let raw_response = self.client.execute_stream("assets/uploads", request).await?;
        crate::UploadResponse::from_response(raw_response).await
    }
}

impl<'a> std::future::IntoFuture for ResumeUploadBuilder<'a> {
    type Output = Result<crate::UploadResponse, crate::Error>;
    type IntoFuture = crate::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

/// Fluent request builder for [`Uploads::start_upload`].
#[derive(Clone)]
#[must_use = "request builders are lazy and do nothing unless awaited or sent"]
pub struct StartUploadBuilder<'a> {
    client: &'a crate::ImmichClient,
    request_config: crate::core::RequestConfig,
    key: Option<String>,
    repr_digest: String,
    slug: Option<String>,
    upload_complete: Option<String>,
    upload_draft_interop_version: Option<i64>,
    upload_length: Option<i64>,
    x_immich_asset_data: String,
    body: bytes::Bytes,
}

impl std::fmt::Debug for StartUploadBuilder<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StartUploadBuilder")
            .field("client", &self.client)
            .field("request_config", &self.request_config)
            .field("key", &self.key.as_ref().map(|_| "[REDACTED]"))
            .field("repr_digest", &self.repr_digest)
            .field("slug", &self.slug.as_ref().map(|_| "[REDACTED]"))
            .field("upload_complete", &self.upload_complete)
            .field("upload_draft_interop_version", &self.upload_draft_interop_version)
            .field("upload_length", &self.upload_length)
            .field("x_immich_asset_data", &self.x_immich_asset_data)
            .field("body", &format_args!("{} bytes", self.body.len()))
            .finish()
    }
}

impl StartUploadBuilder<'_> {
    /// Overrides or sets the timeout for this specific request.
    pub fn timeout(mut self, timeout: std::time::Duration) -> Self {
        self.request_config.set_timeout(timeout);
        self
    }
    /// Adds a custom HTTP header to this specific request.
    ///
    /// Invalid header names or values are recorded and surfaced as [`Error::Validation`](crate::Error::Validation)
    /// when the request is sent.
    pub fn header(
        mut self,
        key: impl TryInto<reqwest::header::HeaderName>,
        value: impl TryInto<reqwest::header::HeaderValue>,
    ) -> Self {
        self.request_config.insert_header(key, value);
        self
    }
    /// Sets `key`.
    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }
    /// Sets or clears `key`.
    pub fn set_key(mut self, value: Option<String>) -> Self {
        self.key = value;
        self
    }
    /// Sets `slug`.
    pub fn slug(mut self, value: impl Into<String>) -> Self {
        self.slug = Some(value.into());
        self
    }
    /// Sets or clears `slug`.
    pub fn set_slug(mut self, value: Option<String>) -> Self {
        self.slug = value;
        self
    }
    /// Structured boolean indicating whether this request completes the file.
    pub fn upload_complete(mut self, value: impl Into<String>) -> Self {
        self.upload_complete = Some(value.into());
        self
    }
    /// Sets or clears `upload-complete`.
    pub fn set_upload_complete(mut self, value: Option<String>) -> Self {
        self.upload_complete = value;
        self
    }
    /// Indicates the draft version of the RUFH protocol implemented by the client. Clients of the final RFC omit it.
    pub fn upload_draft_interop_version(mut self, value: i64) -> Self {
        self.upload_draft_interop_version = Some(value);
        self
    }
    /// Sets or clears `upload-draft-interop-version`.
    pub fn set_upload_draft_interop_version(mut self, value: Option<i64>) -> Self {
        self.upload_draft_interop_version = value;
        self
    }
    /// Sets `upload-length`.
    pub fn upload_length(mut self, value: i64) -> Self {
        self.upload_length = Some(value);
        self
    }
    /// Sets or clears `upload-length`.
    pub fn set_upload_length(mut self, value: Option<i64>) -> Self {
        self.upload_length = value;
        self
    }
    /// Sends the HTTP request and awaits the server response.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`](crate::Error) if request validation fails, the API returns an HTTP 4xx/5xx status, or deserialization fails.
    pub async fn send(self) -> Result<crate::UploadResponse, crate::Error> {
        #[derive(serde::Serialize)]
        struct QueryParams<'b> {
            #[serde(rename = "key", skip_serializing_if = "Option::is_none")]
            key: Option<&'b String>,
            #[serde(rename = "slug", skip_serializing_if = "Option::is_none")]
            slug: Option<&'b String>,
        }
        tracing::trace!(
            module = "assets/uploads",
            method = "POST",
            path = "/uploads",
            "HTTP request"
        );
        let mut request = self.client.prepare_request(reqwest::Method::POST, "/uploads")?;
        request = self.request_config.apply(request)?;
        request = request.header("repr-digest", self.repr_digest.as_str());
        if let Some(v) = &self.upload_complete {
            request = request.header("upload-complete", v.as_str());
        }
        if let Some(v) = &self.upload_draft_interop_version {
            request = request.header("upload-draft-interop-version", v.to_string());
        }
        if let Some(v) = &self.upload_length {
            request = request.header("upload-length", v.to_string());
        }
        request = request.header("x-immich-asset-data", self.x_immich_asset_data.as_str());
        let query = QueryParams {
            key: self.key.as_ref(),
            slug: self.slug.as_ref(),
        };
        request = request.query(&query);
        request = request
            .header(reqwest::header::CONTENT_TYPE, "application/octet-stream")
            .body(self.body);
        let raw_response = self.client.execute_stream("assets/uploads", request).await?;
        crate::UploadResponse::from_response(raw_response).await
    }
}

impl<'a> std::future::IntoFuture for StartUploadBuilder<'a> {
    type Output = Result<crate::UploadResponse, crate::Error>;
    type IntoFuture = crate::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

/// Fluent request builder for [`Uploads::upload_sidecar`].
#[derive(Clone)]
#[must_use = "request builders are lazy and do nothing unless awaited or sent"]
pub struct UploadSidecarBuilder<'a> {
    client: &'a crate::ImmichClient,
    request_config: crate::core::RequestConfig,
    id: UploadId,
    key: Option<String>,
    slug: Option<String>,
    body: bytes::Bytes,
}

impl std::fmt::Debug for UploadSidecarBuilder<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UploadSidecarBuilder")
            .field("client", &self.client)
            .field("request_config", &self.request_config)
            .field("id", &self.id)
            .field("key", &self.key.as_ref().map(|_| "[REDACTED]"))
            .field("slug", &self.slug.as_ref().map(|_| "[REDACTED]"))
            .field("body", &format_args!("{} bytes", self.body.len()))
            .finish()
    }
}

impl UploadSidecarBuilder<'_> {
    /// Overrides or sets the timeout for this specific request.
    pub fn timeout(mut self, timeout: std::time::Duration) -> Self {
        self.request_config.set_timeout(timeout);
        self
    }
    /// Adds a custom HTTP header to this specific request.
    ///
    /// Invalid header names or values are recorded and surfaced as [`Error::Validation`](crate::Error::Validation)
    /// when the request is sent.
    pub fn header(
        mut self,
        key: impl TryInto<reqwest::header::HeaderName>,
        value: impl TryInto<reqwest::header::HeaderValue>,
    ) -> Self {
        self.request_config.insert_header(key, value);
        self
    }
    /// Sets `key`.
    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }
    /// Sets or clears `key`.
    pub fn set_key(mut self, value: Option<String>) -> Self {
        self.key = value;
        self
    }
    /// Sets `slug`.
    pub fn slug(mut self, value: impl Into<String>) -> Self {
        self.slug = Some(value.into());
        self
    }
    /// Sets or clears `slug`.
    pub fn set_slug(mut self, value: Option<String>) -> Self {
        self.slug = value;
        self
    }
    /// Sends the HTTP request and awaits the server response.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`](crate::Error) if request validation fails, the API returns an HTTP 4xx/5xx status, or deserialization fails.
    pub async fn send(self) -> Result<(), crate::Error> {
        #[derive(serde::Serialize)]
        struct QueryParams<'b> {
            #[serde(rename = "key", skip_serializing_if = "Option::is_none")]
            key: Option<&'b String>,
            #[serde(rename = "slug", skip_serializing_if = "Option::is_none")]
            slug: Option<&'b String>,
        }
        tracing::trace!(
            module = "assets/uploads",
            method = "PUT",
            path = "/uploads/{id}/sidecar",
            "HTTP request"
        );
        let __seg_1 = self.id.to_string();
        let mut request = self.client.prepare_request_segments(
            reqwest::Method::PUT,
            &[
                crate::core::PathSegment::Static("uploads"),
                crate::core::PathSegment::Param(__seg_1.as_str()),
                crate::core::PathSegment::Static("sidecar"),
            ],
        )?;
        request = self.request_config.apply(request)?;
        let query = QueryParams {
            key: self.key.as_ref(),
            slug: self.slug.as_ref(),
        };
        request = request.query(&query);
        request = request
            .header(reqwest::header::CONTENT_TYPE, "application/xml")
            .body(self.body);
        self.client.execute_unit("assets/uploads", request).await?;
        Ok(())
    }
}

impl<'a> std::future::IntoFuture for UploadSidecarBuilder<'a> {
    type Output = Result<(), crate::Error>;
    type IntoFuture = crate::BoxFuture<'a, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}

/// Client handle for `Uploads` endpoints.
#[derive(Debug, Clone, Copy)]
pub struct Uploads<'a> {
    client: &'a crate::ImmichClient,
}

impl<'a> Uploads<'a> {
    #[inline]
    pub(crate) const fn new(client: &'a crate::ImmichClient) -> Self {
        Self { client }
    }
    /// Cancel an upload
    ///
    /// Cancels a resumable upload and removes the data received so far.
    ///
    /// ### Parameters
    ///
    /// | Name | Type | Required | Description |
    /// |------|------|:--------:|-------------|
    /// | `id` | `UploadId` | ✓ |  |
    /// | `key` | `String` |  |  |
    /// | `slug` | `String` |  |  |
    ///
    /// ### Responses
    ///
    /// | Code | Description |
    /// |------|-------------|
    /// | `204` | The upload was cancelled |
    ///
    /// # Errors
    /// Returns an [`Error`](crate::Error) if request validation fails, the server returns an error status, or deserialization fails.
    pub fn cancel_upload(&self, id: impl Into<UploadId>) -> CancelUploadBuilder<'a> {
        CancelUploadBuilder {
            client: self.client,
            request_config: crate::core::RequestConfig::default(),
            id: id.into(),
            key: None,
            slug: None,
        }
    }
    /// Get upload options
    ///
    /// Returns the limits for resumable uploads in the Upload-Limit header.
    ///
    /// ### Responses
    ///
    /// | Code | Description |
    /// |------|-------------|
    /// | `200` | The upload limits |
    ///
    /// **Returns:** `crate::UploadResponse`
    ///
    /// # Errors
    /// Returns an [`Error`](crate::Error) if request validation fails, the server returns an error status, or deserialization fails.
    pub fn get_upload_options(&self) -> GetUploadOptionsBuilder<'a> {
        GetUploadOptionsBuilder {
            client: self.client,
            request_config: crate::core::RequestConfig::default(),
        }
    }
    /// Get upload status
    ///
    /// Returns the offset of a resumable upload in the Upload-Offset header. HEAD returns the same headers.
    ///
    /// ### Parameters
    ///
    /// | Name | Type | Required | Description |
    /// |------|------|:--------:|-------------|
    /// | `id` | `UploadId` | ✓ |  |
    /// | `key` | `String` |  |  |
    /// | `slug` | `String` |  |  |
    ///
    /// ### Responses
    ///
    /// | Code | Description |
    /// |------|-------------|
    /// | `204` | The state of the upload |
    ///
    /// **Returns:** `crate::UploadResponse`
    ///
    /// # Errors
    /// Returns an [`Error`](crate::Error) if request validation fails, the server returns an error status, or deserialization fails.
    pub fn get_upload_status(&self, id: impl Into<UploadId>) -> GetUploadStatusBuilder<'a> {
        GetUploadStatusBuilder {
            client: self.client,
            request_config: crate::core::RequestConfig::default(),
            id: id.into(),
            key: None,
            slug: None,
        }
    }
    /// Resume an upload
    ///
    /// Appends data to a resumable upload at the offset in the Upload-Offset header.
    ///
    /// Requests are retried automatically, so a `409` can mean that the server already has this part, or its beginning. Call
    /// `get_upload_status` and continue from its `offset`.
    ///
    /// ### Parameters
    ///
    /// | Name | Type | Required | Description |
    /// |------|------|:--------:|-------------|
    /// | `id` | `UploadId` | ✓ |  |
    /// | `key` | `String` |  |  |
    /// | `slug` | `String` |  |  |
    /// | `upload_complete` | `String` | ✓ | Structured boolean indicating whether this request completes the file. |
    /// | `upload_length` | `i64` |  |  |
    /// | `upload_offset` | `i64` | ✓ | Non-negative byte offset indicating the starting position of the data in the request body within the entire file. |
    /// | `body` | `bytes::Bytes` | ✓ | `application/partial-upload` request body |
    ///
    /// ### Responses
    ///
    /// | Code | Description |
    /// |------|-------------|
    /// | `200` | The upload is complete, or was already complete |
    /// | `204` | The data was appended |
    /// | `409` | Upload-Offset does not match the offset of the upload |
    ///
    /// **Returns:** `crate::UploadResponse`
    ///
    /// # Errors
    /// Returns an [`Error`](crate::Error) if request validation fails, the server returns an error status, or deserialization fails.
    pub fn resume_upload(
        &self,
        id: impl Into<UploadId>,
        upload_complete: impl Into<String>,
        upload_offset: i64,
        body: impl Into<bytes::Bytes>,
    ) -> ResumeUploadBuilder<'a> {
        ResumeUploadBuilder {
            client: self.client,
            request_config: crate::core::RequestConfig::default(),
            id: id.into(),
            key: None,
            slug: None,
            upload_complete: upload_complete.into(),
            upload_length: None,
            upload_offset,
            body: body.into(),
        }
    }
    /// Start an upload
    ///
    /// Starts a resumable upload of an asset. The request can carry the whole file or only its first part.
    ///
    /// Immich marks the `/uploads` routes as alpha: they can change in any version. `ImmichClient::upload_asset` stays
    /// the normal way to upload a file.
    ///
    /// The two required headers are RFC 9651 dictionaries, sent as you write them:
    /// - `repr_digest` is `sha=:<base64>:`, the SHA-1 of the whole file, not of the part you send. The base64 encodes
    ///   the 20 bytes of the hash, not the hexadecimal text that `calculate_bytes_checksum` returns.
    /// - `x_immich_asset_data` needs `original-file-name`, `file-created-at` and `file-modified-at`. It also accepts
    ///   `is-favorite` (`?1` or `?0`), `visibility`, `live-photo-video-id` and `i-cloud-id`. Text values are quoted, for
    ///   example `live-photo-video-id="a1a2a3a4-b1b2-4c1c-8d1d-d1d2d3d4d5d6"`. A name that is not ASCII is
    ///   a display string, `%"..."`: each byte of its UTF-8 that is not printable ASCII, and each `%` and `"`, is
    ///   written `%` and two lower-case hexadecimal digits.
    ///
    /// To send the file in several parts, set `upload_complete("?0")` and `upload_length`, the size of the whole file.
    /// The answer has the `upload_id` that `resume_upload` takes.
    ///
    /// Interruptions and retries:
    /// - Keep the first part small and save the `upload_id`. If `start_upload` is interrupted, the ID is lost, and calling it
    ///   again for the same file restarts the upload from zero.
    /// - Requests are retried automatically, so a `409` from `resume_upload` can mean that the server already has the part, or
    ///   its beginning. Call `get_upload_status` and continue from its `offset`.
    /// - For the same reason, a `duplicate` status on the last part can be this same upload: the `id` of the asset is then the
    ///   `upload_id`.
    ///
    /// ```rust,no_run
    /// # async fn example(client: &immich_rs::ImmichClient, first_part: Vec<u8>) -> Result<(), immich_rs::Error> {
    /// // été.jpg
    /// let asset_data = concat!(
    ///     r#"original-file-name=%"%c3%a9t%c3%a9.jpg", "#,
    ///     r#"file-created-at="2024-07-14T09:30:00Z", "#,
    ///     r#"file-modified-at="2024-07-14T09:30:00Z", "#,
    ///     "is-favorite=?1",
    /// );
    /// let started = client
    ///     .assets()
    ///     .uploads()
    ///     .start_upload("sha=:qZk+NkcGgWq6PiVxeFDCbJzQ2J0=:", asset_data, first_part)
    ///     .upload_complete("?0")
    ///     .upload_length(8_000_000)
    ///     .await?;
    /// println!("{:?}", started.upload_id);
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// ### Parameters
    ///
    /// | Name | Type | Required | Description |
    /// |------|------|:--------:|-------------|
    /// | `key` | `String` |  |  |
    /// | `repr_digest` | `String` | ✓ | RFC 9651 structured dictionary containing an `sha` (bytesequence) checksum used to detect duplicate files and validate data integrity. |
    /// | `slug` | `String` |  |  |
    /// | `upload_complete` | `String` |  | Structured boolean indicating whether this request completes the file. |
    /// | `upload_draft_interop_version` | `i64` |  | Indicates the draft version of the RUFH protocol implemented by the client. Clients of the final RFC omit it. |
    /// | `upload_length` | `i64` |  |  |
    /// | `x_immich_asset_data` | `String` | ✓ | RFC 9651 structured dictionary with the keys of `UploadAssetData` |
    /// | `body` | `bytes::Bytes` | ✓ | `application/octet-stream` request body |
    ///
    /// ### Responses
    ///
    /// | Code | Description |
    /// |------|-------------|
    /// | `104` | Sent while the request body is received, when the request opts into resumption |
    /// | `200` | The upload is complete, or the file is a duplicate |
    /// | `201` | The upload was created and is incomplete |
    ///
    /// **Returns:** `crate::UploadResponse`
    ///
    /// # Errors
    /// Returns an [`Error`](crate::Error) if request validation fails, the server returns an error status, or deserialization fails.
    pub fn start_upload(
        &self,
        repr_digest: impl Into<String>,
        x_immich_asset_data: impl Into<String>,
        body: impl Into<bytes::Bytes>,
    ) -> StartUploadBuilder<'a> {
        StartUploadBuilder {
            client: self.client,
            request_config: crate::core::RequestConfig::default(),
            key: None,
            repr_digest: repr_digest.into(),
            slug: None,
            upload_complete: None,
            upload_draft_interop_version: None,
            upload_length: None,
            x_immich_asset_data: x_immich_asset_data.into(),
            body: body.into(),
        }
    }
    /// Upload a sidecar
    ///
    /// Stores an XMP sidecar for an incomplete upload, to be attached to the asset when it completes.
    ///
    /// ### Parameters
    ///
    /// | Name | Type | Required | Description |
    /// |------|------|:--------:|-------------|
    /// | `id` | `UploadId` | ✓ |  |
    /// | `key` | `String` |  |  |
    /// | `slug` | `String` |  |  |
    /// | `body` | `bytes::Bytes` | ✓ | `application/xml` request body |
    ///
    /// ### Responses
    ///
    /// | Code | Description |
    /// |------|-------------|
    /// | `204` | The sidecar was stored |
    ///
    /// # Errors
    /// Returns an [`Error`](crate::Error) if request validation fails, the server returns an error status, or deserialization fails.
    pub fn upload_sidecar(&self, id: impl Into<UploadId>, body: impl Into<bytes::Bytes>) -> UploadSidecarBuilder<'a> {
        UploadSidecarBuilder {
            client: self.client,
            request_config: crate::core::RequestConfig::default(),
            id: id.into(),
            key: None,
            slug: None,
            body: body.into(),
        }
    }
}

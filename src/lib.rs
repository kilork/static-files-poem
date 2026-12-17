//! [`poem`] endpoint for [`static-files`](https://docs.rs/static-files/0.3.3/static_files/) embedded resources.
//!
//! # Compatibility
//!
//! Incompatible `static-files` releases are supported through additive Cargo
//! features (`static-files-02`, `static-files-03`, ...). The crate version
//! tracks the supported [`poem`] major/minor line.

mod compat;

use std::{future::Future, sync::Arc};

use poem::{
    http::{header, Method, StatusCode},
    Body, Request, Response,
};

pub use compat::{
    decide_response, if_match_matches, if_none_match_matches, normalize_path, resolve_resource,
    DefaultResourceFiles, PathError, ResourceFile, ResourceFilesCollection, ResponseDecision,
    INDEX_HTML, METHOD_NOT_ALLOWED_BODY, NOT_FOUND_BODY,
};

/// [`poem`] endpoint serving embedded static resources.
pub struct ResourceFiles<C = DefaultResourceFiles> {
    path: String,
    files: Arc<C>,
    resolve_defaults: bool,
    not_found_resolves_to: Option<String>,
}

impl<C> Clone for ResourceFiles<C> {
    fn clone(&self) -> Self {
        Self {
            path: self.path.clone(),
            files: Arc::clone(&self.files),
            resolve_defaults: self.resolve_defaults,
            not_found_resolves_to: self.not_found_resolves_to.clone(),
        }
    }
}

impl<C> ResourceFiles<C> {
    /// Creates an endpoint mounted at `path` (for example `/` or `/static`).
    #[must_use]
    pub fn new(path: &str, files: C) -> Self {
        Self {
            path: path.trim_end_matches('/').to_string(),
            files: Arc::new(files),
            resolve_defaults: true,
            not_found_resolves_to: None,
        }
    }

    /// Disables resolving `.../` to `.../index.html`.
    #[must_use]
    pub fn do_not_resolve_defaults(mut self) -> Self {
        self.resolve_defaults = false;
        self
    }

    /// Resolves missing resources to `path`.
    #[must_use]
    pub fn resolve_not_found_to<S: Into<String>>(mut self, path: S) -> Self {
        self.not_found_resolves_to = Some(path.into());
        self
    }

    /// Resolves missing resources to `index.html`.
    #[must_use]
    pub fn resolve_not_found_to_root(self) -> Self {
        self.resolve_not_found_to(INDEX_HTML)
    }
}

impl<C> ResourceFiles<C>
where
    C: ResourceFilesCollection,
{
    fn relative_path<'a>(&self, request_path: &'a str) -> Option<&'a str> {
        if self.path.is_empty() {
            return Some(request_path);
        }
        if request_path == self.path {
            return Some("/");
        }
        let rest = request_path.strip_prefix(&self.path)?;
        rest.starts_with('/').then_some(rest)
    }

    fn handle(&self, req: &Request) -> Response {
        let head = *req.method() == Method::HEAD;
        if *req.method() != Method::GET && !head {
            return build_response(
                StatusCode::METHOD_NOT_ALLOWED,
                if head { &[] } else { METHOD_NOT_ALLOWED_BODY },
                Some("text/plain"),
                None,
                Some(("allow", "GET, HEAD")),
            );
        }

        let Some(request_path) = self.relative_path(req.uri().path()) else {
            return not_found(head);
        };
        let if_match = req.header(header::IF_MATCH.as_str());
        let if_none_match = req.header(header::IF_NONE_MATCH.as_str());

        match resolve_resource(
            self.files.as_ref(),
            request_path,
            self.resolve_defaults,
            self.not_found_resolves_to.as_deref(),
        ) {
            Ok(Some(resource)) => {
                let decision = decide_response(resource, if_match, if_none_match);
                let body = if head { &[] } else { decision.body };
                let status = StatusCode::from_u16(decision.status).unwrap_or(StatusCode::OK);
                build_response(
                    status,
                    body,
                    Some(decision.content_type),
                    Some(decision.etag.as_str()),
                    None,
                )
            }
            Ok(None) => not_found(head),
            Err(_) => build_response(
                StatusCode::BAD_REQUEST,
                if head { &[] } else { b"Bad request" },
                Some("text/plain"),
                None,
                None,
            ),
        }
    }
}

fn not_found(head: bool) -> Response {
    build_response(
        StatusCode::NOT_FOUND,
        if head { &[] } else { NOT_FOUND_BODY },
        Some("text/plain"),
        None,
        None,
    )
}

fn build_response(
    status: StatusCode,
    body: &'static [u8],
    content_type: Option<&str>,
    etag: Option<&str>,
    extra_header: Option<(&'static str, &'static str)>,
) -> Response {
    let mut builder = Response::builder().status(status);
    if let Some(content_type) = content_type {
        builder = builder.content_type(content_type);
    }
    if let Some(etag) = etag {
        builder = builder.header("etag", etag);
    }
    if let Some((name, value)) = extra_header {
        builder = builder.header(name, value);
    }
    builder.body(Body::from(body))
}

impl<C> poem::Endpoint for ResourceFiles<C>
where
    C: ResourceFilesCollection + Send + Sync + 'static,
{
    type Output = Response;

    fn call(&self, req: Request) -> impl Future<Output = poem::Result<Self::Output>> + Send {
        let response = self.handle(&req);
        std::future::ready(Ok(response))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use poem::{test::TestClient, Route};

    #[cfg(all(feature = "static-files-02", not(feature = "static-files-03")))]
    use static_files_02::Resource;
    #[cfg(feature = "static-files-03")]
    use static_files_03::Resource;

    fn files() -> DefaultResourceFiles {
        let mut files = DefaultResourceFiles::new();
        files.insert(
            "index.html",
            Resource {
                data: b"<h1>Hello</h1>",
                modified: 7,
                mime_type: "text/html",
            },
        );
        files
    }

    #[tokio::test]
    async fn serves_root_and_rejects_methods() {
        let app = Route::new().at("/", ResourceFiles::new("/", files()));
        let client = TestClient::new(app);
        let response = client.get("/").send().await;
        response.assert_status_is_ok();
        assert_eq!(response.0.header("content-type"), Some("text/html"));
        assert_eq!(response.0.header("etag"), Some("\"e:7\""));

        let post = client.post("/").send().await;
        post.assert_status(StatusCode::METHOD_NOT_ALLOWED);
    }
}

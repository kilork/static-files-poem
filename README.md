# static-files-poem

[Poem](https://docs.rs/poem/3.1/poem/) endpoint integration for embedding and serving [`static-files`](https://docs.rs/static-files/0.3.3/static_files/) resources.

## Features

- Compile-time embedded assets via `static-files` and `build.rs`.
- Implements [`poem::Endpoint`](https://docs.rs/poem/3.1/poem/trait.Endpoint.html) for direct use in [`poem::Route`](https://docs.rs/poem/3.1/poem/struct.Route.html).
- ETag/conditional request handling, `GET`/`HEAD`, index resolution, and SPA fallback.
- Explicit `static-files` 0.2/0.3 compatibility features.

## Installation

```toml
[dependencies]
poem = "3.1"
static-files = "0.3.3"
static-files-poem = "3.1"

[build-dependencies]
static-files = "0.3.3"
```

Legacy compatibility build:

```toml
static-files-poem = { version = "3.1", default-features = false, features = ["static-files-02"] }
```

## Quick start

Add `build.rs`:

```rust, no_run
use static_files::resource_dir;

fn main() -> std::io::Result<()> {
    resource_dir("./static").build()
}
```

Serve resources from `src/main.rs`:

```rust, ignore
use poem::{listener::TcpListener, Route, Server};
use static_files_poem::ResourceFiles;

include!(concat!(env!("OUT_DIR"), "/generated.rs"));

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    let app = Route::new().at(
        "/*",
        ResourceFiles::new("/", generate()).resolve_not_found_to_root(),
    );
    Server::new(TcpListener::bind("127.0.0.1:8080"))
        .run(app)
        .await
}
```

## Runnable example

The complete demo is in [`examples/demo`](https://github.com/kilork/static-files-poem/tree/main/examples/demo):

```bash
cd examples/demo
cargo run
```

It listens on `http://127.0.0.1:8080` (override with `BIND`):

```bash
curl -i http://127.0.0.1:8080/
curl -i http://127.0.0.1:8080/app.js
curl -i http://127.0.0.1:8080/missing-page   # SPA fallback
curl -i -X POST http://127.0.0.1:8080/       # 405 Method Not Allowed
```

## Configuration and behavior

- `ResourceFiles::new(path, generate())` mounts resources at `path`.
- `.do_not_resolve_defaults()` disables directory-to-`index.html` resolution.
- `.resolve_not_found_to("app.html")` or `.resolve_not_found_to_root()` adds SPA fallback.
- Responses include `ETag` and `Content-Type`; conditional requests return `304`/`412`.
- Unsupported methods return `405` with `Allow: GET, HEAD`; invalid paths return `400`.

## Version compatibility

- Crate version tracks the [`poem`](https://docs.rs/poem/3.1/poem/) line (`3.1.x` for [`poem`](https://docs.rs/poem/3.1/poem/) `3.1.x`).
- Default feature: `static-files-03`; optional legacy feature: `static-files-02`.
- Adding a new incompatible `static-files` line is additive; changing the default or removing a supported line is a breaking version change.

## License

Dual-licensed under `MIT` or the [Unlicense](http://unlicense.org/).

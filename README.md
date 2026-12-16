# static-files-poem

Poem endpoint for embedding `static-files` resources.

## Usage

```toml
[dependencies]
poem = "3.1"
static-files = "0.3.1"
static-files-poem = "3.1"

[build-dependencies]
static-files = "0.3.1"
```

```rust, ignore
use poem::Route;
use static_files_poem::ResourceFiles;

include!(concat!(env!("OUT_DIR"), "/generated.rs"));

let app = Route::new().at("/*", ResourceFiles::new("/", generate()));
```

## Version compatibility

- Crate version tracks the `poem` line (`3.1.x` for `poem` `3.1.x`).
- `static-files` API lines are separate Cargo features: default `static-files-03`, optional legacy `static-files-02`.
- Adding a new `static-files` compatibility line is an additive feature; changing the default or removing a line is a breaking version change.
- Supports `do_not_resolve_defaults()`, `resolve_not_found_to(...)`, and `resolve_not_found_to_root()` with ETag/conditional request handling.

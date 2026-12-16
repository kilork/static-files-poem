use poem::{listener::TcpListener, Route, Server};
use static_files_poem::ResourceFiles;

include!(concat!(env!("OUT_DIR"), "/generated.rs"));

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    let bind = std::env::var("BIND").unwrap_or_else(|_| "127.0.0.1:8080".to_string());
    let app = Route::new().at(
        "/*",
        ResourceFiles::new("/", generate()).resolve_not_found_to_root(),
    );
    println!("Listening on http://{bind}");
    Server::new(TcpListener::bind(bind)).run(app).await
}

mod config;
mod handler;
mod router;
mod services;
mod utils;

use config::Config;

#[tokio::main]
async fn main() {
    let config = Config::from_env();
    let addr = config.bind_addr();

    let app = router::create_router();
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .unwrap_or_else(|err| panic!("failed to bind {addr}: {err}"));

    println!("listening on http://{addr}");

    axum::serve(listener, app)
        .await
        .unwrap_or_else(|err| panic!("server error: {err}"));
}

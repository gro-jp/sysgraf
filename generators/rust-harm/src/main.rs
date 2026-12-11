#[tokio::main]
async fn main() {
    let port = std::env::var("PORT")
        .unwrap_or_else(|_| "3001".to_owned())
        .parse::<u16>()
        .expect("PORT must be a valid port number");
    let listener = tokio::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, port))
        .await
        .expect("Unable to bind the local server");
    eprintln!("Open http://127.0.0.1:{port}");
    axum::serve(listener, sysgraf_generated::router())
        .await
        .expect("Server stopped");
}

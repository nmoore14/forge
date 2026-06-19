#[tokio::main]
async fn main() {
    if let Err(error) = forge_cli::run(std::env::args().skip(1)).await {
        eprintln!("{error}");
        std::process::exit(1);
    }
}

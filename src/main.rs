mod app_state;
mod cli;
mod item;

#[tokio::main]
async fn main() -> std::process::ExitCode {
    cli::main().await
}

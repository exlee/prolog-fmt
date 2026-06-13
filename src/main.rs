mod app_state;
mod cli;
mod item;
mod render;

#[tokio::main]
async fn main() -> std::process::ExitCode {
    cli::main().await
}

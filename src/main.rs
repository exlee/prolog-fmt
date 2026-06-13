mod app_state;
mod cli;
mod formatter;
mod item;

#[tokio::main]
async fn main() -> std::process::ExitCode {
    cli::main().await
}

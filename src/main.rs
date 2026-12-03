use tracing_subscriber::EnvFilter;

use clap::Parser;
use ffuf_rust::cli::CliArgs;
use ffuf_rust::fuzzer::Fuzzer;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("warn"));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .init();

    let args = CliArgs::parse();

    if args.version {
        println!("ffuf-rust {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }

    let fuzzer = Fuzzer::new(args)?;
    fuzzer.run().await?;

    Ok(())
}

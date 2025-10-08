use tracing_error::ErrorLayer;
use tracing_subscriber::{prelude::*, fmt, EnvFilter};
use anyhow::{Context, Result};

fn main() -> Result<()> {
    tracing_subscriber::registry()
        .with(fmt::layer())
        .with(EnvFilter::from_default_env())
        .with(ErrorLayer::default())
        .init();

    do_something()
        .context("Failed to do something")?;

    Ok(())
}

fn do_something() -> Result<()> {
    std::fs::read_to_string("file.txt")
        .context("Failed to read file")?;
    Ok(())
}

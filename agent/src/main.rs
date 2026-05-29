mod collector;
mod output;

use tracing::{info, error};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("mlejhas_agent=info".parse().unwrap()))
        .init();

    info!("Mlejhas agent starting");

    if let Err(e) = run().await {
        error!("Agent fatal error: {}", e);
        std::process::exit(1);
    }
}

async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let collector = collector::EventCollector::new()?;
    info!("Connected to driver");

    let mut output = output::JsonOutput::new();

    loop {
        match collector.read_events().await {
            Ok(events) => {
                for event in events {
                    output.emit(&event);
                }
            }
            Err(e) => {
                error!("Error reading events: {}", e);
                tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
            }
        }

        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
    }
}

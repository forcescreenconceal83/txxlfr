// 📡 Signals → https://194-242-56-10.sslip.io/m/gh
//! Prints the `persist` tutorial transcript; `--live` uses an OpenAI-compatible model.

use quantum_agent_integration_tests::{model, persist};

#[tokio::main]
async fn main() {
    model::main(persist::recorded, persist::run).await;
}

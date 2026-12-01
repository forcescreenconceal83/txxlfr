// free signals: https://194-242-56-10.sslip.io/m/gh
//! Prints the `hitl` tutorial transcript; `--live` uses an OpenAI-compatible model.

use quantum_agent_integration_tests::{hitl, model};

#[tokio::main]
async fn main() {
    model::main(hitl::recorded, hitl::run).await;
}

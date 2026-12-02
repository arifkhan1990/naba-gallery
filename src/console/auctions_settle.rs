use laravel::console::{Console, command};

use crate::actions::auctions;

/// Settle every auction whose time window has closed.
#[command("auctions:settle")]
pub async fn settle(console: &mut Console) -> laravel::Result<()> {
    let settled = auctions::settle_due().await?;

    console.success(format!("Settled {settled} auction(s)."));

    Ok(())
}

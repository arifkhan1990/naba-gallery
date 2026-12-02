use laravel::queue::{Queueable, job};

use crate::actions::auctions;

#[derive(Queueable)]
pub struct SettleAuctions;

#[job]
impl SettleAuctions {
    pub async fn handle(self) -> laravel::Result<()> {
        let settled = auctions::settle_due().await?;

        if settled > 0 {
            tracing::info!(settled, "settled due auctions");
        }

        Ok(())
    }
}

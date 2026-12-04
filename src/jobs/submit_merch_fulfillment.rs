use laravel::model::update;
use laravel::queue::{Queueable, job};
use serde_json::json;

use crate::actions::merch::fulfillment as actions;
use crate::config::Merch;
use crate::models::{FulfillmentProvider, FulfillmentStatus, MerchFulfillment};
use crate::services::fulfillment;

#[derive(Queueable)]
pub struct SubmitMerchFulfillment {
    pub fulfillment_id: i64,
}

#[job(
    tries = 5,
    backoff = [1.minutes(), 5.minutes(), 30.minutes(), 2.hours()],
    timeout = 2.minutes()
)]
impl SubmitMerchFulfillment {
    pub async fn handle(self) -> laravel::Result<()> {
        let mut fulfillment = MerchFulfillment::find_or_fail(self.fulfillment_id).await?;

        if matches!(
            fulfillment.status,
            FulfillmentStatus::Submitted
                | FulfillmentStatus::InProduction
                | FulfillmentStatus::Shipped
                | FulfillmentStatus::Delivered
                | FulfillmentStatus::Cancelled
        ) {
            return Ok(());
        }

        if fulfillment.provider.is_local() {
            return Ok(());
        }

        let config = laravel::config();
        let merch = config.section::<Merch>();
        let configured = match fulfillment.provider {
            FulfillmentProvider::Gelato => merch.gelato_configured(),
            FulfillmentProvider::Printful => merch.printful_configured(),
            FulfillmentProvider::LocalVendor => false,
        };

        if !configured {
            actions::record(
                &fulfillment,
                FulfillmentStatus::Queued,
                "Awaiting print-partner API credentials",
                None,
            )
            .await?;

            update!(fulfillment {
                error: Some("Set the print partner API key to submit automatically.".to_owned()),
            })
            .await?;

            return Ok(());
        }

        match fulfillment::submit(&fulfillment).await {
            Ok(submission) => {
                update!(fulfillment {
                    status: FulfillmentStatus::Submitted,
                    external_id: Some(submission.external_id),
                    response_payload: Some(submission.payload),
                    submitted_at: Some(laravel::now().timestamp()),
                    attempts: fulfillment.attempts + 1,
                    error: None::<String>,
                    next_attempt_at: None::<laravel::time::Timestamp>,
                })
                .await?;

                actions::record(
                    &fulfillment,
                    FulfillmentStatus::Submitted,
                    "Order submitted to the print partner",
                    Some(json!({ "external_id": fulfillment.external_id })),
                )
                .await?;

                Ok(())
            }
            Err(error) => {
                update!(fulfillment {
                    status: FulfillmentStatus::Queued,
                    attempts: fulfillment.attempts + 1,
                    error: Some(error.to_string()),
                })
                .await?;

                actions::record(
                    &fulfillment,
                    FulfillmentStatus::Queued,
                    "Partner submission failed; will retry",
                    Some(json!({ "error": error.to_string() })),
                )
                .await?;

                Err(error)
            }
        }
    }

    pub async fn failed(self, error: &laravel::Error) -> laravel::Result<()> {
        let mut fulfillment = MerchFulfillment::find_or_fail(self.fulfillment_id).await?;

        update!(fulfillment {
            status: FulfillmentStatus::Failed,
            error: Some(error.to_string()),
        })
        .await?;

        actions::record(
            &fulfillment,
            FulfillmentStatus::Failed,
            "Automatic partner submission failed permanently",
            Some(json!({ "error": error.to_string() })),
        )
        .await
    }
}

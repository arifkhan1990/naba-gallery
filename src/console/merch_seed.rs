use laravel::console::{Console, command};

/// Create the starter print-on-demand catalogue and the Dhaka print partner.
#[command("merch:seed")]
async fn merch_seed(console: &mut Console) -> laravel::Result<()> {
    let created = crate::actions::merch::catalog::seed().await?;

    console.line(format!("Merch catalogue ready. {created} new products created."));

    Ok(())
}

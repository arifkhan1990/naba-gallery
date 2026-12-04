use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{KycProfile, KycStatus};

pub async fn index() -> laravel::Result<Page> {
    head::merge(Head::new().title("Identity reviews"));

    let pending = KycProfile::query()
        .filter(KycProfile::status.eq(KycStatus::Pending))
        .with(KycProfile::user)
        .order_by(KycProfile::submitted_at)
        .get()
        .await?;
    let recent = KycProfile::query()
        .filter(KycProfile::status.ne(KycStatus::Pending))
        .with(KycProfile::user)
        .order_by(KycProfile::reviewed_at.desc())
        .limit(40)
        .get()
        .await?;

    Ok(inertia::render("Admin/Kyc", props! { pending, recent }))
}

#[laravel::input]
#[validate(authenticated)]
pub struct ReviewKyc {
    #[validate(required, one_of("verified", "rejected"))]
    pub status: String,
    #[validate(max_length(1000))]
    pub admin_note: Option<String>,
}

pub async fn update_profile(kyc_profile: KycProfile, Valid(input): Valid<ReviewKyc>) -> laravel::Result<Redirect> {
    let mut profile = kyc_profile;
    let status = if input.status == "verified" {
        KycStatus::Verified
    } else {
        KycStatus::Rejected
    };

    update!(profile {
        status,
        admin_note: input
            .admin_note
            .as_deref()
            .map(str::trim)
            .filter(|note| !note.is_empty())
            .map(str::to_owned),
        reviewed_at: Some(laravel::now().timestamp()),
    })
    .await?;

    inertia::flash("toast", "Identity review saved.")?;

    Ok(Redirect::back())
}

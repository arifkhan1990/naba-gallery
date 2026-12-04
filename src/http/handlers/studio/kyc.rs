use laravel::auth::Authenticated;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::models::{KycProfile, KycStatus, User};

pub async fn show(user: Authenticated<User>) -> laravel::Result<Page> {
    head::merge(Head::new().title("Identity verification"));

    let profile = KycProfile::query()
        .filter(KycProfile::user_id.eq(user.id))
        .first()
        .await?;
    let config = laravel::config();
    let money = config.section::<crate::config::Money>();

    Ok(inertia::render(
        "Studio/Kyc",
        props! {
            profile,
            kyc_required => money.kyc_required(),
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct SubmitKyc {
    #[validate(required, min_length(3), max_length(180))]
    pub legal_name: String,
    #[validate(required, min_length(10), max_length(10))]
    pub date_of_birth: String,
    #[validate(required, min_length(6), max_length(500))]
    pub address_line: String,
    #[validate(required, min_length(2), max_length(120))]
    pub city: String,
    #[validate(required, min_length(2), max_length(80))]
    pub country: String,
    #[validate(required, one_of("nid", "passport"))]
    pub id_type: String,
    #[validate(required, min_length(6), max_length(60))]
    pub id_number: String,
}

pub async fn store(user: Authenticated<User>, Valid(input): Valid<SubmitKyc>) -> laravel::Result<Redirect> {
    let existing = KycProfile::query()
        .filter(KycProfile::user_id.eq(user.id))
        .first()
        .await?;

    if let Some(profile) = &existing
        && matches!(profile.status, KycStatus::Pending | KycStatus::Verified)
    {
        return Err(laravel::validation::InvalidInput::new()
            .with(
                "kyc",
                if profile.status == KycStatus::Verified {
                    "Your identity is already verified."
                } else {
                    "Your verification is already under review."
                },
            )
            .into());
    }

    match existing {
        Some(mut profile) => {
            update!(profile {
                legal_name: input.legal_name.trim(),
                date_of_birth: input.date_of_birth.trim(),
                address_line: input.address_line.trim(),
                city: input.city.trim(),
                country: input.country.trim(),
                id_type: input.id_type,
                id_number: input.id_number.trim(),
                status: KycStatus::Pending,
                admin_note: None::<String>,
                submitted_at: laravel::now(),
                reviewed_at: None::<Timestamp>,
            })
            .await?;
        }
        None => {
            create!(KycProfile {
                user_id: user.id,
                legal_name: input.legal_name.trim(),
                date_of_birth: input.date_of_birth.trim(),
                address_line: input.address_line.trim(),
                city: input.city.trim(),
                country: input.country.trim(),
                id_type: input.id_type,
                id_number: input.id_number.trim(),
                status: KycStatus::Pending,
                admin_note: None::<String>,
                submitted_at: laravel::now(),
                reviewed_at: None::<Timestamp>,
            })
            .await?;
        }
    }

    inertia::flash("toast", "Identity details submitted for review.")?;

    Ok(Redirect::back())
}

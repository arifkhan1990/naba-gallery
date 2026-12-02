use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Exhibition, ExhibitionMember, ExhibitionMemberStatus, ExhibitionRole, User};
use crate::services::otp;

#[laravel::input]
#[validate(authenticated)]
pub struct InviteExhibitor {
    #[validate(required, min_length(3), max_length(255))]
    pub identifier: String,
}

pub async fn store(
    exhibition: Exhibition,
    user: Authenticated<User>,
    Valid(input): Valid<InviteExhibitor>,
) -> laravel::Result<Redirect> {
    laravel::abort_unless(exhibition.user_id == user.id || user.is_admin, 404)?;

    let Some(identifier) = otp::normalize(&input.identifier) else {
        return Err(laravel::validation::InvalidInput::new()
            .with("identifier", "Enter a valid email address or phone number.")
            .into());
    };

    let invited_user = otp::find_user(&identifier).await?;

    let mut existing = ExhibitionMember::query().filter(ExhibitionMember::exhibition_id.eq(exhibition.id));

    existing = match &invited_user {
        Some(invited) => existing.filter(ExhibitionMember::user_id.eq(invited.id)),
        None => existing.filter(ExhibitionMember::invited_identifier.eq(&identifier.value)),
    };

    if existing.exists().await? {
        return Err(laravel::validation::InvalidInput::new()
            .with("identifier", "That person is already part of this exhibition.")
            .into());
    }

    let token = laravel::str::random(48);

    create!(ExhibitionMember {
        exhibition_id: exhibition.id,
        user_id: invited_user.as_ref().map(|invited| invited.id),
        role: ExhibitionRole::Exhibitor,
        status: ExhibitionMemberStatus::Invited,
        invited_by_id: Some(user.id),
        invited_identifier: Some(identifier.value.clone()),
        invite_token: Some(token.clone()),
        accepted_at: None::<laravel::time::Timestamp>,
    })
    .await?;

    deliver_invite(&identifier, &token, &exhibition, &user).await?;

    inertia::flash("toast", "Invitation sent.")?;

    Ok(Redirect::back())
}

pub async fn destroy(
    exhibition: Exhibition,
    member: ExhibitionMember,
    user: Authenticated<User>,
) -> laravel::Result<Redirect> {
    laravel::abort_unless(member.exhibition_id == exhibition.id, 404)?;

    let is_host = exhibition.user_id == user.id || user.is_admin;
    let is_self = member.user_id == Some(user.id) && !matches!(member.role, ExhibitionRole::Host);

    laravel::abort_unless(is_host || is_self, 404)?;
    laravel::abort_unless(!matches!(member.role, ExhibitionRole::Host), 404)?;

    member.delete().await?;

    inertia::flash("toast", "Exhibitor removed.")?;

    Ok(Redirect::back())
}

async fn deliver_invite(
    identifier: &otp::Identifier,
    token: &str,
    exhibition: &Exhibition,
    host: &User,
) -> laravel::Result<()> {
    let app_url = laravel::config().app.url.trim_end_matches('/').to_owned();
    let link = format!("{app_url}/exhibitions/invitations/{token}");
    let message = format!(
        "{} invited you to exhibit in “{}” on Naba Gallery.\n\nAccept the invitation: {link}",
        host.name, exhibition.title
    );

    match identifier.channel {
        crate::models::OtpChannel::Email => {
            laravel::mail::to(&identifier.value)
                .send(
                    laravel::mail::Message::new()
                        .subject(format!("Exhibition invitation: {}", exhibition.title))
                        .text(message),
                )
                .await?;
        }
        crate::models::OtpChannel::Sms => {
            laravel::sms::to(&identifier.value)
                .send(format!(
                    "{} invited you to exhibit in \"{}\": {link}",
                    host.name, exhibition.title
                ))
                .await?;
        }
    }

    Ok(())
}

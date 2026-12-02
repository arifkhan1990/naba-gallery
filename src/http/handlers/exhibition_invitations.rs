use laravel::auth::Authenticated;
use laravel::head::{self, Head, Robots};
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{ExhibitionMember, ExhibitionMemberStatus, User};

pub async fn show(Params(token): Params<String>, user: Authenticated<User>) -> laravel::Result<Page> {
    let member = invitation(&token).await?;

    if member.status == ExhibitionMemberStatus::Active && member.user_id == Some(user.id) {
        let exhibition = (*member.exhibition).clone();
        let host_name = host_name(&member);

        return Ok(inertia::render(
            "Exhibitions/Invitation",
            props! { member, exhibition, host_name, token, accepted => true },
        ));
    }

    laravel::abort_unless(matches!(member.status, ExhibitionMemberStatus::Invited), 404)?;
    laravel::abort_unless(can_accept(&member, &user), 403)?;

    head::merge(Head::new().title("Exhibition invitation").robots(Robots::None));

    let exhibition = (*member.exhibition).clone();
    let host_name = host_name(&member);

    Ok(inertia::render(
        "Exhibitions/Invitation",
        props! { member, exhibition, host_name, token, accepted => false },
    ))
}

pub async fn store(Params(token): Params<String>, user: Authenticated<User>) -> laravel::Result<Redirect> {
    let member = invitation(&token).await?;

    if member.status == ExhibitionMemberStatus::Active && member.user_id == Some(user.id) {
        return Ok(Redirect::to(format!("/exhibitions/{}", member.exhibition.slug)));
    }

    laravel::abort_unless(matches!(member.status, ExhibitionMemberStatus::Invited), 404)?;
    laravel::abort_unless(can_accept(&member, &user), 403)?;

    let mut member = member;
    update!(member {
        user_id: Some(user.id),
        status: ExhibitionMemberStatus::Active,
        accepted_at: Some(laravel::now()),
    })
    .await?;

    inertia::flash("toast", format!("You joined “{}”.", member.exhibition.title))?;

    Ok(Redirect::to(format!("/exhibitions/{}", member.exhibition.slug)))
}

async fn invitation(token: &str) -> laravel::Result<ExhibitionMember> {
    ExhibitionMember::query()
        .filter(ExhibitionMember::invite_token.eq(token))
        .with((ExhibitionMember::exhibition, ExhibitionMember::invited_by))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("This invitation link is no longer valid."))
}

fn host_name(member: &ExhibitionMember) -> String {
    member
        .invited_by
        .as_ref()
        .map(|host| host.name.clone())
        .unwrap_or_else(|| "A Naba Gallery host".to_owned())
}

fn can_accept(member: &ExhibitionMember, user: &User) -> bool {
    if user.is_admin || member.user_id == Some(user.id) {
        return true;
    }

    let Some(identifier) = member.invited_identifier.as_deref() else {
        return false;
    };

    user.email.as_deref() == Some(identifier) || user.phone.as_deref() == Some(identifier)
}

use laravel::mail::{self, Message};
use laravel::sms;
use laravel::testing::prelude::*;

use app::models::{Collection, Favorite, Photo, TermsAcceptance, User, Wallet};

fn six_digit_code(text: &str) -> String {
    let bytes = text.as_bytes();

    for window in bytes.windows(6) {
        if window.iter().all(u8::is_ascii_digit) {
            return String::from_utf8_lossy(window).into_owned();
        }
    }

    panic!("no six-digit code in the email body: {text}");
}

#[laravel::test]
async fn a_new_user_can_sign_in_with_an_email_code(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    let sent = app
        .post("/login")
        .form([("identifier", "Collector@Example.com"), ("accepted_terms", "1")])
        .await;
    sent.assert_redirect_to("/login/verify");
    mail.assert_sent_times::<Message>(1);

    let email = mail.sent::<Message>().remove(0);
    assert_eq!(email.to()[0].email(), "collector@example.com");
    let code = six_digit_code(email.text().expect("the sign-in email has a text body"));

    let verified = app
        .post("/login/verify")
        .with_cookies_from(&sent)
        .form([("code", code.as_str()), ("name", "Nadia Collector")])
        .await;
    verified.assert_redirect_to("/studio");

    let user = User::first_where(User::email.eq("collector@example.com"))
        .await?
        .expect("the first sign-in creates the user");

    assert_eq!(user.name, "Nadia Collector");
    assert!(user.email_verified_at.is_some());
    assert!(Wallet::query().filter(Wallet::user_id.eq(user.id)).exists().await?);

    let acceptance = TermsAcceptance::first_where(TermsAcceptance::user_id.eq(user.id))
        .await?
        .expect("the sign-in records acceptance of the terms");
    assert_eq!(acceptance.terms_version, "1.0");

    app.get("/studio")
        .with_cookies_from(&verified)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Studio/Dashboard");

    Ok(())
}

#[laravel::test]
async fn a_user_can_sign_in_with_a_phone_code(app: Application) -> laravel::Result<()> {
    let sms = sms::fake();

    let sent = app
        .post("/login")
        .form([("identifier", "01712 345678"), ("accepted_terms", "1")])
        .await;
    sent.assert_redirect_to("/login/verify");
    sms.assert_sent_times(1);

    let message = sms.sent().remove(0);
    assert_eq!(message.to().as_str(), "+8801712345678");
    let code = six_digit_code(message.text());

    app.post("/login/verify")
        .with_cookies_from(&sent)
        .form([("code", code.as_str())])
        .await
        .assert_redirect_to("/studio");

    let user = User::first_where(User::phone.eq("+8801712345678"))
        .await?
        .expect("phone sign-in creates a user without an email");

    assert!(user.email.is_none());
    assert!(user.phone_verified_at.is_some());

    Ok(())
}

#[laravel::test]
async fn a_wrong_email_code_is_rejected(app: Application) -> laravel::Result<()> {
    let _mail = mail::fake();

    let sent = app
        .post("/login")
        .form([("identifier", "wrong@example.com"), ("accepted_terms", "1")])
        .await;

    app.post("/login/verify")
        .with_cookies_from(&sent)
        .form([("code", "000000")])
        .await
        .assert_invalid(&["code"]);

    app.assert_database_count("users", 0).await;

    Ok(())
}

#[laravel::test]
async fn signing_in_requires_accepting_the_terms(app: Application) -> laravel::Result<()> {
    let _mail = mail::fake();

    app.post("/login")
        .form([("identifier", "no-terms@example.com")])
        .await
        .assert_invalid(&["accepted_terms"]);

    app.assert_database_count("users", 0).await;

    Ok(())
}

#[laravel::test]
async fn signing_in_claims_guest_favorites_and_collections(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let photo = Photo::factory().create().await?;

    let saved = app.post(format!("/photos/{}/favorites", photo.slug)).await;
    let collection = app
        .post("/collections")
        .with_cookies_from(&saved)
        .form([("name", "Guest set")])
        .await;

    let sent = app
        .post("/login")
        .with_cookies_from(&collection)
        .form([("identifier", "claimer@example.com"), ("accepted_terms", "1")])
        .await;
    let email = mail.sent::<Message>().remove(0);
    let code = six_digit_code(email.text().expect("text body"));

    app.post("/login/verify")
        .with_cookies_from(&sent)
        .form([("code", code.as_str())])
        .await
        .assert_redirect_to("/studio");

    let user = User::first_where(User::email.eq("claimer@example.com"))
        .await?
        .expect("the sign-in creates the user");

    assert!(Favorite::query().filter(Favorite::user_id.eq(user.id)).exists().await?);
    assert!(
        Collection::query()
            .filter(Collection::user_id.eq(user.id))
            .filter(Collection::name.eq("Guest set"))
            .exists()
            .await?
    );

    Ok(())
}

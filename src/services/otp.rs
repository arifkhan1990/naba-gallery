use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::models::{OtpChannel, OtpCode, OtpPurpose, User, Wallet};

pub struct Identifier {
    pub channel: OtpChannel,
    pub value: String,
}

impl Identifier {
    pub fn is_email(&self) -> bool {
        matches!(self.channel, OtpChannel::Email)
    }

    pub fn label(&self) -> String {
        if self.is_email() {
            self.value.clone()
        } else {
            mask_phone(&self.value)
        }
    }
}

pub fn normalize(input: &str) -> Option<Identifier> {
    let input = input.trim();

    if input.contains('@') {
        let email = input.to_ascii_lowercase();

        if email.len() > 254 || !email.contains('.') {
            return None;
        }

        return Some(Identifier {
            channel: OtpChannel::Email,
            value: email,
        });
    }

    normalize_phone(input).map(|phone| Identifier {
        channel: OtpChannel::Sms,
        value: phone,
    })
}

pub async fn send_code(identifier: &Identifier, ip: Option<&str>) -> laravel::Result<()> {
    let per_minute = format!("otp:send:{}", identifier.value);
    let per_hour = format!("otp:send-hour:{}", identifier.value);

    laravel::rate_limit::attempt(&per_minute, laravel::rate_limit::Limit::per_minute(1)).await??;
    laravel::rate_limit::attempt(&per_hour, laravel::rate_limit::Limit::per_hour(5)).await??;

    if let Some(ip) = ip {
        laravel::rate_limit::attempt(&format!("otp:send-ip:{ip}"), laravel::rate_limit::Limit::per_hour(30)).await??;
    }

    OtpCode::query()
        .filter(OtpCode::identifier.eq(&identifier.value))
        .filter(OtpCode::expires_at.lt(laravel::now().timestamp()))
        .delete()
        .await?;

    let code = generate_code();
    let salt = laravel::str::random(32);
    let code_hash = hash_code(&identifier.value, &code, &salt);
    let expires_at = laravel::now().plus(10.minutes()).timestamp();

    create!(OtpCode {
        identifier: &identifier.value,
        channel: identifier.channel,
        purpose: OtpPurpose::Login,
        code_hash,
        salt,
        expires_at,
        consumed_at: None::<Timestamp>,
        ip_address: ip.map(str::to_owned),
    })
    .await?;

    deliver(identifier, &code).await
}

pub async fn verify_code(identifier: &Identifier, code: &str, ip: Option<&str>) -> laravel::Result<()> {
    let key = format!("otp:verify:{}|{}", identifier.value, ip.unwrap_or("unknown"));

    laravel::rate_limit::attempt(&key, laravel::rate_limit::Limit::per(10, 15.minutes())).await??;

    let otp = OtpCode::query()
        .filter(OtpCode::identifier.eq(&identifier.value))
        .filter(OtpCode::purpose.eq(OtpPurpose::Login))
        .filter(OtpCode::consumed_at.is_null())
        .order_by(OtpCode::created_at.desc())
        .first()
        .await?
        .ok_or_else(|| invalid_code("That code is no longer valid. Request a new one."))?;

    if otp.is_expired() {
        return Err(invalid_code("That code has expired. Request a new one."));
    }

    if !otp.has_attempts_left() {
        return Err(invalid_code("Too many attempts on this code. Request a new one."));
    }

    let mut otp = otp;
    let expected = hash_code(&identifier.value, code.trim(), &otp.salt);

    if !constant_time_eq(expected.as_bytes(), otp.code_hash.as_bytes()) {
        otp.attempts += 1;
        update!(otp { attempts: otp.attempts }).await?;

        return Err(invalid_code("That code does not match the one we sent."));
    }

    update!(otp {
        consumed_at: Some(laravel::now())
    })
    .await?;

    Ok(())
}

pub async fn find_user(identifier: &Identifier) -> laravel::Result<Option<User>> {
    let query = User::query();

    let query = if identifier.is_email() {
        query.filter(User::email.eq(&identifier.value))
    } else {
        query.filter(User::phone.eq(&identifier.value))
    };

    query.first().await
}

pub async fn find_or_create_user(identifier: &Identifier, name: Option<&str>) -> laravel::Result<User> {
    if let Some(mut user) = find_user(identifier).await? {
        let now = laravel::now();

        if identifier.is_email() && user.email_verified_at.is_none() {
            update!(user {
                email_verified_at: Some(now)
            })
            .await?;
        } else if !identifier.is_email() && user.phone_verified_at.is_none() {
            update!(user {
                phone_verified_at: Some(now)
            })
            .await?;
        }

        return Ok(user);
    }

    let name = name
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| default_name(identifier));

    let now = laravel::now();

    let user = if identifier.is_email() {
        create!(User {
            name: &name,
            email: Some(identifier.value.clone()),
            phone: None::<String>,
            email_verified_at: Some(now),
            password: laravel::str::password(32),
            ..
        })
        .await?
    } else {
        create!(User {
            name: &name,
            email: None::<String>,
            phone: Some(identifier.value.clone()),
            phone_verified_at: Some(now),
            password: laravel::str::password(32),
            ..
        })
        .await?
    };

    Ok(user)
}

pub async fn ensure_wallet(user: &User) -> laravel::Result<()> {
    Wallet::first_or_create(
        Wallet::user_id.eq(user.id),
        create!(Wallet {
            user_id: user.id,
            currency: laravel::config().section::<crate::config::Money>().base_currency(),
        }),
    )
    .await?;

    Ok(())
}

pub async fn claim_visitor_data(user: &User, visitor_id: &str) -> laravel::Result<()> {
    let user_id = user.id;
    let favorite_photo_ids =
        laravel::db::query!("SELECT photo_id FROM favorites WHERE visitor_id = {visitor_id} AND user_id IS NULL")
            .select_as::<i64>()
            .await?;

    laravel::db::query!(
        "DELETE FROM favorites WHERE visitor_id = {visitor_id} AND user_id IS NULL AND photo_id IN \
         (SELECT photo_id FROM favorites WHERE user_id = {user_id})"
    )
    .delete()
    .await?;

    laravel::db::query!(
        "UPDATE favorites SET user_id = {user_id}, updated_at = NOW() \
         WHERE visitor_id = {visitor_id} AND user_id IS NULL"
    )
    .update()
    .await?;

    laravel::db::query!(
        "UPDATE collections SET user_id = {user_id}, updated_at = NOW() \
         WHERE visitor_id = {visitor_id} AND user_id IS NULL"
    )
    .update()
    .await?;

    for photo_id in favorite_photo_ids {
        laravel::db::query!(
            "UPDATE photos SET favorites_count = \
             (SELECT COUNT(*) FROM favorites WHERE photo_id = {photo_id}) WHERE id = {photo_id}"
        )
        .update()
        .await?;
    }

    Ok(())
}

async fn deliver(identifier: &Identifier, code: &str) -> laravel::Result<()> {
    match identifier.channel {
        OtpChannel::Email => {
            let body = format!(
                "Your Naba Gallery sign-in code is {code}.\n\nIt expires in 10 minutes. \
                 If you did not request it, you can ignore this message."
            );

            laravel::mail::to(&identifier.value)
                .send(
                    laravel::mail::Message::new()
                        .subject("Your Naba Gallery sign-in code")
                        .text(body),
                )
                .await?;
        }
        OtpChannel::Sms => {
            laravel::sms::to(&identifier.value)
                .send(format!(
                    "Naba Gallery: {code} is your sign-in code. Valid for 10 minutes."
                ))
                .await?;
        }
    }

    Ok(())
}

fn invalid_code(message: &str) -> laravel::Error {
    laravel::validation::InvalidInput::new().with("code", message).into()
}

fn normalize_phone(input: &str) -> Option<String> {
    let digits = input
        .chars()
        .filter(|character| character.is_ascii_digit())
        .collect::<String>();

    if digits.len() < 8 || digits.len() > 15 {
        return None;
    }

    let normalized = if input.trim_start().starts_with('+') {
        format!("+{digits}")
    } else if let Some(rest) = digits.strip_prefix("00") {
        format!("+{rest}")
    } else if digits.starts_with("880") {
        format!("+{digits}")
    } else if digits.starts_with('0') && digits.len() == 11 {
        format!("+880{}", &digits[1..])
    } else {
        return None;
    };

    let subscriber = normalized.trim_start_matches('+');

    if subscriber.len() < 8 || subscriber.len() > 15 {
        return None;
    }

    Some(normalized)
}

fn mask_phone(phone: &str) -> String {
    let visible = phone
        .chars()
        .rev()
        .take(4)
        .collect::<String>()
        .chars()
        .rev()
        .collect::<String>();

    format!("•••• {visible}")
}

fn default_name(identifier: &Identifier) -> String {
    if identifier.is_email() {
        let local = identifier.value.split('@').next().unwrap_or("collector");
        let words = local
            .split(['.', '_', '-'])
            .filter(|word| !word.is_empty())
            .map(capitalize)
            .collect::<Vec<_>>();

        if words.is_empty() {
            "Collector".to_owned()
        } else {
            words.join(" ")
        }
    } else {
        "Collector".to_owned()
    }
}

fn capitalize(word: &str) -> String {
    let mut characters = word.chars();
    let Some(first) = characters.next() else {
        return String::new();
    };

    format!("{}{}", first.to_ascii_uppercase(), characters.as_str())
}

fn generate_code() -> String {
    let entropy = laravel::str::random(12);
    let mut value = 0_u64;

    for byte in entropy.bytes() {
        value = value.wrapping_mul(131).wrapping_add(u64::from(byte));
    }

    format!("{:06}", value % 1_000_000)
}

fn hash_code(identifier: &str, code: &str, salt: &str) -> String {
    use sha2::{Digest, Sha256};

    let pepper = laravel::config().app.key.clone().unwrap_or_default();
    let mut digest = Sha256::new();

    digest.update(pepper.as_bytes());
    digest.update(b":");
    digest.update(salt.as_bytes());
    digest.update(b":");
    digest.update(identifier.as_bytes());
    digest.update(b":");
    digest.update(code.as_bytes());

    digest.finalize().iter().map(|byte| format!("{byte:02x}")).collect()
}

fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }

    let mut difference = 0_u8;

    for (left, right) in left.iter().zip(right) {
        difference |= left ^ right;
    }

    difference == 0
}

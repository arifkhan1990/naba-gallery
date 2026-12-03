use laravel::config::mail::{Mail, MailerConfig};
use laravel::config::{self, Env, Section};

/// The SMTP mailbox that delivers OTP and account mail, such as the gallery's Hostinger mailbox.
///
/// The framework ships Resend, SES, and log mailers only, so `src/mail.rs` adds the `smtp`
/// transport and this section names it.
#[derive(Debug, Clone, Section)]
pub struct Smtp {
    #[env("MAIL_HOST", default = "")]
    pub host: String,
    #[env("MAIL_PORT", default = 465)]
    pub port: u16,
    #[env("MAIL_USERNAME", default = "")]
    pub username: String,
    #[env("MAIL_PASSWORD", default = "")]
    pub password: String,
    /// `ssl` for implicit TLS on port 465, `starttls` for port 587, or `none` for a local relay.
    #[env("MAIL_ENCRYPTION", default = "ssl")]
    pub encryption: String,
}

#[config::section]
fn mail(env: &Env) -> Mail {
    let mut mail = Mail::from_env(env);

    mail.add_mailer("smtp", MailerConfig::custom("smtp"));

    mail
}

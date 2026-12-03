//! The SMTP transport, which the framework doesn't ship.
//!
//! Laravel renders every email to MIME before a transport sees it, so this transport only moves
//! the bytes to a mailbox provider's SMTP server.

use std::time::Duration;

use laravel::mail::{Email, SentMessage, Transport};
use lettre::address::Envelope;
use lettre::transport::smtp::authentication::Credentials;
use lettre::transport::smtp::client::Tls;
use lettre::{AsyncSmtpTransport, AsyncTransport, Tokio1Executor};

use crate::config::Smtp;

const TIMEOUT: Duration = Duration::from_secs(30);

pub struct SmtpTransport {
    transport: AsyncSmtpTransport<Tokio1Executor>,
}

impl SmtpTransport {
    pub fn new(settings: &Smtp) -> laravel::Result<Self> {
        if settings.host.trim().is_empty() {
            return Err(laravel::Error::msg("the SMTP mailer has no host; set `MAIL_HOST`"));
        }

        let builder = match settings.encryption.trim().to_ascii_lowercase().as_str() {
            "starttls" => AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&settings.host)?,
            "none" | "plain" => AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(&settings.host).tls(Tls::None),
            _ => AsyncSmtpTransport::<Tokio1Executor>::relay(&settings.host)?,
        };

        let mut builder = builder.port(settings.port).timeout(Some(TIMEOUT));

        if !settings.username.trim().is_empty() {
            builder = builder.credentials(Credentials::new(
                settings.username.trim().to_owned(),
                settings.password.clone(),
            ));
        }

        Ok(Self {
            transport: builder.build(),
        })
    }
}

impl Transport for SmtpTransport {
    async fn send(&self, email: &Email) -> laravel::Result<SentMessage> {
        let message = email.to_mime().await?;
        let envelope = envelope(email)?;

        self.transport
            .send_raw(&envelope, &message)
            .await
            .map_err(|error| laravel::Error::new(502, error))?;

        Ok(SentMessage::default())
    }
}

fn envelope(email: &Email) -> laravel::Result<Envelope> {
    let from = parse(email.from().email())?;
    let recipients = email
        .to()
        .iter()
        .chain(email.cc())
        .chain(email.bcc())
        .map(|address| parse(address.email()))
        .collect::<laravel::Result<Vec<_>>>()?;

    Envelope::new(Some(from), recipients).map_err(|error| laravel::Error::new(422, error))
}

fn parse(address: &str) -> laravel::Result<lettre::Address> {
    address
        .parse()
        .map_err(|_| laravel::Error::msg(format!("`{address}` isn't a valid email address")))
}

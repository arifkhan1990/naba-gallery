use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};

fn document_page(document: &'static str, title: &'static str, description: &'static str) -> laravel::Result<Page> {
    head::merge(Head::new().title(title).description(description));

    Ok(inertia::render("Legal/Document", props! { document }))
}

pub async fn index() -> laravel::Result<Page> {
    head::merge(
        Head::new().title("Legal").description(
            "The terms, privacy policy, content rules, and marketplace policies that govern Naba Gallery.",
        ),
    );

    Ok(inertia::render("Legal/Index", ()))
}

pub async fn terms() -> laravel::Result<Page> {
    document_page(
        "terms",
        "Terms of Service",
        "The agreement between you and Naba Solution for using Naba Gallery.",
    )
}

pub async fn privacy() -> laravel::Result<Page> {
    document_page(
        "privacy",
        "Privacy Policy",
        "How Naba Gallery collects, uses, shares, and protects personal data.",
    )
}

pub async fn acceptable_use() -> laravel::Result<Page> {
    document_page(
        "acceptable-use",
        "Acceptable Use and Content Policy",
        "The content and conduct rules that keep Naba Gallery safe and lawful.",
    )
}

pub async fn copyright() -> laravel::Result<Page> {
    document_page(
        "copyright",
        "Copyright and Takedown Policy",
        "How Naba Gallery handles copyright notices, counter-notices, and repeat infringement.",
    )
}

pub async fn auction_rules() -> laravel::Result<Page> {
    document_page(
        "auction-rules",
        "Auction Rules",
        "How listings, bids, reserves, buyouts, settlement, and ownership transfers work.",
    )
}

pub async fn wallet_policy() -> laravel::Result<Page> {
    document_page(
        "wallet-policy",
        "Wallet, Payments and Payouts Policy",
        "How wallet top-ups, bid holds, withdrawals, refunds, and chargebacks work.",
    )
}

pub async fn merchandise_policy() -> laravel::Result<Page> {
    document_page(
        "merchandise-policy",
        "Merchandise and Licensing Policy",
        "How photographs become products, how royalties are paid, and what buyers and artists agree to.",
    )
}

pub async fn exhibition_rules() -> laravel::Result<Page> {
    document_page(
        "exhibition-rules",
        "Exhibition Rules",
        "How exhibition rooms, co-exhibitors, visibility, and removal work.",
    )
}

pub async fn cookies() -> laravel::Result<Page> {
    document_page(
        "cookies",
        "Cookie Policy",
        "The cookies and local storage Naba Gallery uses, and how to manage them.",
    )
}

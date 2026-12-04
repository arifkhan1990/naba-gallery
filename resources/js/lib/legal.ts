export interface LegalLink {
    href: string;
    label: string;
    short: string;
    description: string;
}

export const legalNavigation: LegalLink[] = [
    {
        href: '/terms',
        label: 'Terms of Service',
        short: 'Terms',
        description: 'The agreement between you and Naba Solution for using the Platform.',
    },
    {
        href: '/privacy',
        label: 'Privacy Policy',
        short: 'Privacy',
        description: 'What personal data we collect, why, and the rights you have.',
    },
    {
        href: '/acceptable-use',
        label: 'Acceptable Use and Content Policy',
        short: 'Acceptable use',
        description: 'The content and conduct rules that keep the Platform safe and lawful.',
    },
    {
        href: '/copyright',
        label: 'Copyright and Takedown Policy',
        short: 'Copyright',
        description: 'How to report infringement and how we handle notices and counter-notices.',
    },
    {
        href: '/auction-rules',
        label: 'Auction Rules',
        short: 'Auctions',
        description: 'Listings, bids, reserves, buyouts, settlement, fees, and ownership.',
    },
    {
        href: '/wallet-policy',
        label: 'Wallet, Payments and Payouts Policy',
        short: 'Wallet',
        description: 'Top-ups, bid holds, withdrawals, refunds, chargebacks, and KYC.',
    },
    {
        href: '/merchandise-policy',
        label: 'Merchandise and Licensing Policy',
        short: 'Merchandise',
        description: 'Licensing, royalties, production, delivery, and returns for printed products.',
    },
    {
        href: '/exhibition-rules',
        label: 'Exhibition Rules',
        short: 'Exhibitions',
        description: 'How exhibition rooms, co-exhibitors, visibility, and removal work.',
    },
    {
        href: '/cookies',
        label: 'Cookie Policy',
        short: 'Cookies',
        description: 'The essential cookies and local storage we use, and how to manage them.',
    },
];

# Naba Gallery — Legal & Policy Pack

This folder contains the public legal documents for Naba Gallery and an internal readiness checklist. The documents are written for a Bangladesh-based operator, **Naba Solution**, and are wired into the site at `/terms`, `/privacy`, and related routes.

> **Important:** These documents are a professionally structured template, not legal advice. They must be reviewed by a qualified Bangladeshi lawyer before launch, especially the wallet, escrow, auction, tax, and data-protection sections. Do not treat publication as a substitute for regulatory approval.

## 1. What is included

| File | Public route | Purpose |
| --- | --- | --- |
| `terms-of-service.md` | `/terms` | Master agreement: accounts, content, auctions, wallet, liability, disputes |
| `privacy-policy.md` | `/privacy` | Personal Data Protection Act 2026 notice and rights |
| `acceptable-use-policy.md` | `/acceptable-use` | Prohibited content and conduct, reporting, moderation, appeals |
| `copyright-and-takedown-policy.md` | `/copyright` | Copyright Act 2023 notices, counter-notices, repeat infringers |
| `auction-rules.md` | `/auction-rules` | Listings, bids, reserve, buyout, anti-sniping, settlement, ownership |
| `wallet-payments-and-payouts-policy.md` | `/wallet-policy` | Top-ups, holds, payouts, refunds, chargebacks, AML/KYC |
| `merchandise-and-licensing-policy.md` | `/merchandise-policy` | Print-on-demand licensing, royalties, production, returns |
| `exhibition-rules.md` | `/exhibition-rules` | Exhibition rooms, co-exhibitors, visibility, removal |
| `cookie-policy.md` | `/cookies` | Essential cookies, local storage, provider cookies |

The public pages are rendered from these Markdown files through `resources/js/pages/Legal/Document.tsx`. The footer links to the main documents, and the sign-in form requires acceptance of the Terms, Privacy Policy, and Acceptable Use Policy.

## 2. Before you publish: fill these placeholders

Search the folder for `[` and replace every placeholder. At minimum:

- `[registered office address]` — a real street address in Dhaka (or wherever the registered office is).
- The legal entity name, if it is not exactly "Naba Solution".
- Trade licence number, BIN/VAT registration, and company registration number, if you want them displayed.
- Contact email aliases. The documents use:
  - `legal@naba.gallery`
  - `privacy@naba.gallery`
  - `abuse@naba.gallery`
  - `copyright@naba.gallery`
  - `appeals@naba.gallery`
  - `support@naba.gallery`
  - `merch@naba.gallery`

  Either create these aliases or replace them with addresses that exist. A dead legal contact address undermines the policy and may breach consumer-protection expectations.
- The effective date and version, if you publish later than 3 December 2026.
- The Platform Fee (currently 10%) and minimum withdrawal (currently BDT 500) if they change.
- The retention periods if your actual practice differs.

## 3. Before you publish: lawyer review checklist

Ask counsel to review and, where necessary, amend:

1. **Corporate identity and authority** — correct legal entity, registration, address, and signatory.
2. **Contract formation** — acceptance flow, electronic signature/assent, terms versioning, and record keeping.
3. **Wallet and escrow structure** — whether the current model requires a Payment System Operator (PSO) or Payment Service Provider (PSP) licence, an e-money licence, a bank partnership, or a segregated safeguarding account under the Payment and Settlement Systems Act, 2024.
4. **AML/CFT** — customer due diligence, enhanced due diligence, transaction monitoring, suspicious transaction reporting to BFIU, sanctions screening, record retention, and a designated compliance officer.
5. **Payment providers** — whether bKash, SSLCommerz, and Stripe can lawfully serve the entity, in which currencies, and under what foreign-exchange approvals. Stripe availability for Bangladesh entities and USD settlement needs specific confirmation.
6. **Consumer protection** — the Consumer Rights Protection Act, 2009, the Digital Commerce Operation Guidelines, 2021, refund/return rights, complaint handling, and whether "final sale" language is enforceable for digital art.
7. **Auction law** — Contract Act, 1872 and Sale of Goods Act, 1930 treatment of bids, reserve, buyout, cancellation, and ownership transfer; whether an auctioneer licence or local permission is needed.
8. **Tax** — VAT Act, 2012, Income Tax Act, 2023, BIN registration, VAT on platform fees, withholding on seller payouts, invoices, and reporting.
9. **Data protection** — Personal Data Protection Act, 2026 compliance: lawful basis, notice, consent, sensitive data, children, retention, records of processing, processor contracts, data-subject requests, breach notification, cross-border transfers, and the role of the National Data Management Authority.
10. **Content laws** — Pornography Control Act, 2012, Cyber Protection Act, 2026 (and amendments), Penal Code, Anti-Terrorism Act, 2009, and any religious-sentiment or public-order offences. Confirm the moderation standard and law-enforcement escalation process.
11. **Copyright** — Copyright Act, 2023 notice-and-takedown, counter-notice, repeat-infringer policy, moral rights, and open-licence compliance.
12. **Cultural property and antiquities** — Antiquities Act, 1968 and export restrictions; whether provenance checks are needed.
13. **Sanctions and export controls** — screening obligations and restricted-party lists.
14. **Dispute resolution** — mediation, arbitration, consumer complaints, and the exclusive-jurisdiction clause.
15. **Merchandise and POD** — licensing scope, artist warranties, royalty withholding, consumer returns and replacements, print defects, and the platform's role as merchant of record.
16. **Cash on delivery** — cash-handling, courier remittance, refunds after collection, and anti-fraud controls.
17. **KYC/AML for sellers** — identity data minimisation, retention, verification vendors, sanctions screening, and enhanced review thresholds.
18. **Print partners** — data processing terms, confidentiality of print files, IP warranties, SLA, and incident notification.
19. **Insurance** — cyber, professional indemnity, platform liability, and crime/fidelity cover.

## 4. Regulatory risk register

This is a working risk register, not a legal opinion. Severity reflects potential legal, financial, and operational impact.

| # | Risk | Severity | Why it matters | Recommended action |
| --- | --- | --- | --- | --- |
| 1 | Wallet/escrow without a licence or licensed partner | **Critical** | The Payment and Settlement Systems Act, 2024 requires Bangladesh Bank authorisation for payment systems and payment services, and imposes safeguarding and consumer-protection duties. Holding bid funds and operating a withdrawable wallet may fall inside the perimeter. | Obtain a written perimeter opinion. Either obtain the required licence, partner with a licensed bank/PSP/MFS provider, use a segregated safeguarding account, or restructure so the Platform never holds customer money. Do not launch real-money features until resolved. |
| 2 | No AML/CFT programme | **Critical** | The Money Laundering Prevention Act, 2012 and BFIU rules require customer due diligence, monitoring, and suspicious-transaction reporting for regulated financial activity. | Appoint a compliance officer. Implement KYC, sanctions screening, transaction monitoring, STR workflow, record retention, and staff training. |
| 3 | Data protection compliance | **Critical** | The Personal Data Protection Act, 2026 is deemed in force from 6 November 2025 (some enforcement sections deferred). It requires lawful purpose, notice, security, retention limits, processor contracts, data-subject rights, breach notification, and transfer safeguards. | Complete a data map and gap assessment. Sign DPAs with every vendor. Appoint a privacy owner. Build a request/breach process. Record cross-border transfers. |
| 4 | Payment provider eligibility and foreign exchange | **Critical** | Stripe may not contract with a Bangladesh entity, and cross-border settlement is subject to Foreign Exchange Regulation Act, 1947 and Bangladesh Bank rules. | Confirm entity eligibility and approvals in writing. Consider a local PSP for BDT and a compliant structure for foreign currency. |
| 5 | Content moderation and illegal content | **High** | The Pornography Control Act, 2012 is broad, and the Cyber Protection Act, 2026 creates online-content offences. A platform with user uploads needs a credible reporting and removal process. | Add an in-app report button, a moderation queue, urgent escalation, evidence preservation, CSAM handling, and law-enforcement contacts. Do not rely on email alone. |
| 6 | Copyright compliance | **High** | The Copyright Act, 2023 requires an effective notice-and-takedown and repeat-infringer process. Imported open-licence images can be mislabelled. | Implement the published policy, a copyright inbox, a notice log, counter-notice workflow, and repeat-infringer tracking. Audit imported metadata. |
| 7 | Consumer protection and e-commerce rules | **High** | The Consumer Rights Protection Act, 2009 and Digital Commerce Operation Guidelines, 2021 require clear seller information, refund/return terms, complaint handling, and fair practice. | Publish seller identity, complaint channels, response times, refund rules, and a dispute process. Review "final sale" wording with counsel. |
| 8 | Tax and VAT | **High** | Platform fees are revenue; seller payouts may require withholding; VAT/BIN registration and invoicing may apply. | Obtain tax advice. Register for BIN/VAT if required. Build invoices, withholding, and reporting. |
| 9 | Age verification | **High** | The Terms require 18+, but the Platform currently relies on self-declaration. Minors can access money and auctions. | Add an age gate, monitor for minor indicators, use payment-provider KYC where possible, and have a deletion/escalation process. |
| 10 | Sanctions and fraud screening | **High** | Cross-border payments and payouts create sanctions and fraud exposure. | Screen users and payout destinations. Monitor velocity, chargebacks, and unusual bidding. |
| 11 | Security of member originals and personal data | **High** | Private originals, payout details, and OTP/session data are sensitive. | Enforce least privilege, admin 2FA, secret rotation, encrypted backups, malware scanning, EXIF review, and incident response. |
| 12 | Vendor data-processing contracts | **High** | The Act makes the fiduciary responsible for processors. | Sign DPAs with payment, SMS, email, storage, CDN, hosting, and support vendors. Record locations and sub-processors. |
| 13 | Auction and title disputes | **Medium** | Digital art can be copied, misattributed, or subject to title claims. | Require provenance representations, keep an evidence trail, pause settlement on credible claims, and publish a dispute process. |
| 14 | Antiquities and cultural property | **Medium** | The Antiquities Act, 1968 and export rules restrict certain objects. | Prohibit antiquities unless provenance is documented and lawful. Add a review step for archaeological or cultural objects. |
| 15 | Trade licence and corporate registrations | **Medium** | A public e-commerce business should display its legal identity and registrations. | Maintain trade licence, TIN, BIN, and RJSC records; display what the law requires. |
| 16 | Insurance | **Medium** | Cyber, crime, and platform-liability losses can be significant. | Obtain cyber, professional indemnity, and crime/fidelity cover appropriate to the scale. |
| 17 | Record retention and deletion | **Medium** | Keeping data too long increases breach and regulatory risk; deleting too early can destroy tax/audit records. | Implement the retention schedule, automated deletion where possible, and legal holds. |
| 18 | Complaint handling and ADR | **Medium** | Consumer complaints need a documented route and response times. | Create a complaint log, SLAs, escalation path, and mediation/ADR option. |

## 5. Implementation gaps in the current codebase

These are product and engineering gaps that the documents alone cannot close. The policies describe what should happen; the code must enforce it.

| Gap | Current state | Recommended change |
| --- | --- | --- |
| In-app reporting | Only an email address in the policy | Add a report button on photos, profiles, exhibitions, and auctions; store reports with status and evidence |
| Upload moderation | Uploads publish immediately | Add a review queue, at least for new accounts and reported content; consider pre-publication review for risky categories |
| CSAM detection | None | Use a reputable hash-matching service where lawful; never store or forward CSAM; train moderators |
| Age gate | Self-declaration checkbox | Add a dedicated age attestation, monitor for minors, and integrate identity checks for payouts |
| KYC/AML | Payouts reviewed manually | Add identity verification, sanctions screening, transaction monitoring, and STR workflow |
| Terms acceptance | Now recorded on sign-in | Store version and timestamp (implemented), surface changes, and re-prompt on material updates |
| Account deletion | No self-service deletion | Add a deletion request flow, data export, and retention exceptions |
| Data-subject requests | Email only | Add a request log, identity verification, and response templates |
| Admin audit log | Limited | Log admin views/edits of personal data, payouts, and moderation decisions |
| Admin 2FA | Password-only admin login | Add TOTP or passkey second factor and IP/device alerts |
| EXIF/metadata | Public derivatives are re-encoded, originals may retain metadata | Decide whether to strip GPS and device metadata from originals; disclose the choice |
| Malware scanning | Not evident | Scan uploads, enforce image-only decoding, and quarantine failures |
| CSAM/intimate-image hash blocking | None | Add hash matching and a no-reupload list |
| Chargeback/refund workflow | Payout review only | Add a refund/chargeback case workflow with ledger reversals |
| Wallet reconciliation | Ledger exists | Add daily reconciliation against provider settlements and a negative-balance policy |
| Tax invoices | Not evident | Add invoice/receipt generation and VAT treatment |
| Cookies | Essential only | Keep it that way, or add a consent manager before adding analytics/ads |
| Accessibility | Not audited | Audit legal pages, forms, and modals; publish an accessibility statement |
| Incident response | Not documented | Write and rehearse a breach/incident plan with notification templates |
| Vendor DPAs | Not evident | Sign and track DPAs and sub-processor lists |
| Record retention | Not automated | Implement retention jobs and legal holds |
| Legal entity details | Not in footer | Add company name, registration, address, and contact to the footer/imprint |

## 6. How the site integration works

- `src/http/handlers/legal.rs` renders the `Legal/Document` Inertia page for each route.
- `resources/js/pages/Legal/Document.tsx` imports the Markdown files with Vite's `?raw` loader and renders them with `react-markdown` and `remark-gfm`.
- `resources/js/pages/Legal/Index.tsx` is the `/legal` hub.
- `resources/js/components/Layout.tsx` contains the footer links.
- `resources/js/pages/Auth/Login.tsx` contains the consent checkbox.
- `src/http/handlers/auth.rs` validates `accepted_terms`, stores acceptance in the session, and records a row in `terms_acceptances` after verification.
- `database/migrations/2026_12_03_000009_create_terms_acceptances_table.rs` creates the acceptance audit table.
- `src/http/handlers/seo.rs` includes the legal pages in the sitemap.

To change a document, edit the Markdown file and bump the version/effective date in the document, in `TERMS_VERSION` in `src/http/handlers/auth.rs`, and in the `updated` date in `resources/js/pages/Legal/Document.tsx`. The public page updates automatically.

## 7. Operational readiness

Before inviting real users or enabling real money:

1. **Entity** — incorporate or register the business, obtain a trade licence, TIN, and BIN if applicable.
2. **Bank/payment structure** — open the right accounts, sign provider agreements, and confirm licensing/safeguarding.
3. **Insurance** — obtain cyber and professional indemnity cover.
4. **Contacts** — create and monitor the legal, privacy, abuse, copyright, appeals, and support aliases.
5. **Moderation** — appoint a responsible person, write a moderation manual, and set escalation contacts for CSAM, threats, and fraud.
6. **Privacy** — complete a data map, DPA register, retention schedule, request log, and breach plan.
7. **Security** — enable admin 2FA, rotate secrets, test backups, and run a vulnerability scan.
8. **Finance** — set up reconciliation, invoices, tax treatment, and payout controls.
9. **Legal** — obtain sign-off from Bangladeshi counsel on the final documents and the money-flow structure.
10. **Launch gate** — do not enable live auctions, wallet top-ups, or payouts until items 1–9 are complete.

## 8. Versioning

- Current version: **1.0**
- Effective date: **3 December 2026**
- Terms acceptance version recorded in `terms_acceptances`: **1.0**

When you make a material change:

1. update the document and its effective date;
2. bump `TERMS_VERSION` in `src/http/handlers/auth.rs`;
3. notify users by email/SMS or a prominent notice;
4. keep the prior version for records; and
5. re-prompt users to accept if required.

## 9. Disclaimer

This pack is provided for planning and product-development purposes. It does not create a lawyer–client relationship and is not a substitute for advice from a qualified legal professional. Laws, regulations, and regulatory practice in Bangladesh change frequently. Verify the current position before launch and at least annually thereafter.

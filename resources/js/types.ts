export type PhotoSource =
    | 'picsum'
    | 'openverse'
    | 'wikimedia'
    | 'cleveland'
    | 'met'
    | 'nasa'
    | 'flickr'
    | 'mastodon'
    | 'upload';
export type Orientation = 'landscape' | 'portrait' | 'square';
export type ColorFamily = 'neutral' | 'red' | 'orange' | 'yellow' | 'green' | 'teal' | 'blue' | 'purple' | 'pink';

export interface Tag {
    id: number;
    name: string;
    slug: string;
}

export interface Photo {
    id: number;
    slug: string;
    title: string;
    description: string | null;
    source: PhotoSource;
    source_id: string;
    source_url: string | null;
    author: string;
    author_url: string | null;
    license: string;
    license_url: string | null;
    storage_path: string;
    original_extension: string;
    width: number;
    height: number;
    orientation: Orientation;
    color: ColorFamily;
    dominant_color: string;
    placeholder: string;
    checksum: string;
    featured: boolean;
    views_count: number;
    downloads_count: number;
    favorites_count: number;
    import_run_id: number | null;
    uploaded_by_id: number | null;
    created_at: string;
    updated_at: string;
    tags?: Tag[];
}

export interface UserSummary {
    id: number;
    name: string;
    headline?: string | null;
    bio?: string | null;
    email?: string | null;
    phone?: string | null;
}

export interface Collection {
    id: number;
    visitor_id: string;
    user_id: number | null;
    name: string;
    slug: string;
    description: string | null;
    is_public: boolean;
    created_at: string;
    updated_at: string;
}

export interface CollectionLink {
    id: number;
    name: string;
    slug: string;
    photos_count: number;
}

export interface CollectionCard {
    id: number;
    name: string;
    slug: string;
    description: string | null;
    is_public: boolean;
    photos_count: number;
    cover: string | null;
    covers: string[];
}

export interface ImportRun {
    id: number;
    source: PhotoSource;
    query: string | null;
    requested_count: number;
    imported_count: number;
    skipped_count: number;
    failed_count: number;
    status: 'queued' | 'running' | 'completed' | 'failed';
    error: string | null;
    started_at: string | null;
    finished_at: string | null;
    created_at: string;
    updated_at: string;
}

export interface AuthUser {
    id: number;
    name: string;
    email: string | null;
    phone: string | null;
    headline: string | null;
    is_admin: boolean;
}

export interface MoneySettings {
    currency: string;
    usd_rate: number;
    platform_fee_percent: number;
    min_withdrawal_cents: number;
    demo_topups: boolean;
}

export interface SharedProps {
    name: string;
    auth: { user: AuthUser | null };
    favorite_ids: number[];
    collections: CollectionLink[];
    live_exhibitions_count: number;
    bid_alerts: number;
    money: MoneySettings;
    status?: string | null;
    flash?: { toast?: unknown };
}

export interface Filters {
    search?: string | null;
    source?: string | null;
    orientation?: string | null;
    color?: string | null;
    sort?: string | null;
    tag?: string | null;
}

export interface TagChip {
    name: string;
    slug: string;
    photos_count: number;
}

export interface Paginator<T> {
    data: T[];
    current_page: number;
    last_page: number;
    per_page: number;
    total: number;
    from: number | null;
    to: number | null;
    next_page_url: string | null;
    prev_page_url: string | null;
    links: Array<{ url: string | null; label: string; active: boolean }>;
}

export interface CursorPaginator<T> {
    data: T[];
    per_page: number;
    path: string;
    next_cursor: string | null;
    next_page_url: string | null;
    prev_cursor: string | null;
    prev_page_url: string | null;
}

export interface PhotoStats {
    photos: number;
    tags: number;
    collections: number;
    favorites: number;
}

export interface AdminStats {
    photos: number;
    imports: number;
    favorites: number;
    collections: number;
    views: number;
    downloads: number;
    fees_cents: number;
    pending_payouts: number;
    active_auctions: number;
}

export interface PhotoOwnership {
    id: number;
    photo_id: number;
    owner_id: number;
    currency: string;
    acquired_at: string;
    created_at: string;
    updated_at: string;
}

export type PhotoEventKind =
    | 'uploaded'
    | 'exhibited'
    | 'auction_listed'
    | 'auction_cancelled'
    | 'auction_ended'
    | 'ownership_transferred';

export interface PhotoEvent {
    id: number;
    photo_id: number;
    actor_id: number | null;
    actor_name: string | null;
    kind: PhotoEventKind;
    summary: string;
    data: Record<string, unknown> | null;
    created_at: string;
}

export type AuctionStatus = 'scheduled' | 'live' | 'ended' | 'settled' | 'cancelled';
export type BidStatus = 'active' | 'outbid' | 'won' | 'lost' | 'void';

export interface Auction {
    id: number;
    photo_id: number;
    exhibition_id: number | null;
    seller_id: number;
    status: AuctionStatus;
    currency: string;
    starting_bid_cents: number;
    reserve_price_cents: number | null;
    min_increment_cents: number;
    buyout_price_cents: number | null;
    fee_percent: number;
    anti_snipe_seconds: number;
    extension_count: number;
    starts_at: string;
    ends_at: string;
    original_ends_at: string;
    current_bid_cents: number | null;
    highest_bid_id: number | null;
    winner_id: number | null;
    settled_at: string | null;
    cancelled_at: string | null;
    created_at: string;
    updated_at: string;
}

export interface Bid {
    id: number;
    auction_id: number;
    user_id: number;
    amount_cents: number;
    status: BidStatus;
    created_at: string;
    user?: UserSummary;
}

export type ExhibitionPhase = 'draft' | 'upcoming' | 'live' | 'ended';

export interface Exhibition {
    id: number;
    user_id: number;
    title: string;
    slug: string;
    description: string | null;
    cover_photo_id: number | null;
    visibility: 'public' | 'private';
    status: 'draft' | 'live' | 'ended';
    starts_at: string | null;
    ends_at: string | null;
    published_at: string | null;
    created_at: string;
    updated_at: string;
    user?: UserSummary;
}

export interface ExhibitionCard {
    id: number;
    title: string;
    slug: string;
    description: string | null;
    status: Exhibition['status'];
    phase: ExhibitionPhase;
    visibility: Exhibition['visibility'];
    cover: string | null;
    host_name: string;
    items_count: number;
    members_count: number;
    starts_at: string | null;
    ends_at: string | null;
    live_auctions_count: number;
    current_bid_total_cents: number;
}

export interface AuctionSummary {
    id: number;
    photo_id: number;
    seller_id: number;
    status: AuctionStatus;
    currency: string;
    current_bid_cents: number | null;
    starting_bid_cents: number;
    minimum_bid_cents: number;
    buyout_price_cents: number | null;
    bid_count: number;
    bidder_count: number;
    starts_at: string;
    ends_at: string;
    reserve_met: boolean;
    top_bidder_name: string | null;
    top_bidder_is_viewer: boolean;
    viewer_bid_cents: number | null;
    viewer_bid_status: BidStatus | null;
    viewer_is_highest: boolean;
    viewer_outbid: boolean;
    viewer_can_bid: boolean;
}

export interface ExhibitionTopBid {
    auction_id: number;
    photo_id: number;
    title: string;
    amount_cents: number;
    bid_count: number;
    currency: string;
}

export interface ExhibitionStats {
    views: number;
    visitors: number;
    works_with_bids: number;
    active_auctions: number;
    bids: number;
    bidders: number;
    current_bid_total_cents: number;
    top_bid: ExhibitionTopBid | null;
}

export type BidStanding = 'winning' | 'outbid' | 'leading' | 'won' | 'lost' | 'void';

export interface BidRow {
    id: number;
    auction_id: number;
    photo_id: number;
    photo_slug: string;
    title: string;
    author: string;
    storage_path: string;
    currency: string;
    auction_status: AuctionStatus;
    state: BidStanding;
    my_bid_cents: number;
    current_bid_cents: number | null;
    minimum_bid_cents: number;
    bid_count: number;
    bidder_count: number;
    starts_at: string;
    ends_at: string;
    seller_name: string;
}

export interface BidCounts {
    outbid: number;
    winning: number;
    won: number;
}

export interface ExhibitionItemView {
    id: number;
    photo_id: number;
    note: string | null;
    position: number;
    added_by_id: number;
    added_by_name: string;
    photo: Photo;
    auction_id: number | null;
    auction: AuctionSummary | null;
    can_remove: boolean;
}

export interface ExhibitionMemberView {
    id: number;
    user_id: number | null;
    name: string;
    role: 'host' | 'exhibitor';
    status: 'invited' | 'active' | 'declined' | 'removed';
    invited_identifier: string | null;
    accepted_at: string | null;
    is_host: boolean;
}

export interface WalletSummary {
    balance_cents: number;
    held_cents: number;
    available_cents: number;
    currency: string;
}

export type WalletTransactionKind =
    | 'top_up'
    | 'admin_adjustment'
    | 'bid_hold'
    | 'bid_release'
    | 'sale_capture'
    | 'sale_credit'
    | 'withdrawal_requested'
    | 'withdrawal_refunded'
    | 'withdrawal_paid';

export interface WalletTransaction {
    id: number;
    wallet_id: number;
    user_id: number;
    kind: WalletTransactionKind;
    currency: string;
    amount_cents: number;
    held_delta_cents: number;
    balance_after: number;
    held_after: number;
    reference_type: string | null;
    reference_id: number | null;
    memo: string | null;
    created_at: string;
}

export type PayoutStatus = 'pending' | 'paid' | 'rejected' | 'cancelled';
export type PayoutMethod = 'bkash' | 'nagad' | 'bank';

export interface PayoutRequest {
    id: number;
    user_id: number;
    currency: string;
    amount_cents: number;
    method: PayoutMethod;
    destination: string;
    status: PayoutStatus;
    admin_note: string | null;
    requested_at: string;
    processed_at: string | null;
    created_at: string;
    updated_at: string;
    user?: UserSummary;
}

export type PaymentProvider = 'bkash' | 'sslcommerz' | 'stripe';
export type PaymentStatus = 'pending' | 'processing' | 'succeeded' | 'failed' | 'cancelled';

export interface PaymentIntent {
    id: number;
    user_id: number;
    provider: PaymentProvider;
    reference: string;
    amount_cents: number;
    provider_amount_cents: number;
    provider_currency: string;
    status: PaymentStatus;
    external_id: string | null;
    checkout_url: string | null;
    payload: Record<string, unknown> | null;
    paid_at: string | null;
    created_at: string;
    updated_at: string;
}

export interface PaymentProviderOption {
    value: PaymentProvider;
    label: string;
    mode: string;
    configured: boolean;
    sandbox: boolean;
}

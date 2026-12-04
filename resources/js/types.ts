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
    merch_enabled?: boolean;
    merch_royalty_percent?: number;
    merch_note?: string | null;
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
    merch_vendor?: boolean;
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
    | 'merch_order_payment'
    | 'merch_order_refund'
    | 'merch_royalty'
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
    admin_reference: string | null;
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

export type MerchRegion = 'bd' | 'global';
export type MerchCategory = 'apparel' | 'home' | 'stationery' | 'accessory';
export type MerchMockup = 'tshirt' | 'hoodie' | 'mug' | 'poster' | 'tote' | 'cap' | 'notebook';

export interface MerchVariant {
    id: number;
    product_id: number;
    sku: string;
    name: string;
    color_name: string;
    color_hex: string;
    size: string | null;
    price_delta_cents: number;
    provider_sku: string | null;
    active: boolean;
}

export interface MerchMarket {
    region: MerchRegion;
    currency: string;
    base_price_cents: number;
    shipping_cents: number;
    estimated_days_min: number;
    estimated_days_max: number;
    fulfillment_provider: string;
}

export interface MerchProductCard {
    id: number;
    slug: string;
    name: string;
    tagline: string | null;
    description: string | null;
    category: MerchCategory;
    mockup: MerchMockup;
    print_x: number;
    print_y: number;
    print_width: number;
    print_height: number;
    featured: boolean;
    mockup_image_path: string | null;
    variants: MerchVariant[];
    markets: MerchMarket[];
    from_price_cents: number;
    currency: string;
}

export interface MerchQuote {
    product_id: number;
    variant_id: number;
    region: MerchRegion;
    currency: string;
    quantity: number;
    unit_price_cents: number;
    unit_cost_cents: number;
    royalty_per_unit_cents: number;
    subtotal_cents: number;
    shipping_cents: number;
    total_cents: number;
    charge_cents: number;
    charge_currency: string;
    cost_cents: number;
    royalty_cents: number;
    platform_fee_cents: number;
    estimated_days_min: number;
    estimated_days_max: number;
    rights_holder_id: number | null;
    rights_holder_name: string | null;
    royalty_percent: number;
}

export interface MerchDesign {
    id: number;
    public_id: string;
    user_id: number;
    photo_id: number;
    product_id: number;
    variant_id: number;
    placement: string;
    transform: {
        scale: number;
        offset_x: number;
        offset_y: number;
        rotation: number;
    };
    background_hex: string;
    preview_path: string | null;
    status: 'draft' | 'ordered' | 'archived';
    created_at: string;
    updated_at: string;
}

export type MerchOrderStatus =
    | 'pending_payment'
    | 'paid'
    | 'in_production'
    | 'shipped'
    | 'delivered'
    | 'cancelled'
    | 'refunded';

export interface MerchOrderItemSnapshot {
    product_name: string;
    product_slug: string;
    mockup: MerchMockup;
    variant_name: string;
    color_name: string;
    color_hex: string;
    size: string | null;
    photo_title: string;
    photo_author: string;
    photo_slug: string;
    photo_storage_path: string;
    transform: MerchDesign['transform'];
    print_x: number;
    print_y: number;
    print_width: number;
    print_height: number;
    preview_path: string | null;
    royalty_percent: number;
    rights_holder: string | null;
}

export interface MerchOrderItem {
    id: number;
    order_id: number;
    design_id: number | null;
    product_id: number | null;
    variant_id: number | null;
    photo_id: number | null;
    quantity: number;
    unit_price_cents: number;
    currency: string;
    snapshot: MerchOrderItemSnapshot;
    created_at: string;
}

export interface MerchFulfillment {
    id: number;
    order_id: number;
    provider: 'local_vendor' | 'gelato' | 'printful';
    vendor_id: number | null;
    status: 'queued' | 'submitted' | 'in_production' | 'shipped' | 'delivered' | 'failed' | 'cancelled';
    external_id: string | null;
    error: string | null;
    submitted_at: string | null;
    completed_at: string | null;
    created_at: string;
    updated_at: string;
}

export interface MerchOrder {
    id: number;
    reference: string;
    user_id: number;
    status: MerchOrderStatus;
    payment_status: 'unpaid' | 'paid' | 'refunded' | 'failed';
    region: MerchRegion;
    currency: string;
    subtotal_cents: number;
    shipping_cents: number;
    total_cents: number;
    charge_cents: number;
    charge_currency: string;
    payment_method: string;
    contact_name: string;
    contact_phone: string;
    address_line: string;
    city: string;
    postal_code: string | null;
    country: string;
    country_code: string;
    notes: string | null;
    replacement_for_order_id: number | null;
    placed_at: string;
    paid_at: string | null;
    production_at: string | null;
    shipped_at: string | null;
    delivered_at: string | null;
    cancelled_at: string | null;
    tracking_number: string | null;
    tracking_url: string | null;
    courier: string | null;
    vendor_id: number | null;
    created_at: string;
    updated_at: string;
    items?: MerchOrderItem[];
    fulfillments?: MerchFulfillment[];
    user?: { id: number; name: string; email: string | null };
    vendor?: MerchVendor | null;
}

export interface MerchVendor {
    id: number;
    user_id: number | null;
    name: string;
    slug: string;
    email: string | null;
    phone: string | null;
    city: string | null;
    capabilities: string[];
    active: boolean;
    user?: { id: number; name: string; email: string | null } | null;
}

export interface MerchRoyalty {
    id: number;
    order_id: number;
    order_item_id: number;
    photo_id: number | null;
    owner_id: number;
    currency: string;
    amount_cents: number;
    rate_percent: number;
    status: 'pending' | 'credited' | 'reversed';
    credited_at: string | null;
    created_at: string;
    owner?: { id: number; name: string };
}

export interface AdminMerchMarket extends MerchMarket {
    id: number;
    product_id: number;
    unit_cost_cents: number;
    fulfillment_provider: string;
    provider_sku: string | null;
    active: boolean;
}

export interface AdminMerchProduct {
    id: number;
    slug: string;
    name: string;
    tagline: string | null;
    description: string | null;
    category: MerchCategory;
    mockup: MerchMockup;
    print_x: number;
    print_y: number;
    print_width: number;
    print_height: number;
    print_px_width: number;
    print_px_height: number;
    featured: boolean;
    active: boolean;
    mockup_image_path: string | null;
    variants: MerchVariant[];
    market_configs: AdminMerchMarket[];
}

export type MerchReturnKind = 'refund' | 'replacement';
export type MerchReturnStatus = 'requested' | 'approved' | 'rejected' | 'completed';

export interface MerchReturn {
    id: number;
    order_id: number;
    order_item_id: number | null;
    user_id: number;
    kind: MerchReturnKind;
    status: MerchReturnStatus;
    reason: string;
    evidence: string | null;
    admin_note: string | null;
    replacement_order_id: number | null;
    requested_at: string;
    resolved_at: string | null;
    created_at: string;
    order?: MerchOrder;
    user?: { id: number; name: string; email: string | null };
}

export type KycStatus = 'pending' | 'verified' | 'rejected';

export interface KycProfile {
    id: number;
    user_id: number;
    legal_name: string;
    date_of_birth: string;
    address_line: string;
    city: string;
    country: string;
    id_type: string;
    id_number: string;
    status: KycStatus;
    admin_note: string | null;
    submitted_at: string;
    reviewed_at: string | null;
    created_at: string;
    updated_at: string;
    user?: { id: number; name: string; email: string | null };
}

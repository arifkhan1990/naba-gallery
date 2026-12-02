export type PhotoSource = 'picsum' | 'openverse' | 'wikimedia' | 'cleveland' | 'met' | 'nasa';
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
    created_at: string;
    updated_at: string;
    tags?: Tag[];
}

export interface Collection {
    id: number;
    visitor_id: string;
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
    email: string;
    is_admin: boolean;
}

export interface SharedProps {
    name: string;
    auth: { user: AuthUser | null };
    favorite_ids: number[];
    collections: CollectionLink[];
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
}

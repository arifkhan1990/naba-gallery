import type { Filters, Photo, PhotoSource } from '../types';

export function cn(...values: Array<string | false | null | undefined>): string {
    return values.filter(Boolean).join(' ');
}

export function photoAsset(photo: Photo, size: 'thumb' | 'medium' | 'large' = 'thumb'): string {
    return `/media/${photo.storage_path}/${size}.jpg`;
}

export function originalAsset(photo: Photo): string {
    return `/media/${photo.storage_path}/original.${photo.original_extension}`;
}

export function photoDownloadUrl(photo: Photo): string {
    return `/photos/${photo.slug}/download`;
}

export function formatCount(value: number): string {
    if (value >= 1_000_000) return `${(value / 1_000_000).toFixed(1).replace('.0', '')}m`;
    if (value >= 1_000) return `${(value / 1_000).toFixed(1).replace('.0', '')}k`;
    return `${value}`;
}

export function formatDate(value: string): string {
    return new Intl.DateTimeFormat('en', { dateStyle: 'medium' }).format(new Date(value));
}

export function timeAgo(value: string): string {
    const seconds = Math.round((Date.now() - new Date(value).getTime()) / 1000);
    const units: Array<[Intl.RelativeTimeFormatUnit, number]> = [
        ['year', 31_536_000],
        ['month', 2_592_000],
        ['week', 604_800],
        ['day', 86_400],
        ['hour', 3_600],
        ['minute', 60],
        ['second', 1],
    ];
    const formatter = new Intl.RelativeTimeFormat('en', { numeric: 'auto' });

    for (const [unit, size] of units) {
        if (Math.abs(seconds) >= size) {
            return formatter.format(-Math.round(seconds / size), unit);
        }
    }

    return 'just now';
}

export const photoSources: Array<{ value: PhotoSource; label: string }> = [
    { value: 'picsum', label: 'Picsum' },
    { value: 'openverse', label: 'Openverse' },
    { value: 'wikimedia', label: 'Wikimedia Commons' },
    { value: 'cleveland', label: 'Cleveland Museum of Art' },
    { value: 'met', label: 'The Met' },
    { value: 'nasa', label: 'NASA' },
];

export function sourceLabel(source: string): string {
    return photoSources.find((entry) => entry.value === source)?.label ?? source;
}

export function orientationLabel(orientation: string): string {
    return orientation.charAt(0).toUpperCase() + orientation.slice(1);
}

export const colorSwatches: Array<{ value: string; label: string; css: string }> = [
    { value: 'neutral', label: 'Neutral', css: '#8b857b' },
    { value: 'red', label: 'Red', css: '#dc4a3d' },
    { value: 'orange', label: 'Orange', css: '#e8833a' },
    { value: 'yellow', label: 'Yellow', css: '#e2b93b' },
    { value: 'green', label: 'Green', css: '#4d9a5f' },
    { value: 'teal', label: 'Teal', css: '#3b9b98' },
    { value: 'blue', label: 'Blue', css: '#3f78c7' },
    { value: 'purple', label: 'Purple', css: '#7d61bd' },
    { value: 'pink', label: 'Pink', css: '#d56b95' },
];

export function activeFilterCount(filters: Filters): number {
    return [filters.search, filters.source, filters.orientation, filters.color, filters.tag].filter(Boolean).length;
}

export function filterQuery(filters: Filters, overrides: Partial<Filters> = {}): Record<string, string> {
    const merged: Filters = { ...filters, ...overrides };
    const query: Record<string, string> = {};

    for (const key of ['search', 'source', 'orientation', 'color', 'sort', 'tag'] as const) {
        const value = merged[key];
        if (value) query[key] = value;
    }

    return query;
}

export function initials(name: string): string {
    return name
        .split(/\s+/)
        .filter(Boolean)
        .slice(0, 2)
        .map((part) => part.charAt(0).toUpperCase())
        .join('');
}

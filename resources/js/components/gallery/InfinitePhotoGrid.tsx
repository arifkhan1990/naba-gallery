import { InfiniteScroll } from '@inertiajs/react';
import { Loader2 } from 'lucide-react';

import type { CursorPaginator, Photo } from '../../types';
import MasonryGrid from './MasonryGrid';

interface Props {
    photos: CursorPaginator<Photo>;
    onOpen: (index: number) => void;
}

export default function InfinitePhotoGrid({ photos, onOpen }: Props) {
    return (
        <InfiniteScroll
            data="photos"
            loading={() => (
                <div className="mt-6 flex items-center justify-center gap-2 text-sm text-muted">
                    <Loader2 className="size-4 animate-spin" />
                    Loading more photographs
                </div>
            )}
        >
            <MasonryGrid photos={photos.data} onOpen={onOpen} priorityCount={0} />
        </InfiniteScroll>
    );
}

export function GallerySkeleton() {
    const heights = ['h-64', 'h-80', 'h-56', 'h-72', 'h-96', 'h-60'];

    return (
        <div className="columns-1 gap-4 sm:columns-2 lg:columns-3 2xl:columns-4">
            {Array.from({ length: 8 }).map((_, index) => (
                <div
                    key={index}
                    className={`skeleton mb-4 break-inside-avoid rounded-2xl ${heights[index % heights.length]}`}
                />
            ))}
        </div>
    );
}

import type { Photo } from '../../types';
import PhotoCard from './PhotoCard';

interface Props {
    photos: Photo[];
    onOpen: (index: number) => void;
    onRemove?: (photo: Photo) => void;
    priorityCount?: number;
}

export default function MasonryGrid({ photos, onOpen, onRemove, priorityCount = 4 }: Props) {
    return (
        <div className="columns-1 gap-4 sm:columns-2 lg:columns-3 2xl:columns-4">
            {photos.map((photo, index) => (
                <PhotoCard
                    key={photo.id}
                    photo={photo}
                    onOpen={() => onOpen(index)}
                    onRemove={onRemove ? () => onRemove(photo) : undefined}
                    priority={index < priorityCount}
                />
            ))}
        </div>
    );
}

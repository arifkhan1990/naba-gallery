import { useEffect, useRef, useState } from 'react';

import { cn } from '../../lib/utils';

interface Props {
    src: string;
    alt: string;
    placeholder?: string;
    className?: string;
    imageClassName?: string;
    priority?: boolean;
}

export default function SmartImage({ src, alt, placeholder, className, imageClassName, priority = false }: Props) {
    const [loaded, setLoaded] = useState(false);
    const image = useRef<HTMLImageElement>(null);

    useEffect(() => {
        setLoaded(false);

        if (image.current?.complete && image.current.naturalWidth > 0) {
            setLoaded(true);
        }
    }, [src]);

    return (
        <div className={cn('relative overflow-hidden bg-panel', className)}>
            {placeholder && !loaded && (
                <img
                    src={placeholder}
                    alt=""
                    aria-hidden
                    className="absolute inset-0 h-full w-full scale-110 object-cover blur-xl"
                />
            )}
            <img
                ref={image}
                src={src}
                alt={alt}
                loading={priority ? 'eager' : 'lazy'}
                decoding="async"
                onLoad={() => setLoaded(true)}
                className={cn(
                    'relative h-full w-full object-cover transition duration-700 ease-out',
                    loaded ? 'scale-100 opacity-100' : 'scale-105 opacity-0',
                    imageClassName,
                )}
            />
        </div>
    );
}

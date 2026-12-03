import { useEffect, useRef, useState } from 'react';

import { cn } from '../../lib/utils';

interface Props {
    src: string;
    srcSet?: string;
    sizes?: string;
    alt: string;
    width?: number;
    height?: number;
    placeholder?: string;
    className?: string;
    imageClassName?: string;
    priority?: boolean;
    fade?: boolean;
}

export default function SmartImage({
    src,
    srcSet,
    sizes,
    alt,
    width,
    height,
    placeholder,
    className,
    imageClassName,
    priority = false,
    fade = true,
}: Props) {
    const [loaded, setLoaded] = useState(false);
    const [webpFailed, setWebpFailed] = useState(false);
    const image = useRef<HTMLImageElement>(null);

    useEffect(() => {
        setLoaded(false);
        setWebpFailed(false);

        if (image.current?.complete && image.current.naturalWidth > 0) {
            setLoaded(true);
        }
    }, [src, srcSet]);

    return (
        <div className={cn('relative overflow-hidden bg-panel', className)}>
            {placeholder && !loaded && (
                <img
                    src={placeholder}
                    alt=""
                    aria-hidden
                    decoding="async"
                    className="absolute inset-0 h-full w-full scale-110 object-cover blur-xl"
                />
            )}
            <picture className="relative block h-full w-full">
                {srcSet && !webpFailed && <source type="image/webp" srcSet={srcSet} sizes={sizes} />}
                <img
                    ref={image}
                    src={src}
                    alt={alt}
                    width={width}
                    height={height}
                    sizes={sizes}
                    loading={priority ? 'eager' : 'lazy'}
                    fetchPriority={priority ? 'high' : 'auto'}
                    decoding="async"
                    onLoad={() => setLoaded(true)}
                    onError={() => {
                        // A missing WebP variant makes the browser drop the whole picture element,
                        // so fall back to the JPEG <img> instead of showing a broken image.
                        if (srcSet && !webpFailed) {
                            setWebpFailed(true);
                        }
                    }}
                    className={cn(
                        'h-full w-full object-cover',
                        priority || !fade || loaded ? 'scale-100 opacity-100' : 'scale-105 opacity-0',
                        fade && !priority && 'transition duration-500 ease-out',
                        imageClassName,
                    )}
                />
            </picture>
        </div>
    );
}

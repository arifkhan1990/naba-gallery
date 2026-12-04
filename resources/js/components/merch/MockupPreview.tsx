import { useState, type CSSProperties, type PointerEventHandler, type ReactNode } from 'react';

import type { MerchMockup } from '../../types';
import { cn } from '../../lib/utils';

export interface MockupTransform {
    scale: number;
    offset_x: number;
    offset_y: number;
    rotation: number;
}

interface PrintArea {
    x: number;
    y: number;
    width: number;
    height: number;
}

interface Props {
    mockup: MerchMockup;
    colorHex: string;
    photoUrl?: string;
    mockupImage?: string;
    photoAlt?: string;
    print: PrintArea;
    transform: MockupTransform;
    backgroundHex?: string;
    className?: string;
    interactive?: boolean;
    onPointerDown?: PointerEventHandler<HTMLDivElement>;
    onPointerMove?: PointerEventHandler<HTMLDivElement>;
    onPointerUp?: PointerEventHandler<HTMLDivElement>;
    children?: ReactNode;
}

export default function MockupPreview({
    mockup,
    colorHex,
    photoUrl,
    mockupImage,
    photoAlt = '',
    print,
    transform,
    backgroundHex = '#ffffff',
    className,
    interactive = false,
    onPointerDown,
    onPointerMove,
    onPointerUp,
    children,
}: Props) {
    const [imageFailed, setImageFailed] = useState(false);
    const scale = Math.max(1, transform.scale);
    const translateX = (transform.offset_x * (scale - 1) * 50) / scale;
    const translateY = (transform.offset_y * (scale - 1) * 50) / scale;
    const imageStyle: CSSProperties = {
        transform: `translate(${translateX}%, ${translateY}%) scale(${scale}) rotate(${transform.rotation}deg)`,
    };

    return (
        <div className={cn('relative overflow-hidden rounded-3xl bg-panel', className)}>
            {mockupImage && !imageFailed ? (
                <img
                    src={mockupImage}
                    alt={`${mockup} mockup`}
                    className="h-full w-full object-cover"
                    onError={() => setImageFailed(true)}
                />
            ) : (
                <svg viewBox="0 0 1000 1000" className="h-full w-full" role="img" aria-label={`${mockup} mockup`}>
                    <MockupShape mockup={mockup} colorHex={colorHex} />
                </svg>
            )}

            <div
                className={cn(
                    'absolute overflow-hidden',
                    interactive && 'cursor-grab touch-none active:cursor-grabbing',
                )}
                style={{
                    left: `${print.x / 100}%`,
                    top: `${print.y / 100}%`,
                    width: `${print.width / 100}%`,
                    height: `${print.height / 100}%`,
                    backgroundColor: mockupImage ? 'transparent' : backgroundHex,
                }}
                onPointerDown={onPointerDown}
                onPointerMove={onPointerMove}
                onPointerUp={onPointerUp}
                onPointerCancel={onPointerUp}
            >
                {photoUrl ? (
                    <img
                        src={photoUrl}
                        alt={photoAlt}
                        draggable={false}
                        className="h-full w-full select-none object-cover"
                        style={imageStyle}
                    />
                ) : (
                    <div className="flex h-full w-full items-center justify-center bg-white/40 text-center text-[10px] font-semibold uppercase tracking-[0.18em] text-black/40">
                        Choose a photo
                    </div>
                )}
            </div>

            {children}
        </div>
    );
}

function MockupShape({ mockup, colorHex }: { mockup: MerchMockup; colorHex: string }) {
    const shade = 'rgba(0,0,0,0.14)';

    switch (mockup) {
        case 'tshirt':
            return (
                <>
                    <path
                        d="M318 170 L420 126 Q500 190 580 126 L682 170 L826 316 L738 384 L696 322 L696 862 Q500 894 304 862 L304 322 L262 384 L174 316 Z"
                        fill={colorHex}
                        stroke={shade}
                        strokeWidth="4"
                    />
                    <path d="M420 126 Q500 208 580 126" fill="none" stroke={shade} strokeWidth="10" />
                </>
            );
        case 'hoodie':
            return (
                <>
                    <path
                        d="M330 196 Q500 72 670 196 L826 330 L744 402 L704 342 L704 872 Q500 910 296 872 L296 342 L256 402 L174 330 Z"
                        fill={colorHex}
                        stroke={shade}
                        strokeWidth="4"
                    />
                    <path d="M330 196 Q500 296 670 196" fill="none" stroke={shade} strokeWidth="10" />
                    <path d="M390 720 H610 V806 H390 Z" fill="rgba(0,0,0,0.08)" />
                </>
            );
        case 'mug':
            return (
                <>
                    <path
                        d="M270 280 H680 V700 Q680 790 580 790 H370 Q270 790 270 700 Z"
                        fill={colorHex}
                        stroke={shade}
                        strokeWidth="4"
                    />
                    <path
                        d="M680 360 Q820 360 820 500 Q820 640 680 640"
                        fill="none"
                        stroke={colorHex}
                        strokeWidth="58"
                    />
                    <path d="M270 330 H680" stroke={shade} strokeWidth="6" opacity="0.4" />
                </>
            );
        case 'poster':
            return (
                <>
                    <rect x="150" y="110" width="700" height="800" rx="8" fill={colorHex} />
                    <rect x="188" y="148" width="624" height="724" fill="#f7f4ec" stroke={shade} strokeWidth="3" />
                </>
            );
        case 'tote':
            return (
                <>
                    <path
                        d="M300 330 H700 L740 880 Q500 906 260 880 Z"
                        fill={colorHex}
                        stroke={shade}
                        strokeWidth="4"
                    />
                    <path
                        d="M380 330 Q380 180 500 180 Q620 180 620 330"
                        fill="none"
                        stroke={colorHex}
                        strokeWidth="34"
                    />
                    <path d="M300 400 H700" stroke={shade} strokeWidth="4" opacity="0.4" />
                </>
            );
        case 'cap':
            return (
                <>
                    <path
                        d="M250 610 Q250 250 500 250 Q750 250 750 610 Z"
                        fill={colorHex}
                        stroke={shade}
                        strokeWidth="4"
                    />
                    <path d="M250 610 Q500 700 860 610 Q860 700 500 720 Q250 700 250 610 Z" fill={colorHex} />
                    <path d="M500 250 V610" stroke={shade} strokeWidth="4" opacity="0.35" />
                </>
            );
        case 'notebook':
            return (
                <>
                    <rect
                        x="230"
                        y="140"
                        width="540"
                        height="720"
                        rx="24"
                        fill={colorHex}
                        stroke={shade}
                        strokeWidth="4"
                    />
                    <rect x="250" y="160" width="40" height="680" rx="12" fill="rgba(0,0,0,0.12)" />
                    <rect x="320" y="200" width="420" height="600" rx="8" fill="rgba(255,255,255,0.12)" />
                </>
            );
    }
}

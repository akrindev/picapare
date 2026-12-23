import { useState } from 'react';
import { cn } from '@/lib/utils';

export interface ProductImageProps {
    src: string | null | undefined;
    alt: string;
    categorySlug: string;
    className?: string;
    priority?: boolean;
}

function CategoryWireframe({ categorySlug }: { categorySlug: string }) {
    switch (categorySlug) {
        case 'smartphones':
            return (
                <g fill="none" stroke="currentColor" strokeWidth="1.25">
                    <rect x="40" y="14" width="40" height="72" />
                    <rect x="43" y="20" width="34" height="58" opacity="0.5" />
                    <rect x="45" y="22" width="12" height="16" stroke="#D94E2A" />
                    <rect x="48" y="25" width="3" height="3" />
                    <rect x="48" y="31" width="3" height="3" />
                    <line x1="53" y1="81" x2="67" y2="81" opacity="0.6" />
                    <line x1="34" y1="14" x2="34" y2="86" opacity="0.35" strokeDasharray="2 2" />
                    <line x1="40" y1="92" x2="80" y2="92" opacity="0.35" strokeDasharray="2 2" />
                </g>
            );
        case 'laptops':
            return (
                <g fill="none" stroke="currentColor" strokeWidth="1.25">
                    <rect x="26" y="20" width="68" height="44" />
                    <rect x="30" y="24" width="60" height="36" opacity="0.45" />
                    <line x1="16" y1="74" x2="104" y2="74" stroke="#D94E2A" />
                    <polygon points="26,64 94,64 104,74 16,74" />
                    <rect x="16" y="74" width="88" height="5" />
                    <rect x="50" y="68" width="20" height="4" opacity="0.55" />
                </g>
            );
        case 'cpus':
            return (
                <g fill="none" stroke="currentColor" strokeWidth="1.25">
                    <rect x="30" y="20" width="60" height="60" />
                    <rect x="38" y="28" width="44" height="44" opacity="0.55" />
                    <rect x="48" y="38" width="24" height="24" stroke="#D94E2A" />
                    <path d="M40 14v6M50 14v6M60 14v6M70 14v6M80 14v6" opacity="0.6" />
                    <path d="M40 80v6M50 80v6M60 80v6M70 80v6M80 80v6" opacity="0.6" />
                    <path d="M24 30h6M24 40h6M24 50h6M24 60h6M24 70h6" opacity="0.6" />
                    <path d="M90 30h6M90 40h6M90 50h6M90 60h6M90 70h6" opacity="0.6" />
                </g>
            );
        case 'gpus':
            return (
                <g fill="none" stroke="currentColor" strokeWidth="1.25">
                    <rect x="16" y="28" width="88" height="40" />
                    <rect x="20" y="32" width="80" height="32" opacity="0.45" />
                    <circle cx="42" cy="48" r="11" />
                    <circle cx="42" cy="48" r="3" stroke="#D94E2A" />
                    <circle cx="74" cy="48" r="11" />
                    <circle cx="74" cy="48" r="3" stroke="#D94E2A" />
                    <line x1="90" y1="32" x2="90" y2="64" opacity="0.5" />
                    <line x1="94" y1="32" x2="94" y2="64" opacity="0.5" />
                    <rect x="30" y="68" width="44" height="6" />
                    <line x1="16" y1="22" x2="16" y2="78" strokeWidth="1.75" />
                </g>
            );
        case 'smart-tvs':
            return (
                <g fill="none" stroke="currentColor" strokeWidth="1.25">
                    <rect x="16" y="18" width="88" height="52" />
                    <rect x="20" y="22" width="80" height="44" opacity="0.45" />
                    <line x1="20" y1="66" x2="100" y2="22" opacity="0.3" strokeDasharray="3 3" />
                    <line x1="40" y1="70" x2="36" y2="82" stroke="#D94E2A" />
                    <line x1="80" y1="70" x2="84" y2="82" stroke="#D94E2A" />
                    <line x1="30" y1="82" x2="90" y2="82" />
                </g>
            );
        case 'refrigerators':
            return (
                <g fill="none" stroke="currentColor" strokeWidth="1.25">
                    <rect x="36" y="12" width="48" height="76" />
                    <line x1="60" y1="12" x2="60" y2="60" opacity="0.65" />
                    <line x1="36" y1="60" x2="84" y2="60" stroke="#D94E2A" />
                    <line x1="56" y1="32" x2="56" y2="48" strokeWidth="1.5" />
                    <line x1="64" y1="32" x2="64" y2="48" strokeWidth="1.5" />
                    <line x1="50" y1="66" x2="70" y2="66" strokeWidth="1.5" />
                    <line x1="40" y1="88" x2="40" y2="91" />
                    <line x1="80" y1="88" x2="80" y2="91" />
                </g>
            );
        default:
            return (
                <g fill="none" stroke="currentColor" strokeWidth="1.1">
                    <rect x="24" y="20" width="72" height="60" />
                    <line x1="24" y1="20" x2="96" y2="80" opacity="0.35" strokeDasharray="3 3" />
                    <line x1="96" y1="20" x2="24" y2="80" opacity="0.35" strokeDasharray="3 3" />
                    <rect x="44" y="36" width="32" height="28" stroke="#D94E2A" />
                </g>
            );
    }
}

export function ProductImage({ src, alt, categorySlug, className, priority = false }: ProductImageProps) {
    const [failedSrc, setFailedSrc] = useState<string | null>(null);
    const showFallback = !src || failedSrc === src;
    const monogram = alt.slice(0, 2).toUpperCase();

    return (
        <div className={cn('relative overflow-hidden rounded-none bg-muted', className)}>
            {showFallback ? (
                <div
                    role="img"
                    aria-label={alt}
                    className="flex h-full w-full items-center justify-center border border-border bg-muted text-muted-foreground select-none"
                >
                    <svg
                        viewBox="0 0 120 100"
                        preserveAspectRatio="xMidYMid meet"
                        aria-hidden="true"
                        className="h-full w-full"
                    >
                        <g stroke="currentColor" strokeWidth="0.5" opacity="0.16">
                            <path d="M0 20h120M0 40h120M0 60h120M0 80h120" />
                            <path d="M20 0v100M40 0v100M60 0v100M80 0v100M100 0v100" />
                        </g>
                        <g stroke="#D94E2A" strokeWidth="1" opacity="0.7">
                            <path d="M4 10V4h6M116 10V4h-6M4 90v6h6M116 90v6h-6" fill="none" />
                        </g>
                        <CategoryWireframe categorySlug={categorySlug} />
                    </svg>
                    <span className="pointer-events-none absolute end-1.5 bottom-1 border border-border bg-background/90 px-1 py-0.5 font-mono text-[10px] leading-none font-medium tracking-widest text-foreground">
                        {monogram}
                    </span>
                </div>
            ) : (
                <img
                    src={src}
                    alt={alt}
                    loading={priority ? 'eager' : 'lazy'}
                    decoding="async"
                    onError={() => setFailedSrc(src)}
                    className="h-full w-full rounded-none object-contain"
                />
            )}
        </div>
    );
}

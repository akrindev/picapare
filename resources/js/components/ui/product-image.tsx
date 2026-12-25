import { useState } from 'react';
import { ProductDrawing } from '@/components/illustrations/CategoryDrawing';
import { cn } from '@/lib/utils';

export interface ProductImageProps {
    src: string | null | undefined;
    alt: string;
    categorySlug: string;
    brandName?: string;
    specs?: Record<string, unknown>;
    className?: string;
    priority?: boolean;
}

export function ProductImage({
    src,
    alt,
    categorySlug,
    brandName,
    specs,
    className,
    priority = false,
}: ProductImageProps) {
    const [failedSrc, setFailedSrc] = useState<string | null>(null);
    const showFallback = !src || failedSrc === src;
    const monogram = alt.slice(0, 2).toUpperCase();

    return (
        <div className={cn('relative overflow-hidden rounded-none bg-muted', className)}>
            {showFallback && categorySlug !== 'article' ? (
                <div role="img" aria-label={alt} className="absolute inset-0 select-none [container-type:size]">
                    <ProductDrawing slug={categorySlug} name={alt} brandName={brandName} specs={specs} />
                </div>
            ) : showFallback ? (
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
                        <g fill="none" stroke="currentColor" strokeWidth="1.1">
                            <rect x="24" y="20" width="72" height="60" />
                            <line x1="24" y1="20" x2="96" y2="80" opacity="0.35" strokeDasharray="3 3" />
                            <line x1="96" y1="20" x2="24" y2="80" opacity="0.35" strokeDasharray="3 3" />
                            <rect x="44" y="36" width="32" height="28" stroke="#D94E2A" />
                        </g>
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

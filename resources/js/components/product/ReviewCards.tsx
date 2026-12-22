import { ExternalLinkIcon, PlayIcon } from 'lucide-react';
import { useState } from 'react';
import { ProductImage } from '@/components/ui/product-image';
import { getMessages } from '@/lib/i18n';
import { cn } from '@/lib/utils';
import type { Locale, ReviewItem, ReviewPlatform } from '@/types/picapare';

export interface ReviewCardsProps {
    locale: Locale;
    reviews: ReviewItem[];
}

const YOUTUBE_ID_PATTERN = /^[A-Za-z0-9_-]{4,32}$/;

const PLATFORM_STYLE: Record<ReviewPlatform, string> = {
    youtube: 'border-primary bg-primary text-primary-foreground',
    tiktok: 'border-foreground bg-foreground text-background',
    instagram: 'border-border bg-muted text-foreground',
    article: 'border-border bg-background text-foreground',
    other: 'border-border bg-background text-muted-foreground',
};

function safeExternalUrl(raw: string): string | null {
    try {
        const parsed = new URL(raw);
        if (parsed.protocol === 'https:' || parsed.protocol === 'http:') {
            return parsed.toString();
        }
        return null;
    } catch {
        return null;
    }
}

export function ReviewCards({ locale, reviews }: ReviewCardsProps) {
    const t = getMessages(locale);
    const [activeEmbeds, setActiveEmbeds] = useState<Set<number>>(() => new Set());

    const handleActivateEmbed = (reviewId: number) => {
        setActiveEmbeds((prev) => {
            const next = new Set(prev);
            next.add(reviewId);
            return next;
        });
    };

    return (
        <div className="flex flex-col gap-5 text-start">
            <div className="flex flex-wrap items-end justify-between gap-2 border-b border-border pb-3">
                <div>
                    <h2 className="text-xl font-semibold tracking-tight text-foreground">{t.product.reviewsTitle}</h2>
                    <p className="mt-1 text-xs text-muted-foreground">{t.product.reviewsSubtitle}</p>
                </div>
                <span className="font-mono text-[11px] text-muted-foreground tabular-nums">{reviews.length}</span>
            </div>

            {reviews.length === 0 ? (
                <div className="border border-border bg-card p-10 text-center font-mono text-xs text-muted-foreground">
                    {t.product.reviewsEmpty}
                </div>
            ) : (
                <div className="grid grid-cols-1 gap-4 md:grid-cols-2 lg:grid-cols-3">
                    {reviews.map((review) => {
                        const validEmbedId =
                            review.platform === 'youtube' && review.embedId && YOUTUBE_ID_PATTERN.test(review.embedId)
                                ? review.embedId
                                : null;
                        const isPlaying = validEmbedId !== null && activeEmbeds.has(review.id);
                        const safeUrl = safeExternalUrl(review.url);
                        const thumbnailSrc =
                            review.thumbnailUrl ||
                            (validEmbedId ? `https://i.ytimg.com/vi/${validEmbedId}/hqdefault.jpg` : null);

                        return (
                            <article key={review.id} className="flex flex-col border border-border bg-card">
                                {validEmbedId !== null ? (
                                    <div className="relative aspect-video w-full overflow-hidden border-b border-border bg-foreground">
                                        {isPlaying ? (
                                            <iframe
                                                src={`https://www.youtube-nocookie.com/embed/${validEmbedId}?autoplay=1&rel=0`}
                                                title={review.title}
                                                allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture"
                                                referrerPolicy="strict-origin-when-cross-origin"
                                                allowFullScreen
                                                className="h-full w-full border-0"
                                            />
                                        ) : (
                                            <button
                                                type="button"
                                                onClick={() => handleActivateEmbed(review.id)}
                                                aria-label={`${t.product.playVideo}: ${review.title}`}
                                                className="group relative block h-full w-full cursor-pointer text-start"
                                            >
                                                <ProductImage
                                                    src={thumbnailSrc}
                                                    alt={review.title}
                                                    categorySlug="article"
                                                    className="h-full w-full"
                                                />
                                                <div className="absolute inset-0 flex flex-col items-center justify-center gap-2 bg-black/45 transition-colors group-hover:bg-black/55">
                                                    <span className="inline-flex size-12 items-center justify-center border border-white/80 bg-primary text-primary-foreground transition-transform group-hover:scale-105">
                                                        <PlayIcon className="size-5 fill-current" />
                                                    </span>
                                                    <span className="bg-black/80 px-2 py-0.5 font-mono text-[10px] font-medium tracking-wider text-white uppercase">
                                                        {t.product.playVideo}
                                                    </span>
                                                </div>
                                            </button>
                                        )}
                                    </div>
                                ) : review.thumbnailUrl ? (
                                    <div className="border-b border-border bg-muted">
                                        <ProductImage
                                            src={review.thumbnailUrl}
                                            alt={review.title}
                                            categorySlug="article"
                                            className="aspect-video w-full"
                                        />
                                    </div>
                                ) : null}

                                <div className="flex flex-1 flex-col gap-2.5 p-4">
                                    <div className="flex flex-wrap items-center justify-between gap-2">
                                        <span
                                            className={cn(
                                                'border px-1.5 py-0.5 font-mono text-[9px] font-semibold tracking-wider uppercase',
                                                PLATFORM_STYLE[review.platform] ?? PLATFORM_STYLE.other,
                                            )}
                                        >
                                            {t.product.platformLabels[review.platform] ?? review.platform}
                                        </span>
                                        <div className="flex items-center gap-1.5 font-mono text-[10px] text-muted-foreground">
                                            {review.locale && (
                                                <span className="border border-border px-1 py-0.5 text-[9px] uppercase">
                                                    {review.locale}
                                                </span>
                                            )}
                                            {review.creatorName && (
                                                <span className="truncate">{review.creatorName}</span>
                                            )}
                                        </div>
                                    </div>

                                    <h3 className="line-clamp-2 text-sm font-semibold text-foreground">
                                        {review.title}
                                    </h3>

                                    {review.verdictSummary && (
                                        <p className="line-clamp-3 border-s-2 border-border ps-2.5 text-xs leading-relaxed text-muted-foreground">
                                            {review.verdictSummary}
                                        </p>
                                    )}

                                    {safeUrl && (
                                        <div className="mt-auto border-t border-border pt-3">
                                            <a
                                                href={safeUrl}
                                                target="_blank"
                                                rel="noopener noreferrer"
                                                className="inline-flex items-center gap-1.5 font-mono text-[11px] font-medium text-foreground uppercase transition-colors hover:text-primary"
                                            >
                                                <span>{t.product.openExternal}</span>
                                                <ExternalLinkIcon className="size-3.5" />
                                            </a>
                                        </div>
                                    )}
                                </div>
                            </article>
                        );
                    })}
                </div>
            )}
        </div>
    );
}

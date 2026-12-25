import { ChevronLeftIcon, ChevronRightIcon } from 'lucide-react';
import { useState } from 'react';
import { ProductImage } from '@/components/ui/product-image';
import { getMessages } from '@/lib/i18n';
import { cn } from '@/lib/utils';
import type { Locale, ProductImageItem } from '@/types/picapare';

export interface ImageGalleryProps {
    gallery: ProductImageItem[];
    productName: string;
    brandName: string;
    specs: Record<string, unknown>;
    categorySlug: string;
    activeVariantId: number | null;
    locale: Locale;
}

export function ImageGallery({
    gallery,
    productName,
    brandName,
    specs,
    categorySlug,
    activeVariantId,
    locale,
}: ImageGalleryProps) {
    const t = getMessages(locale);
    const [selection, setSelection] = useState<{ variantId: number | null; imageId: number | null }>({
        variantId: activeVariantId,
        imageId: gallery[0]?.id ?? null,
    });

    const effectiveSelectedId = selection.variantId === activeVariantId ? selection.imageId : (gallery[0]?.id ?? null);

    const activeIndex = Math.max(
        0,
        gallery.findIndex((item) => item.id === effectiveSelectedId),
    );
    const activeImage = gallery[activeIndex] ?? gallery[0] ?? null;

    const handlePrev = () => {
        if (gallery.length < 2) return;
        const nextIndex = (activeIndex - 1 + gallery.length) % gallery.length;
        setSelection({ variantId: activeVariantId, imageId: gallery[nextIndex].id });
    };

    const handleNext = () => {
        if (gallery.length < 2) return;
        const nextIndex = (activeIndex + 1) % gallery.length;
        setSelection({ variantId: activeVariantId, imageId: gallery[nextIndex].id });
    };

    const isVariantImage =
        activeImage !== null && activeImage.variantId !== null && activeImage.variantId === activeVariantId;

    return (
        <div className="flex flex-col gap-3">
            <div className="relative border border-border bg-muted p-4 sm:p-6">
                <ProductImage
                    src={activeImage?.url}
                    alt={activeImage?.altText || productName}
                    categorySlug={categorySlug}
                    brandName={brandName}
                    specs={specs}
                    priority
                    className="aspect-[4/3] w-full"
                />

                {isVariantImage && (
                    <span className="absolute start-3 top-3 border border-primary bg-background/95 px-2 py-0.5 font-mono text-[10px] font-semibold tracking-wider text-primary uppercase">
                        {t.product.variantImageBadge}
                    </span>
                )}

                {gallery.length > 0 && (
                    <span className="absolute end-3 top-3 border border-border bg-background/95 px-2 py-0.5 font-mono text-[10px] text-muted-foreground tabular-nums">
                        {String(activeIndex + 1).padStart(2, '0')} / {String(gallery.length).padStart(2, '0')}
                    </span>
                )}

                {gallery.length > 1 && (
                    <div className="pointer-events-none absolute inset-x-3 bottom-3 flex items-center justify-between">
                        <button
                            type="button"
                            onClick={handlePrev}
                            aria-label={t.product.imagePrev}
                            className="pointer-events-auto inline-flex size-8 cursor-pointer items-center justify-center border border-border bg-background/95 text-foreground transition-colors hover:border-primary hover:text-primary"
                        >
                            <ChevronLeftIcon className="size-4 rtl:rotate-180" />
                        </button>
                        <button
                            type="button"
                            onClick={handleNext}
                            aria-label={t.product.imageNext}
                            className="pointer-events-auto inline-flex size-8 cursor-pointer items-center justify-center border border-border bg-background/95 text-foreground transition-colors hover:border-primary hover:text-primary"
                        >
                            <ChevronRightIcon className="size-4 rtl:rotate-180" />
                        </button>
                    </div>
                )}
            </div>

            {gallery.length > 1 && (
                <div className="flex items-center gap-2 overflow-x-auto pb-1">
                    {gallery.map((item, idx) => {
                        const selected = activeImage?.id === item.id;
                        const matchesVariant = item.variantId !== null && item.variantId === activeVariantId;
                        return (
                            <button
                                key={item.id}
                                type="button"
                                onClick={() => setSelection({ variantId: activeVariantId, imageId: item.id })}
                                aria-pressed={selected}
                                aria-label={item.altText || `${productName} ${idx + 1}`}
                                className={cn(
                                    'relative w-20 shrink-0 cursor-pointer border bg-muted p-1 transition-colors',
                                    selected ? 'border-primary' : 'border-border hover:border-foreground',
                                )}
                            >
                                <ProductImage
                                    src={item.url}
                                    alt={item.altText || `${productName} ${idx + 1}`}
                                    categorySlug={categorySlug}
                                    brandName={brandName}
                                    specs={specs}
                                    className="aspect-[4/3] w-full"
                                />
                                {matchesVariant && (
                                    <span className="absolute end-0.5 bottom-0.5 bg-primary px-1 font-mono text-[8px] font-semibold tracking-wider text-primary-foreground uppercase">
                                        {t.product.variantImageBadge}
                                    </span>
                                )}
                            </button>
                        );
                    })}
                </div>
            )}
        </div>
    );
}

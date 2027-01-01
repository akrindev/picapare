import { Link } from '@inertiajs/react';
import { ArrowRightIcon, CheckIcon, EyeIcon, PlusIcon, ScaleIcon } from 'lucide-react';
import { Badge } from '@/components/ui/badge';
import { BrandBadge } from '@/components/ui/brand-badge';
import { Button } from '@/components/ui/button';
import { ProductImage } from '@/components/ui/product-image';
import { MAX_COMPARE_ITEMS, useCompareTray } from '@/lib/compare-tray';
import { formatMinorAmount, formatPrice, formatScore } from '@/lib/currency';
import { getMessages, localePath } from '@/lib/i18n';
import { cn } from '@/lib/utils';
import type {
    CategoryRef,
    ComparisonSummary,
    Currency,
    ExchangeRateMap,
    Locale,
    ProductSummary,
} from '@/types/picapare';

export interface RelatedCardsProps {
    locale: Locale;
    currency: Currency;
    exchangeRates: ExchangeRateMap;
    relatedCategory: CategoryRef | null;
    relatedProducts: ProductSummary[];
    relatedComparison: ComparisonSummary | null;
}

export function RelatedCards({
    locale,
    currency,
    exchangeRates,
    relatedCategory,
    relatedProducts,
    relatedComparison,
}: RelatedCardsProps) {
    const t = getMessages(locale);
    const { hasItem, getItems, toggleItem } = useCompareTray();

    if (!relatedCategory && !relatedComparison && relatedProducts.length === 0) {
        return null;
    }

    const handleToggleCompare = (product: ProductSummary) => {
        toggleItem({
            productSlug: product.slug,
            productId: product.id,
            name: product.name,
            brandName: product.brand.name,
            brandLogoUrl: product.brand.logoUrl,
            categorySlug: product.category.slug,
            variantSlug: product.defaultVariant?.slug ?? null,
            variantLabel: product.defaultVariant?.label ?? null,
            imageUrl: product.primaryImage?.url ?? null,
            overallScore: product.overallScore,
            priceAmountMinor: product.defaultVariant?.price.amountMinor ?? null,
            priceCurrency: product.defaultVariant?.price.currency ?? null,
            basePriceUsdCents: product.defaultVariant?.basePriceUsdCents ?? null,
        });
    };

    return (
        <aside className="flex flex-col gap-6 border-t border-border pt-8 text-start">
            <div className="flex flex-wrap items-end justify-between gap-3">
                <h2 className="text-xl font-semibold tracking-tight text-foreground">{t.blog.relatedTitle}</h2>
                {relatedCategory && (
                    <Link
                        href={localePath(locale, `c/${relatedCategory.slug}`)}
                        className="inline-flex items-center gap-1.5 border border-border bg-card px-3 py-1.5 font-mono text-[11px] font-medium text-foreground uppercase transition-colors hover:border-primary hover:text-primary"
                    >
                        <span>
                            {t.blog.browseCategory}: {relatedCategory.name}
                        </span>
                        <ArrowRightIcon className="size-3.5 rtl:rotate-180" />
                    </Link>
                )}
            </div>

            {relatedComparison && (
                <div className="flex flex-col gap-4 border border-border bg-card p-5">
                    <div className="flex flex-wrap items-center justify-between gap-2">
                        <div className="flex items-center gap-2">
                            <ScaleIcon className="size-4 text-primary" />
                            <span className="font-mono text-[10px] font-semibold tracking-[0.14em] text-primary uppercase">
                                {t.blog.relatedComparisonTitle}
                            </span>
                        </div>
                        <span className="inline-flex items-center gap-1 font-mono text-[10px] text-muted-foreground tabular-nums">
                            <EyeIcon className="size-3" />
                            {relatedComparison.viewsCount}
                        </span>
                    </div>

                    <div className="flex flex-col gap-4 lg:flex-row lg:items-center lg:justify-between">
                        <div className="min-w-0 flex-1">
                            <h3 className="text-lg font-semibold text-foreground">{relatedComparison.title}</h3>
                            <p className="mt-1 font-mono text-[11px] text-muted-foreground uppercase">
                                {relatedComparison.category.name} // {relatedComparison.items.length}{' '}
                                {t.common.products}
                            </p>
                        </div>

                        <Link
                            href={localePath(locale, `compare/s/${relatedComparison.shortSlug}`)}
                            className="inline-flex h-9 shrink-0 items-center justify-center gap-2 bg-primary px-4 font-mono text-xs font-medium tracking-wider text-primary-foreground uppercase transition-colors hover:bg-primary/90"
                        >
                            <span>{t.blog.openComparison}</span>
                            <ArrowRightIcon className="size-3.5 rtl:rotate-180" />
                        </Link>
                    </div>

                    <div className="grid grid-cols-2 gap-px border border-border bg-border sm:grid-cols-3 lg:grid-cols-4">
                        {relatedComparison.items.slice(0, 4).map((item) => (
                            <Link
                                key={`${relatedComparison.id}-${item.productId}`}
                                href={localePath(
                                    locale,
                                    item.variantSlug ? `p/${item.slug}?variant=${item.variantSlug}` : `p/${item.slug}`,
                                )}
                                className="flex flex-col gap-1.5 bg-background p-2.5 transition-colors hover:bg-muted/40"
                            >
                                <ProductImage
                                    src={item.primaryImage?.url}
                                    brandName={item.brandName}
                                    specs={item.previewSpecs}
                                    alt={item.name}
                                    categorySlug={relatedComparison.category.slug}
                                    className="aspect-[4/3] w-full border border-border"
                                />
                                <BrandBadge name={item.brandName} logoUrl={item.brandLogoUrl} size="xs" />
                                <p className="truncate text-xs font-medium text-foreground">{item.name}</p>
                                <div className="mt-auto flex items-center justify-between gap-1 font-mono text-[10px] tabular-nums">
                                    <span className="font-semibold text-primary">
                                        {item.overallScore !== null ? formatScore(item.overallScore) : '—'}
                                    </span>
                                    <span className="truncate text-muted-foreground">
                                        {item.price && item.price.amountMinor > 0
                                            ? formatMinorAmount(item.price.amountMinor, item.price.currency, locale)
                                            : t.common.noPrice}
                                    </span>
                                </div>
                            </Link>
                        ))}
                    </div>
                </div>
            )}

            {relatedProducts.length > 0 && (
                <div className="flex flex-col gap-3">
                    <h3 className="font-mono text-xs font-semibold tracking-[0.12em] text-muted-foreground uppercase">
                        {t.blog.relatedProductsTitle}
                    </h3>

                    <div className="grid grid-cols-1 gap-px border border-border bg-border sm:grid-cols-2 lg:grid-cols-4">
                        {relatedProducts.map((product) => {
                            const inTray = hasItem(product.category.slug, product.slug);
                            const trayFull = getItems(product.category.slug).length >= MAX_COMPARE_ITEMS;

                            return (
                                <article key={product.id} className="flex flex-col bg-card text-start">
                                    <Link
                                        href={localePath(locale, `p/${product.slug}`)}
                                        className="relative block border-b border-border bg-muted p-3"
                                    >
                                        <ProductImage
                                            src={product.primaryImage?.url}
                                            brandName={product.brand.name}
                                            specs={product.previewSpecs}
                                            alt={product.primaryImage?.altText || product.name}
                                            categorySlug={product.category.slug}
                                            className="aspect-[4/3] w-full"
                                        />
                                        {product.overallScore !== null && (
                                            <span className="absolute end-3 top-3 border border-border bg-background/95 px-1.5 py-0.5 font-mono text-xs font-semibold text-primary tabular-nums">
                                                {formatScore(product.overallScore)}
                                            </span>
                                        )}
                                    </Link>

                                    <div className="flex flex-1 flex-col gap-2 p-4">
                                        <div className="flex items-center justify-between gap-2">
                                            <BrandBadge
                                                name={product.brand.name}
                                                logoUrl={product.brand.logoUrl}
                                                size="sm"
                                            />
                                            <Badge variant="outline" className="rounded-none font-mono text-[9px]">
                                                {product.category.name}
                                            </Badge>
                                        </div>

                                        <Link
                                            href={localePath(locale, `p/${product.slug}`)}
                                            className="line-clamp-1 text-sm font-semibold text-foreground transition-colors hover:text-primary"
                                        >
                                            {product.name}
                                        </Link>

                                        <div className="mt-auto flex items-center justify-between gap-2 border-t border-border pt-3">
                                            <span className="truncate font-mono text-xs font-semibold text-foreground tabular-nums">
                                                {formatPrice(product.defaultVariant, currency, exchangeRates, locale)}
                                            </span>
                                            <Button
                                                type="button"
                                                size="xs"
                                                variant={inTray ? 'default' : 'outline'}
                                                disabled={!inTray && trayFull}
                                                onClick={() => handleToggleCompare(product)}
                                                className={cn(
                                                    'shrink-0 gap-1 rounded-none font-mono text-[10px] uppercase',
                                                    inTray && 'bg-primary text-primary-foreground',
                                                )}
                                            >
                                                {inTray ? (
                                                    <>
                                                        <CheckIcon className="size-3" />
                                                        {t.common.inCompare}
                                                    </>
                                                ) : (
                                                    <>
                                                        <PlusIcon className="size-3" />
                                                        {t.common.compare}
                                                    </>
                                                )}
                                            </Button>
                                        </div>
                                    </div>
                                </article>
                            );
                        })}
                    </div>
                </div>
            )}
        </aside>
    );
}

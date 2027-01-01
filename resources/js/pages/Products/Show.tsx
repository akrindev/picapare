import { Link, usePage } from '@inertiajs/react';
import { ArrowRightIcon, CheckIcon, PlusIcon, ScaleIcon } from 'lucide-react';
import { MotionSection } from '@/components/motion/motion-section';
import { BenchmarksPanel } from '@/components/product/BenchmarksPanel';
import { ImageGallery } from '@/components/product/ImageGallery';
import { ReviewCards } from '@/components/product/ReviewCards';
import { ScoreBreakdown } from '@/components/product/ScoreBreakdown';
import { SpecTable } from '@/components/product/SpecTable';
import { VariantSwitcher } from '@/components/product/VariantSwitcher';
import { BrandBadge } from '@/components/ui/brand-badge';
import { Button } from '@/components/ui/button';
import { ProductImage } from '@/components/ui/product-image';
import { PublicLayout } from '@/layouts/PublicLayout';
import { buildCompareUrl, MAX_COMPARE_ITEMS, useCompareTray } from '@/lib/compare-tray';
import { formatMinorAmount, formatPrice, formatScore, resolveVariantPrice } from '@/lib/currency';
import { getMessages, localePath } from '@/lib/i18n';
import { cn } from '@/lib/utils';
import type { ProductShowPageProps } from '@/types/picapare';

function formatShortDate(raw: string | null): string {
    if (!raw) return '';
    return raw.trim().slice(0, 10);
}

export default function ProductShow({
    product,
    brand,
    category,
    parentCategory,
    gallery,
    primaryImage,
    variants,
    activeVariant,
    effectiveSpecs,
    specGroups,
    reviews,
    benchmarks,
    rivals,
    scoringPresets,
    activeScores,
}: ProductShowPageProps) {
    const { locale, currency, exchangeRates } = usePage<ProductShowPageProps>().props;
    const t = getMessages(locale);
    const { hasItem, getItems, toggleItem } = useCompareTray();

    const inTray = hasItem(category.slug, product.slug);
    const trayFull = getItems(category.slug).length >= MAX_COMPARE_ITEMS;

    const handleToggleCompare = () => {
        toggleItem({
            productSlug: product.slug,
            productId: product.id,
            name: product.name,
            brandName: brand.name,
            brandLogoUrl: brand.logoUrl,
            categorySlug: category.slug,
            variantSlug: activeVariant?.slug ?? null,
            variantLabel: activeVariant?.label ?? null,
            imageUrl: primaryImage?.url ?? gallery[0]?.url ?? null,
            overallScore: product.overallScore,
            priceAmountMinor: activeVariant?.price.amountMinor ?? null,
            priceCurrency: activeVariant?.price.currency ?? null,
            basePriceUsdCents: activeVariant?.basePriceUsdCents ?? null,
        });
    };

    const directCompareUrl = buildCompareUrl(locale, category.slug, [
        {
            productSlug: product.slug,
            name: product.name,
            brandName: brand.name,
            brandLogoUrl: brand.logoUrl,
            categorySlug: category.slug,
            variantSlug: activeVariant?.slug ?? null,
        },
    ]);

    const resolvedActivePrice = resolveVariantPrice(activeVariant, currency, exchangeRates);
    const activePriceFormatted =
        resolvedActivePrice && resolvedActivePrice.amountMinor > 0
            ? formatMinorAmount(resolvedActivePrice.amountMinor, resolvedActivePrice.currency, locale)
            : '—';
    const priceCaption =
        !resolvedActivePrice || resolvedActivePrice.amountMinor <= 0
            ? t.common.noPrice
            : resolvedActivePrice.isRegionalOverride
              ? t.product.regionalPriceNote
              : resolvedActivePrice.currency !== 'USD'
                ? t.product.convertedPriceNote
                : null;
    const effectiveCompleteness = Math.max(
        0,
        Math.min(
            100,
            typeof activeScores.data_completeness === 'number' && Number.isFinite(activeScores.data_completeness)
                ? activeScores.data_completeness
                : product.dataCompleteness,
        ),
    );
    const activeOverall = activeVariant?.overallScore ?? product.overallScore;

    return (
        <PublicLayout activeCategorySlug={category.slug}>
            <section className="border-b border-border bg-card">
                <div className="mx-auto max-w-7xl px-4 py-8 sm:px-6 sm:py-10">
                    <nav
                        aria-label="Breadcrumb"
                        className="mb-6 flex flex-wrap items-center gap-2 font-mono text-[11px] text-muted-foreground"
                    >
                        <Link href={localePath(locale)} className="hover:text-primary">
                            {t.category.homeBreadcrumb}
                        </Link>
                        <span>/</span>
                        {parentCategory && (
                            <>
                                <Link
                                    href={localePath(locale, `c/${parentCategory.slug}`)}
                                    className="hover:text-primary"
                                >
                                    {parentCategory.name}
                                </Link>
                                <span>/</span>
                            </>
                        )}
                        <Link href={localePath(locale, `c/${category.slug}`)} className="hover:text-primary">
                            {category.name}
                        </Link>
                        <span>/</span>
                        <span className="text-foreground">{product.name}</span>
                    </nav>

                    <div className="grid grid-cols-1 gap-8 lg:grid-cols-12 lg:items-start">
                        <div className="lg:col-span-6">
                            <ImageGallery
                                gallery={gallery}
                                productName={product.name}
                                brandName={brand.name}
                                specs={effectiveSpecs}
                                categorySlug={category.slug}
                                activeVariantId={activeVariant?.id ?? null}
                                locale={locale}
                            />
                        </div>

                        <div className="flex flex-col gap-5 text-start lg:col-span-6">
                            <div className="flex flex-col gap-2.5">
                                <div className="flex flex-wrap items-center gap-2">
                                    <div className="inline-flex items-center rounded-none border border-border bg-background px-2 py-1">
                                        <BrandBadge name={brand.name} logoUrl={brand.logoUrl} size="md" showLabel />
                                    </div>
                                    <Link
                                        href={localePath(locale, `c/${category.slug}`)}
                                        className="font-mono text-[10px] tracking-[0.14em] text-primary uppercase hover:underline"
                                    >
                                        {category.name}
                                    </Link>
                                </div>

                                <h1 className="text-3xl font-semibold tracking-tight text-foreground sm:text-4xl">
                                    {product.name}
                                </h1>

                                {product.summary && (
                                    <p className="text-sm leading-relaxed text-muted-foreground">{product.summary}</p>
                                )}

                                <div className="flex flex-wrap items-center gap-x-4 gap-y-1.5 border-y border-border py-2.5 font-mono text-[11px] text-muted-foreground tabular-nums">
                                    <span>
                                        <span className="text-foreground/70">{t.product.modelCode}:</span>{' '}
                                        <span className="text-foreground">{product.modelCode}</span>
                                    </span>
                                    {product.gtin && (
                                        <span>
                                            <span className="text-foreground/70">{t.product.gtin}:</span>{' '}
                                            <span className="text-foreground">{product.gtin}</span>
                                        </span>
                                    )}
                                    {activeVariant?.sku && (
                                        <span>
                                            <span className="text-foreground/70">{t.product.sku}:</span>{' '}
                                            <span className="text-foreground">{activeVariant.sku}</span>
                                        </span>
                                    )}
                                    {product.releaseDate && (
                                        <span>
                                            <span className="text-foreground/70">{t.product.released}:</span>{' '}
                                            <span className="text-foreground">
                                                {formatShortDate(product.releaseDate)}
                                            </span>
                                        </span>
                                    )}
                                </div>
                            </div>

                            <div className="grid grid-cols-1 gap-px border border-border bg-border sm:grid-cols-12">
                                <div className="flex flex-col justify-between gap-1 bg-background p-4 sm:col-span-7">
                                    <span className="font-mono text-[10px] tracking-[0.14em] text-muted-foreground uppercase">
                                        {t.product.activeVariant}
                                    </span>
                                    <div className="flex flex-wrap items-baseline gap-2">
                                        <span className="font-mono text-2xl font-semibold text-foreground tabular-nums">
                                            {activePriceFormatted}
                                        </span>
                                        {resolvedActivePrice?.isRegionalOverride && (
                                            <span className="border border-primary/50 bg-primary/10 px-1.5 py-0.5 font-mono text-[9px] font-semibold tracking-wider text-primary uppercase">
                                                {t.common.regionalPrice}
                                            </span>
                                        )}
                                    </div>
                                    {priceCaption && (
                                        <span className="font-mono text-[10px] text-muted-foreground">
                                            {priceCaption}
                                        </span>
                                    )}
                                </div>

                                <div className="flex flex-col justify-between gap-2 bg-background p-4 sm:col-span-5">
                                    <div className="flex items-baseline justify-between gap-2">
                                        <span className="font-mono text-[10px] tracking-[0.14em] text-muted-foreground uppercase">
                                            {t.common.score}
                                        </span>
                                        <span className="font-mono text-2xl font-semibold text-primary tabular-nums">
                                            {formatScore(activeOverall)}
                                        </span>
                                    </div>
                                    <div className="flex flex-col gap-1">
                                        <div className="flex items-center justify-between font-mono text-[10px] text-muted-foreground tabular-nums">
                                            <span>{t.common.completeness}</span>
                                            <span>{Math.round(effectiveCompleteness)}%</span>
                                        </div>
                                        <div className="h-1 w-full bg-muted">
                                            <div
                                                className="h-full bg-foreground"
                                                style={{ width: `${effectiveCompleteness}%` }}
                                            />
                                        </div>
                                    </div>
                                </div>
                            </div>

                            <VariantSwitcher
                                locale={locale}
                                productSlug={product.slug}
                                variants={variants}
                                activeVariant={activeVariant}
                                currency={currency}
                                exchangeRates={exchangeRates}
                            />

                            <div className="flex flex-wrap items-center gap-2.5 pt-1">
                                <Button
                                    type="button"
                                    size="lg"
                                    variant={inTray ? 'default' : 'outline'}
                                    disabled={!inTray && trayFull}
                                    onClick={handleToggleCompare}
                                    className={cn(
                                        'gap-2 rounded-none font-mono text-xs tracking-wider uppercase',
                                        inTray && 'bg-primary text-primary-foreground',
                                    )}
                                >
                                    {inTray ? (
                                        <>
                                            <CheckIcon className="size-3.5" />
                                            <span>{t.common.inCompare}</span>
                                        </>
                                    ) : trayFull ? (
                                        <span>{t.common.compareFull}</span>
                                    ) : (
                                        <>
                                            <PlusIcon className="size-3.5" />
                                            <span>{t.common.compare}</span>
                                        </>
                                    )}
                                </Button>

                                <Link
                                    href={directCompareUrl}
                                    className="inline-flex h-9 items-center gap-2 border border-foreground bg-foreground px-4 font-mono text-xs font-medium tracking-wider text-background uppercase transition-colors hover:border-primary hover:bg-primary hover:text-primary-foreground"
                                >
                                    <ScaleIcon className="size-3.5" />
                                    <span>{t.product.compareDirect}</span>
                                    <ArrowRightIcon className="size-3.5 rtl:rotate-180" />
                                </Link>
                            </div>
                        </div>
                    </div>
                </div>
            </section>

            <MotionSection className="mx-auto max-w-7xl px-4 py-10 sm:px-6">
                <ScoreBreakdown
                    locale={locale}
                    activeScores={activeScores}
                    specGroups={specGroups}
                    scoringPresets={scoringPresets}
                    activeVariant={activeVariant}
                    rivals={rivals}
                    dataCompleteness={product.dataCompleteness}
                    currency={currency}
                    exchangeRates={exchangeRates}
                />
            </MotionSection>

            <MotionSection className="mx-auto max-w-7xl px-4 py-8 sm:px-6">
                <SpecTable locale={locale} specGroups={specGroups} />
            </MotionSection>

            {benchmarks.length > 0 && (
                <MotionSection className="mx-auto max-w-7xl px-4 py-8 sm:px-6">
                    <BenchmarksPanel
                        locale={locale}
                        benchmarks={benchmarks}
                        activeVariantId={activeVariant?.id ?? null}
                    />
                </MotionSection>
            )}

            <MotionSection className="mx-auto max-w-7xl px-4 py-8 sm:px-6">
                <ReviewCards locale={locale} reviews={reviews} />
            </MotionSection>

            <MotionSection className="mx-auto max-w-7xl px-4 py-10 sm:px-6">
                <div className="mb-5 flex flex-wrap items-end justify-between gap-3 border-b border-border pb-3 text-start">
                    <div>
                        <h2 className="text-xl font-semibold tracking-tight text-foreground">
                            {t.product.rivalsTitle}
                        </h2>
                        <p className="mt-1 text-xs text-muted-foreground">{t.product.rivalsSubtitle}</p>
                    </div>
                    <Link
                        href={localePath(locale, `c/${category.slug}`)}
                        className="inline-flex items-center gap-1.5 font-mono text-[11px] font-medium text-foreground uppercase hover:text-primary"
                    >
                        <span>{t.product.openCategory}</span>
                        <ArrowRightIcon className="size-3.5 rtl:rotate-180" />
                    </Link>
                </div>

                {rivals.length === 0 ? (
                    <div className="border border-border bg-card p-10 text-center font-mono text-xs text-muted-foreground">
                        {t.product.rivalsEmpty}
                    </div>
                ) : (
                    <div className="grid grid-cols-1 gap-px border border-border bg-border sm:grid-cols-2 lg:grid-cols-4">
                        {rivals.map((rival) => {
                            const headToHeadUrl = buildCompareUrl(locale, category.slug, [
                                {
                                    productSlug: product.slug,
                                    name: product.name,
                                    brandName: brand.name,
                                    categorySlug: category.slug,
                                    variantSlug: activeVariant?.slug ?? null,
                                },
                                {
                                    productSlug: rival.slug,
                                    name: rival.name,
                                    brandName: rival.brand.name,
                                    categorySlug: rival.category.slug,
                                    variantSlug: rival.defaultVariant?.slug ?? null,
                                },
                            ]);

                            return (
                                <article key={rival.id} className="flex flex-col bg-card text-start">
                                    <Link
                                        href={localePath(locale, `p/${rival.slug}`)}
                                        className="relative block border-b border-border bg-muted p-3"
                                    >
                                        <ProductImage
                                            src={rival.primaryImage?.url}
                                            brandName={rival.brand.name}
                                            specs={rival.previewSpecs}
                                            alt={rival.primaryImage?.altText || rival.name}
                                            categorySlug={category.slug}
                                            className="aspect-[4/3] w-full"
                                        />
                                        {rival.overallScore !== null && (
                                            <span className="absolute end-3 top-3 border border-border bg-background/95 px-1.5 py-0.5 font-mono text-xs font-semibold text-primary tabular-nums">
                                                {formatScore(rival.overallScore)}
                                            </span>
                                        )}
                                    </Link>

                                    <div className="flex flex-1 flex-col gap-2 p-4">
                                        <BrandBadge name={rival.brand.name} logoUrl={rival.brand.logoUrl} size="sm" />
                                        <Link
                                            href={localePath(locale, `p/${rival.slug}`)}
                                            className="line-clamp-1 text-sm font-semibold text-foreground transition-colors hover:text-primary"
                                        >
                                            {rival.name}
                                        </Link>
                                        <span className="font-mono text-xs font-semibold text-foreground tabular-nums">
                                            {formatPrice(rival.defaultVariant, currency, exchangeRates, locale)}
                                        </span>

                                        <div className="mt-auto border-t border-border pt-3">
                                            <Link
                                                href={headToHeadUrl}
                                                className="inline-flex w-full items-center justify-center gap-1.5 border border-border bg-background px-2.5 py-1.5 font-mono text-[10px] font-medium text-foreground uppercase transition-colors hover:border-primary hover:text-primary"
                                            >
                                                <ScaleIcon className="size-3" />
                                                <span className="truncate">{t.product.compareWithRival}</span>
                                                <ArrowRightIcon className="size-3 shrink-0 rtl:rotate-180" />
                                            </Link>
                                        </div>
                                    </div>
                                </article>
                            );
                        })}
                    </div>
                )}
            </MotionSection>
        </PublicLayout>
    );
}

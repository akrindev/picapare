import { Head, Link, router, usePage } from '@inertiajs/react';
import { EyeIcon, PlusIcon, ScaleIcon, Share2Icon } from 'lucide-react';
import { useCallback, useEffect, useMemo, useState } from 'react';
import { AdaptiveRadarOrHeatmap } from '@/components/charts/AdaptiveRadarOrHeatmap';
import { SortedScoreBarChart } from '@/components/charts/SortedScoreBarChart';
import { TradeOffScatterPlot } from '@/components/charts/TradeOffScatterPlot';
import {
    buildComparePathFromSlots,
    computeSlotMetrics,
    normalizePresets,
    VALUE_PRESET_SLUG,
} from '@/components/compare/compare-utils';
import { CompareToolbar, type ShareStatus } from '@/components/compare/CompareToolbar';
import { DesktopCompareMatrix } from '@/components/compare/DesktopCompareMatrix';
import { MobileCompareView } from '@/components/compare/MobileCompareView';
import { SearchModal } from '@/components/layout/SearchModal';
import { MotionSection } from '@/components/motion/motion-section';
import { BrandBadge } from '@/components/ui/brand-badge';
import { Button } from '@/components/ui/button';
import { ProductImage } from '@/components/ui/product-image';
import { PublicLayout } from '@/layouts/PublicLayout';
import { useCompareTray } from '@/lib/compare-tray';
import { formatScore } from '@/lib/currency';
import { getMessages, localePath } from '@/lib/i18n';
import type { CompareShowPageProps, CompareTrayItem, ProductSummary } from '@/types/picapare';

function readCookie(name: string): string | null {
    if (typeof document === 'undefined') return null;
    const prefix = `${name}=`;
    for (const part of document.cookie.split(';')) {
        const trimmed = part.trim();
        if (trimmed.startsWith(prefix)) {
            try {
                return decodeURIComponent(trimmed.slice(prefix.length));
            } catch {
                return trimmed.slice(prefix.length);
            }
        }
    }
    return null;
}

export default function CompareShow({
    category,
    specGroups,
    scoringPresets,
    items,
    needsSlotTwo,
    capped,
    maxItems,
    shortSlug,
    viewsCount,
}: CompareShowPageProps) {
    const { locale, dir, currency, exchangeRates } = usePage<CompareShowPageProps>().props;
    const t = getMessages(locale);
    const { replaceCategory } = useCompareTray();

    const presets = useMemo(
        () => normalizePresets(scoringPresets, specGroups, t.product.presetBalanced),
        [scoringPresets, specGroups, t.product.presetBalanced],
    );

    const [activePresetSlug, setActivePresetSlug] = useState<string>(presets[0]?.slug ?? 'balanced');
    const [diffOnly, setDiffOnly] = useState<boolean>(false);
    const [autoWinner, setAutoWinner] = useState<boolean>(true);
    const [deltaMode, setDeltaMode] = useState<boolean>(false);
    const [searchSpec, setSearchSpec] = useState<string>('');
    const [expandedGroups, setExpandedGroups] = useState<Record<number, boolean>>({});
    const [baselineProductId, setBaselineProductId] = useState<number | null>(items[0]?.productId ?? null);
    const [hoveredId, setHoveredId] = useState<number | null>(null);
    const [selectedId, setSelectedId] = useState<number | null>(null);
    const [addModalOpen, setAddModalOpen] = useState<boolean>(false);
    const [shareStatus, setShareStatus] = useState<ShareStatus>('idle');
    const [sharedUrl, setSharedUrl] = useState<string | null>(null);

    const highlightedId = hoveredId ?? selectedId;

    const handleSelectHighlight = useCallback((productId: number) => {
        setSelectedId((prev) => (prev === productId ? null : productId));
    }, []);

    const itemsSignature = useMemo(
        () => items.map((item) => `${item.productId}:${item.activeVariant?.id ?? 0}`).join(','),
        [items],
    );

    useEffect(() => {
        setSharedUrl(null);
        setShareStatus('idle');
    }, [itemsSignature]);

    useEffect(() => {
        if (selectedId !== null && !items.some((item) => item.productId === selectedId)) {
            setSelectedId(null);
        }
        if (hoveredId !== null && !items.some((item) => item.productId === hoveredId)) {
            setHoveredId(null);
        }
    }, [items, selectedId, hoveredId]);

    const effectivePresetSlug =
        activePresetSlug === VALUE_PRESET_SLUG || presets.some((p) => p.slug === activePresetSlug)
            ? activePresetSlug
            : (presets[0]?.slug ?? 'balanced');

    const effectiveBaselineId = items.some((item) => item.productId === baselineProductId)
        ? baselineProductId
        : (items[0]?.productId ?? null);

    useEffect(() => {
        if (!items.some((item) => item.productId === baselineProductId)) {
            setBaselineProductId(items[0]?.productId ?? null);
        }
    }, [items, baselineProductId]);

    const metrics = useMemo(
        () => computeSlotMetrics(items, effectivePresetSlug, presets, currency, exchangeRates, locale),
        [items, effectivePresetSlug, presets, currency, exchangeRates, locale],
    );

    const activePresetLabel =
        effectivePresetSlug === VALUE_PRESET_SLUG
            ? t.product.presetValue
            : effectivePresetSlug === 'balanced'
              ? t.product.presetBalanced
              : (presets.find((p) => p.slug === effectivePresetSlug)?.label ?? t.product.presetBalanced);

    const allExpanded = useMemo(
        () => specGroups.every((group) => expandedGroups[group.id] !== false),
        [specGroups, expandedGroups],
    );

    const handleToggleGroup = useCallback((groupId: number) => {
        setExpandedGroups((prev) => ({
            ...prev,
            [groupId]: prev[groupId] === false,
        }));
    }, []);

    const handleToggleExpandAll = useCallback(() => {
        const nextExpanded = !allExpanded;
        const map: Record<number, boolean> = {};
        for (const group of specGroups) {
            map[group.id] = nextExpanded;
        }
        setExpandedGroups(map);
    }, [allExpanded, specGroups]);

    const syncAndNavigate = useCallback(
        (nextEntries: { slug: string; variantSlug: string | null; trayItem?: CompareTrayItem }[]) => {
            const trayItems: CompareTrayItem[] = nextEntries.map((entry) => {
                if (entry.trayItem) return entry.trayItem;
                const existing = items.find((item) => item.slug === entry.slug);
                return {
                    productSlug: entry.slug,
                    productId: existing?.productId,
                    name: existing?.name ?? entry.slug,
                    brandName: existing?.brand.name ?? '',
                    brandLogoUrl: existing?.brand.logoUrl ?? null,
                    categorySlug: category.slug,
                    variantSlug: entry.variantSlug,
                    variantLabel: existing?.variants.find((v) => v.slug === entry.variantSlug)?.label ?? null,
                    imageUrl: existing?.primaryImage?.url ?? null,
                    overallScore: existing?.overallScore ?? null,
                    priceAmountMinor: existing?.activeVariant?.price.amountMinor ?? null,
                    priceCurrency: existing?.activeVariant?.price.currency ?? null,
                    basePriceUsdCents: existing?.activeVariant?.basePriceUsdCents ?? null,
                };
            });

            replaceCategory(category.slug, trayItems);
            const targetUrl = buildComparePathFromSlots(locale, category.slug, nextEntries);
            router.get(targetUrl, {}, { preserveScroll: true, preserveState: true });
        },
        [items, category.slug, locale, replaceCategory],
    );

    const handleAddProduct = useCallback(
        (product: ProductSummary) => {
            if (items.length >= maxItems || items.some((item) => item.slug === product.slug)) return;
            const currentEntries = items.map((item) => ({
                slug: item.slug,
                variantSlug: item.activeVariant?.slug ?? null,
            }));
            syncAndNavigate([
                ...currentEntries,
                {
                    slug: product.slug,
                    variantSlug: product.defaultVariant?.slug ?? null,
                    trayItem: {
                        productSlug: product.slug,
                        productId: product.id,
                        name: product.name,
                        brandName: product.brand.name,
                        brandLogoUrl: product.brand.logoUrl,
                        categorySlug: category.slug,
                        variantSlug: product.defaultVariant?.slug ?? null,
                        variantLabel: product.defaultVariant?.label ?? null,
                        imageUrl: product.primaryImage?.url ?? null,
                        overallScore: product.overallScore,
                        priceAmountMinor: product.defaultVariant?.price.amountMinor ?? null,
                        priceCurrency: product.defaultVariant?.price.currency ?? null,
                        basePriceUsdCents: product.defaultVariant?.basePriceUsdCents ?? null,
                    },
                },
            ]);
        },
        [items, maxItems, category.slug, syncAndNavigate],
    );

    const handleRemoveSlot = useCallback(
        (productId: number) => {
            const next = items
                .filter((item) => item.productId !== productId)
                .map((item) => ({
                    slug: item.slug,
                    variantSlug: item.activeVariant?.slug ?? null,
                }));
            syncAndNavigate(next);
        },
        [items, syncAndNavigate],
    );

    const handleMoveSlot = useCallback(
        (fromIndex: number, toIndex: number) => {
            if (toIndex < 0 || toIndex >= items.length || fromIndex === toIndex) return;
            const list = items.map((item) => ({
                slug: item.slug,
                variantSlug: item.activeVariant?.slug ?? null,
            }));
            const [moved] = list.splice(fromIndex, 1);
            list.splice(toIndex, 0, moved);
            syncAndNavigate(list);
        },
        [items, syncAndNavigate],
    );

    const handleSwitchVariant = useCallback(
        (productId: number, variantSlug: string) => {
            const next = items.map((item) => ({
                slug: item.slug,
                variantSlug: item.productId === productId ? variantSlug : (item.activeVariant?.slug ?? null),
            }));
            syncAndNavigate(next);
        },
        [items, syncAndNavigate],
    );

    const handleShare = useCallback(async () => {
        if (items.length < 2 || shareStatus === 'saving') return;
        setShareStatus('saving');
        try {
            const xsrf = readCookie('XSRF-TOKEN');
            const headers: Record<string, string> = {
                'Content-Type': 'application/json',
                Accept: 'application/json',
            };
            if (xsrf) {
                headers['X-XSRF-TOKEN'] = xsrf;
            }

            const response = await fetch('/compare/share', {
                method: 'POST',
                credentials: 'same-origin',
                headers,
                body: JSON.stringify({
                    category_slug: category.slug,
                    locale,
                    items: items.map((item) => ({
                        product_id: item.productId,
                        variant_id: item.activeVariant?.id ?? null,
                    })),
                }),
            });

            if (!response.ok) {
                setShareStatus('error');
                window.setTimeout(() => setShareStatus('idle'), 2800);
                return;
            }

            const data = (await response.json()) as { short_slug?: string; url?: string };
            if (!data.url) {
                setShareStatus('error');
                window.setTimeout(() => setShareStatus('idle'), 2800);
                return;
            }

            const absoluteUrl =
                typeof window !== 'undefined' && data.url.startsWith('/')
                    ? `${window.location.origin}${data.url}`
                    : data.url;
            setSharedUrl(absoluteUrl);
            let copied = false;
            try {
                if (typeof navigator !== 'undefined' && navigator.clipboard?.writeText) {
                    await navigator.clipboard.writeText(absoluteUrl);
                    copied = true;
                }
            } catch {
                copied = false;
            }
            setShareStatus(copied ? 'copied' : 'ready');
            if (copied) {
                window.setTimeout(() => setShareStatus('idle'), 3500);
            }
        } catch {
            setShareStatus('error');
            window.setTimeout(() => setShareStatus('idle'), 2800);
        }
    }, [items, shareStatus, category.slug, locale]);

    const chartScoreItems = useMemo(
        () =>
            metrics.map((metric) => ({
                productId: metric.slot.productId,
                slotIndex: metric.slotIndex,
                name: metric.slot.name,
                brandName: metric.slot.brand.name,
                overallScore: metric.displayScore,
                groupScores: metric.groupScores,
            })),
        [metrics],
    );

    const chartScatterItems = useMemo(
        () =>
            metrics.map((metric) => ({
                productId: metric.slot.productId,
                slotIndex: metric.slotIndex,
                name: metric.slot.name,
                brandName: metric.slot.brand.name,
                overallScore: metric.displayScore,
                groupScores: metric.groupScores,
                priceMinor: metric.priceMinor,
                effectiveSpecs: metric.slot.effectiveSpecs,
            })),
        [metrics],
    );

    const excludeSlugs = useMemo(() => items.map((item) => item.slug), [items]);
    const pageTitle =
        items.length >= 2
            ? `${items
                  .slice(0, 2)
                  .map((item) => item.name)
                  .join(' vs ')}${items.length > 2 ? ` +${items.length - 2}` : ''} — PICAPARE`
            : `${t.compare.title} ${category.name} — PICAPARE`;

    return (
        <PublicLayout activeCategorySlug={category.slug}>
            <Head title={pageTitle} />

            <section className="border-b border-border bg-card">
                <div className="mx-auto max-w-[1440px] px-4 py-6 sm:px-6 sm:py-8 text-start">
                    <nav
                        aria-label="Breadcrumb"
                        className="mb-4 flex flex-wrap items-center gap-2 font-mono text-[11px] text-muted-foreground"
                    >
                        <Link href={localePath(locale)} className="hover:text-primary">
                            {t.category.homeBreadcrumb}
                        </Link>
                        <span>/</span>
                        <Link href={localePath(locale, `c/${category.slug}`)} className="hover:text-primary">
                            {category.name}
                        </Link>
                        <span>/</span>
                        <span className="text-foreground">{t.compare.title}</span>
                    </nav>

                    <div className="flex flex-col gap-4 lg:flex-row lg:items-end lg:justify-between">
                        <div>
                            <p className="font-mono text-[10px] tracking-[0.16em] text-primary uppercase">
                                {t.compare.eyebrow}
                            </p>
                            <h1 className="mt-1.5 text-2xl font-semibold tracking-tight text-foreground sm:text-3xl">
                                {category.name} {t.compare.title}
                            </h1>
                            <p className="mt-1.5 max-w-2xl text-xs text-muted-foreground sm:text-sm">
                                {t.compare.subtitle}
                            </p>
                        </div>

                        <div className="flex flex-wrap items-center gap-2 font-mono text-[10px]">
                            <span className="border border-border bg-background px-2.5 py-1 text-foreground tabular-nums">
                                <ScaleIcon className="me-1.5 inline size-3 text-primary" aria-hidden="true" />
                                {items.length} / {maxItems} {t.compare.slotsCount}
                            </span>

                            {shortSlug && (
                                <span className="border border-primary/50 bg-primary/10 px-2.5 py-1 font-semibold text-primary uppercase">
                                    <Share2Icon className="me-1.5 inline size-3" aria-hidden="true" />
                                    {t.compare.sharedBadge}: {shortSlug}
                                </span>
                            )}

                            {typeof viewsCount === 'number' && viewsCount > 0 && (
                                <span className="border border-border bg-background px-2.5 py-1 text-muted-foreground tabular-nums">
                                    <EyeIcon className="me-1 inline size-3" aria-hidden="true" />
                                    {viewsCount} {t.compare.viewsLabel}
                                </span>
                            )}
                        </div>
                    </div>

                    {capped && (
                        <div className="mt-4 border border-primary/50 bg-primary/10 px-3 py-2 font-mono text-xs text-foreground">
                            {t.compare.cappedNotice}
                        </div>
                    )}
                </div>
            </section>

            <div className="mx-auto flex max-w-[1440px] flex-col gap-6 px-4 py-6 sm:px-6 sm:py-8">
                {items.length === 0 ? (
                    <div className="flex flex-col items-center justify-center gap-4 border border-dashed border-border bg-card px-6 py-16 text-center">
                        <ScaleIcon className="size-8 text-muted-foreground" aria-hidden="true" />
                        <div>
                            <h2 className="text-lg font-semibold text-foreground">{t.compare.emptyTitle}</h2>
                            <p className="mt-1 max-w-md text-xs text-muted-foreground">{t.compare.emptyDescription}</p>
                        </div>
                        <div className="flex flex-wrap items-center justify-center gap-2">
                            <Button
                                type="button"
                                onClick={() => setAddModalOpen(true)}
                                className="h-9 gap-1.5 rounded-none font-mono text-xs uppercase"
                            >
                                <PlusIcon className="size-3.5" />
                                <span>{t.compare.addProduct}</span>
                            </Button>
                            <Link
                                href={localePath(locale, `c/${category.slug}`)}
                                className="inline-flex h-9 items-center border border-border bg-background px-4 font-mono text-xs text-foreground uppercase hover:border-foreground"
                            >
                                {t.compare.browseCategory}
                            </Link>
                        </div>
                    </div>
                ) : needsSlotTwo || items.length === 1 ? (
                    <div className="grid grid-cols-1 gap-px border border-border bg-border md:grid-cols-2">
                        {metrics[0] && (
                            <div className="flex flex-col gap-4 bg-card p-6 text-start">
                                <div className="flex items-center justify-between">
                                    <span className="border border-primary bg-primary px-1.5 py-0.5 font-mono text-[10px] font-semibold text-primary-foreground">
                                        #1
                                    </span>
                                    <span className="font-mono text-xs font-semibold text-primary tabular-nums">
                                        {t.common.score} {formatScore(metrics[0].displayScore)}
                                    </span>
                                </div>
                                <ProductImage
                                    src={metrics[0].slot.primaryImage?.url}
                                    brandName={metrics[0].slot.brand.name}
                                    specs={metrics[0].slot.effectiveSpecs}
                                    alt={metrics[0].slot.name}
                                    categorySlug={category.slug}
                                    className="h-44 w-full border border-border"
                                />
                                <div>
                                    <BrandBadge
                                        name={metrics[0].slot.brand.name}
                                        logoUrl={metrics[0].slot.brand.logoUrl}
                                        size="sm"
                                    />
                                    <h2 className="mt-1 text-xl font-semibold text-foreground">
                                        {metrics[0].slot.name}
                                    </h2>
                                    <p className="mt-1 font-mono text-sm font-semibold text-foreground tabular-nums">
                                        {metrics[0].priceFormatted}
                                    </p>
                                </div>
                            </div>
                        )}

                        <div className="flex flex-col items-center justify-center gap-4 bg-card p-8 text-center">
                            <div className="flex size-12 items-center justify-center border border-dashed border-primary text-primary">
                                <PlusIcon className="size-6" />
                            </div>
                            <div>
                                <h2 className="text-lg font-semibold text-foreground">{t.compare.needsSlotTwoTitle}</h2>
                                <p className="mt-1 max-w-sm text-xs text-muted-foreground">
                                    {t.compare.needsSlotTwoDescription}
                                </p>
                            </div>
                            <div className="flex flex-wrap items-center justify-center gap-2">
                                <Button
                                    type="button"
                                    onClick={() => setAddModalOpen(true)}
                                    className="h-9 gap-1.5 rounded-none font-mono text-xs uppercase"
                                >
                                    <PlusIcon className="size-3.5" />
                                    <span>{t.compare.addProduct}</span>
                                </Button>
                                <Link
                                    href={localePath(locale, `c/${category.slug}`)}
                                    className="inline-flex h-9 items-center border border-border bg-background px-4 font-mono text-xs text-foreground uppercase hover:border-foreground"
                                >
                                    {t.compare.browseCategory}
                                </Link>
                            </div>
                        </div>
                    </div>
                ) : (
                    <>
                        <CompareToolbar
                            locale={locale}
                            presets={presets}
                            activePresetSlug={effectivePresetSlug}
                            onPresetChange={setActivePresetSlug}
                            diffOnly={diffOnly}
                            onToggleDiffOnly={() => setDiffOnly((prev) => !prev)}
                            autoWinner={autoWinner}
                            onToggleAutoWinner={() => setAutoWinner((prev) => !prev)}
                            deltaMode={deltaMode}
                            onToggleDeltaMode={() => setDeltaMode((prev) => !prev)}
                            searchSpec={searchSpec}
                            onSearchSpecChange={setSearchSpec}
                            allExpanded={allExpanded}
                            onToggleExpandAll={handleToggleExpandAll}
                            itemCount={items.length}
                            maxItems={maxItems}
                            onOpenAddModal={() => setAddModalOpen(true)}
                            onShare={() => void handleShare()}
                            onDismissSharedUrl={() => {
                                setSharedUrl(null);
                                setShareStatus('idle');
                            }}
                            shareStatus={shareStatus}
                            sharedUrl={sharedUrl}
                        />

                        <div className="hidden md:block">
                            <DesktopCompareMatrix
                                metrics={metrics}
                                specGroups={specGroups}
                                categorySlug={category.slug}
                                locale={locale}
                                dir={dir}
                                currency={currency}
                                baselineId={effectiveBaselineId}
                                highlightedId={highlightedId}
                                isValuePreset={effectivePresetSlug === VALUE_PRESET_SLUG}
                                diffOnly={diffOnly}
                                autoWinner={autoWinner}
                                deltaMode={deltaMode}
                                searchSpec={searchSpec}
                                expandedGroups={expandedGroups}
                                onToggleGroup={handleToggleGroup}
                                onPinBaseline={setBaselineProductId}
                                onMoveSlot={handleMoveSlot}
                                onRemoveSlot={handleRemoveSlot}
                                onSwitchVariant={handleSwitchVariant}
                                onHover={setHoveredId}
                                onSelect={handleSelectHighlight}
                            />
                        </div>

                        <div className="md:hidden">
                            <MobileCompareView
                                metrics={metrics}
                                specGroups={specGroups}
                                categorySlug={category.slug}
                                locale={locale}
                                dir={dir}
                                currency={currency}
                                baselineId={effectiveBaselineId}
                                isValuePreset={effectivePresetSlug === VALUE_PRESET_SLUG}
                                diffOnly={diffOnly}
                                autoWinner={autoWinner}
                                deltaMode={deltaMode}
                                searchSpec={searchSpec}
                                expandedGroups={expandedGroups}
                                onToggleGroup={handleToggleGroup}
                                onPinBaseline={setBaselineProductId}
                                onSwitchVariant={handleSwitchVariant}
                            />
                        </div>

                        <MotionSection className="flex flex-col gap-4 pt-2">
                            <div className="flex flex-col gap-1 border-b border-border pb-3 text-start sm:flex-row sm:items-end sm:justify-between">
                                <div>
                                    <p className="font-mono text-[10px] tracking-[0.16em] text-primary uppercase">
                                        {t.compare.chartsEyebrow}
                                    </p>
                                    <h2 className="mt-1 text-xl font-semibold tracking-tight text-foreground">
                                        {t.compare.chartsTitle}
                                    </h2>
                                </div>
                                <p className="font-mono text-[10px] text-muted-foreground">
                                    {t.compare.legendSelectHint}
                                </p>
                            </div>

                            <div className="grid grid-cols-1 gap-4 lg:grid-cols-2">
                                <SortedScoreBarChart
                                    items={chartScoreItems}
                                    specGroups={specGroups}
                                    baselineId={effectiveBaselineId}
                                    highlightedId={highlightedId}
                                    onHover={setHoveredId}
                                    onSelect={handleSelectHighlight}
                                    activePresetLabel={activePresetLabel}
                                    locale={locale}
                                    dir={dir}
                                />

                                <AdaptiveRadarOrHeatmap
                                    items={chartScoreItems}
                                    specGroups={specGroups}
                                    baselineId={effectiveBaselineId}
                                    highlightedId={highlightedId}
                                    onHover={setHoveredId}
                                    onSelect={handleSelectHighlight}
                                    locale={locale}
                                    dir={dir}
                                />
                            </div>

                            <TradeOffScatterPlot
                                items={chartScatterItems}
                                specGroups={specGroups}
                                currency={currency}
                                locale={locale}
                                baselineId={effectiveBaselineId}
                                highlightedId={highlightedId}
                                onHover={setHoveredId}
                                onSelect={handleSelectHighlight}
                            />
                        </MotionSection>
                    </>
                )}
            </div>

            <SearchModal
                open={addModalOpen}
                onOpenChange={setAddModalOpen}
                categorySlug={category.slug}
                onSelectProduct={handleAddProduct}
                excludeProductSlugs={excludeSlugs}
                titleOverride={t.compare.addModalTitle}
                descriptionOverride={t.compare.addModalDescription}
            />
        </PublicLayout>
    );
}

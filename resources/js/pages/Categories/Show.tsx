import { Head, Link, router, usePage } from '@inertiajs/react';
import {
    ArrowRightIcon,
    CheckIcon,
    ChevronDownIcon,
    ChevronLeftIcon,
    ChevronRightIcon,
    EyeIcon,
    PlusIcon,
    SlidersHorizontalIcon,
    XIcon,
} from 'lucide-react';
import { useEffect, useMemo, useState } from 'react';
import { CategoryDrawing } from '@/components/illustrations/CategoryDrawing';
import { MotionSection } from '@/components/motion/motion-section';
import { Badge } from '@/components/ui/badge';
import { BrandBadge } from '@/components/ui/brand-badge';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { ProductImage } from '@/components/ui/product-image';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Sheet, SheetContent, SheetHeader, SheetTitle, SheetTrigger } from '@/components/ui/sheet';
import { PublicLayout } from '@/layouts/PublicLayout';
import { editorialCoverCategory } from '@/lib/blog';
import { MAX_COMPARE_ITEMS, useCompareTray } from '@/lib/compare-tray';
import { formatPrice, formatScore } from '@/lib/currency';
import { getMessages, localePath } from '@/lib/i18n';
import { cn } from '@/lib/utils';
import type { Brand, CategoryShowPageProps, FilterDefinition, ProductSummary } from '@/types/picapare';

const SORT_VALUES = ['newest', 'score_desc', 'price_asc', 'price_desc', 'completeness_desc', 'name_asc'] as const;

type SortValue = (typeof SORT_VALUES)[number];

const INITIAL_VISIBLE_BRANDS = 10;
const INITIAL_VISIBLE_OPTIONS = 8;
const OPTION_SEARCH_THRESHOLD = 16;
const DEFAULT_EXPANDED_FACETS = 3;

function isFacetEmpty(facet: FilterDefinition): boolean {
    const isNumeric = facet.dataType === 'number' || facet.dataType === 'integer';
    if (isNumeric) {
        return facet.minValue === null && facet.maxValue === null;
    }
    if (facet.dataType === 'boolean') {
        return facet.options.length === 0;
    }
    return facet.options.length === 0;
}

function isFacetActive(facet: FilterDefinition, draftFilters: Record<string, string>): boolean {
    const isNumeric = facet.dataType === 'number' || facet.dataType === 'integer';
    if (isNumeric) {
        return Boolean(draftFilters[`filter[${facet.key}_min]`] || draftFilters[`filter[${facet.key}_max]`]);
    }
    return Boolean(draftFilters[`filter[${facet.key}]`]);
}

function FilterSidebarContent({
    brands,
    filterDefinitions,
    draftFilters,
    onUpdate,
    onToggleBrand,
    onApply,
    onReset,
    locale,
}: {
    brands: Brand[];
    filterDefinitions: FilterDefinition[];
    draftFilters: Record<string, string>;
    onUpdate: (key: string, value: string | null) => void;
    onToggleBrand: (slug: string) => void;
    onApply: () => void;
    onReset: () => void;
    locale: CategoryShowPageProps['locale'];
}) {
    const t = getMessages(locale);
    const [brandsOpen, setBrandsOpen] = useState(true);
    const [brandQuery, setBrandQuery] = useState('');
    const [showAllBrands, setShowAllBrands] = useState(false);
    const [openFacets, setOpenFacets] = useState<Record<string, boolean>>({});
    const [optionQueries, setOptionQueries] = useState<Record<string, string>>({});
    const [expandedOptions, setExpandedOptions] = useState<Record<string, boolean>>({});

    const selectedBrands = useMemo(
        () =>
            (draftFilters.brand ?? '')
                .split(',')
                .map((s) => s.trim())
                .filter(Boolean),
        [draftFilters.brand],
    );

    const visibleBrands = useMemo(() => {
        const needle = brandQuery.trim().toLowerCase();
        const selectedSet = new Set(selectedBrands);
        const filtered = needle
            ? brands.filter(
                  (brand) => brand.name.toLowerCase().includes(needle) || brand.slug.toLowerCase().includes(needle),
              )
            : brands;
        const pinned = filtered.filter((brand) => selectedSet.has(brand.slug));
        const rest = filtered.filter((brand) => !selectedSet.has(brand.slug));
        const ordered = [...pinned, ...rest];
        if (!needle && !showAllBrands && ordered.length > INITIAL_VISIBLE_BRANDS) {
            const limit = Math.max(INITIAL_VISIBLE_BRANDS, pinned.length);
            return ordered.slice(0, limit);
        }
        return ordered;
    }, [brands, brandQuery, selectedBrands, showAllBrands]);

    const nonEmptyFacets = useMemo(
        () => filterDefinitions.filter((facet) => !isFacetEmpty(facet)),
        [filterDefinitions],
    );

    const toggleFacet = (key: string, currentlyOpen: boolean) => {
        setOpenFacets((prev) => ({ ...prev, [key]: !currentlyOpen }));
    };

    const brandOverflowActive =
        showAllBrands || (brandQuery.trim().length > 0 && visibleBrands.length > INITIAL_VISIBLE_BRANDS);

    return (
        <div className="flex min-h-0 flex-1 flex-col text-start">
            <div className="flex-1 overflow-y-auto px-4 py-4">
                <div className="flex flex-col gap-4">
                    <div className="flex flex-col gap-1.5">
                        <label className="font-mono text-[10px] tracking-widest text-muted-foreground uppercase">
                            {t.common.search}
                        </label>
                        <Input
                            value={draftFilters.q ?? ''}
                            onChange={(event) => onUpdate('q', event.target.value)}
                            placeholder={t.category.searchInCategory}
                            onKeyDown={(event) => {
                                if (event.key === 'Enter') onApply();
                            }}
                            className="h-8 rounded-none bg-background font-mono text-xs"
                        />
                    </div>

                    {brands.length > 0 && (
                        <div className="flex flex-col gap-2 border-t border-border pt-3.5">
                            <button
                                type="button"
                                aria-expanded={brandsOpen}
                                onClick={() => setBrandsOpen((prev) => !prev)}
                                className="flex w-full cursor-pointer items-center justify-between gap-2 text-start"
                            >
                                <span className="inline-flex items-center gap-1.5 font-mono text-[10px] tracking-widest text-muted-foreground uppercase">
                                    <span>
                                        {t.category.brandsLabel} ({brands.length})
                                    </span>
                                    {selectedBrands.length > 0 && (
                                        <span className="size-1.5 shrink-0 bg-primary" aria-hidden="true" />
                                    )}
                                </span>
                                <ChevronDownIcon
                                    className={cn(
                                        'size-3.5 shrink-0 text-muted-foreground transition-transform',
                                        !brandsOpen && '-rotate-90 rtl:rotate-90',
                                    )}
                                />
                            </button>

                            {brandsOpen && (
                                <div className="flex flex-col gap-2">
                                    {brands.length > INITIAL_VISIBLE_BRANDS && (
                                        <Input
                                            value={brandQuery}
                                            onChange={(event) => setBrandQuery(event.target.value)}
                                            placeholder={t.category.filterBrandsPlaceholder}
                                            className="h-7 rounded-none bg-background font-mono text-[11px]"
                                        />
                                    )}

                                    <div
                                        className={cn(
                                            'flex flex-wrap gap-1.5',
                                            brandOverflowActive && 'max-h-52 overflow-y-auto pe-1',
                                        )}
                                    >
                                        {visibleBrands.map((brand) => {
                                            const active = selectedBrands.includes(brand.slug);
                                            return (
                                                <button
                                                    key={brand.id}
                                                    type="button"
                                                    onClick={() => onToggleBrand(brand.slug)}
                                                    className={cn(
                                                        'inline-flex cursor-pointer items-center gap-1.5 border px-2 py-1 text-[11px] font-medium transition-colors',
                                                        active
                                                            ? 'border-primary bg-primary text-primary-foreground'
                                                            : 'border-border bg-background text-foreground hover:border-foreground',
                                                    )}
                                                >
                                                    <BrandBadge
                                                        name={brand.name}
                                                        logoUrl={brand.logoUrl}
                                                        size="xs"
                                                        showLabel
                                                        inverted={active}
                                                    />
                                                </button>
                                            );
                                        })}
                                    </div>

                                    {brandQuery.trim().length === 0 && brands.length > INITIAL_VISIBLE_BRANDS && (
                                        <button
                                            type="button"
                                            onClick={() => setShowAllBrands((prev) => !prev)}
                                            className="w-fit cursor-pointer font-mono text-[10px] font-medium text-primary hover:underline"
                                        >
                                            {showAllBrands
                                                ? t.category.showFewer
                                                : `+ ${t.category.showAll} (${brands.length})`}
                                        </button>
                                    )}
                                </div>
                            )}
                        </div>
                    )}

                    {nonEmptyFacets.map((facet, index) => {
                        const isNumeric = facet.dataType === 'number' || facet.dataType === 'integer';
                        const minKey = `filter[${facet.key}_min]`;
                        const maxKey = `filter[${facet.key}_max]`;
                        const exactKey = `filter[${facet.key}]`;
                        const active = isFacetActive(facet, draftFilters);
                        const defaultOpen = index < DEFAULT_EXPANDED_FACETS || active;
                        const isOpen = openFacets[facet.key] ?? defaultOpen;

                        const activeOption = draftFilters[exactKey] ?? '';
                        const optionQuery = (optionQueries[facet.key] ?? '').trim().toLowerCase();
                        const showAllOpts = Boolean(expandedOptions[facet.key]);
                        const filteredOptions = optionQuery
                            ? facet.options.filter((opt) => opt.toLowerCase().includes(optionQuery))
                            : facet.options;
                        const pinnedOption =
                            activeOption && filteredOptions.includes(activeOption) ? [activeOption] : [];
                        const otherOptions = filteredOptions.filter((opt) => opt !== activeOption);
                        const orderedOptions = [...pinnedOption, ...otherOptions];
                        const visibleOptions =
                            !optionQuery && !showAllOpts && orderedOptions.length > INITIAL_VISIBLE_OPTIONS
                                ? orderedOptions.slice(0, Math.max(INITIAL_VISIBLE_OPTIONS, pinnedOption.length))
                                : orderedOptions;
                        const optionOverflowActive =
                            showAllOpts || (optionQuery.length > 0 && visibleOptions.length > INITIAL_VISIBLE_OPTIONS);

                        return (
                            <div key={facet.id} className="flex flex-col gap-2 border-t border-border pt-3.5">
                                <button
                                    type="button"
                                    aria-expanded={isOpen}
                                    onClick={() => toggleFacet(facet.key, isOpen)}
                                    className="flex w-full cursor-pointer items-center justify-between gap-2 text-start"
                                >
                                    <span className="inline-flex min-w-0 items-center gap-1.5">
                                        <span
                                            className="truncate text-xs font-medium text-foreground"
                                            title={facet.tooltip || undefined}
                                        >
                                            {facet.label}
                                        </span>
                                        {facet.unit && (
                                            <span className="shrink-0 font-mono text-[10px] text-muted-foreground">
                                                {facet.unit}
                                            </span>
                                        )}
                                        {active && <span className="size-1.5 shrink-0 bg-primary" aria-hidden="true" />}
                                    </span>
                                    <ChevronDownIcon
                                        className={cn(
                                            'size-3.5 shrink-0 text-muted-foreground transition-transform',
                                            !isOpen && '-rotate-90 rtl:rotate-90',
                                        )}
                                    />
                                </button>

                                {isOpen && (
                                    <div className="flex flex-col gap-2">
                                        {isNumeric && (
                                            <div className="grid grid-cols-2 gap-1.5">
                                                <Input
                                                    type="number"
                                                    step={facet.dataType === 'integer' ? '1' : 'any'}
                                                    value={draftFilters[minKey] ?? ''}
                                                    onChange={(event) => onUpdate(minKey, event.target.value)}
                                                    placeholder={
                                                        facet.minValue !== null
                                                            ? `${t.common.min} ${facet.minValue}`
                                                            : t.common.min
                                                    }
                                                    className="h-8 rounded-none bg-background font-mono text-xs tabular-nums"
                                                />
                                                <Input
                                                    type="number"
                                                    step={facet.dataType === 'integer' ? '1' : 'any'}
                                                    value={draftFilters[maxKey] ?? ''}
                                                    onChange={(event) => onUpdate(maxKey, event.target.value)}
                                                    placeholder={
                                                        facet.maxValue !== null
                                                            ? `${t.common.max} ${facet.maxValue}`
                                                            : t.common.max
                                                    }
                                                    className="h-8 rounded-none bg-background font-mono text-xs tabular-nums"
                                                />
                                            </div>
                                        )}

                                        {facet.dataType === 'boolean' && (
                                            <div className="grid grid-cols-3 gap-px border border-border bg-border">
                                                {[
                                                    { label: t.common.any, value: '' },
                                                    { label: t.common.yes, value: 'true' },
                                                    { label: t.common.no, value: 'false' },
                                                ].map((option) => {
                                                    const isSelected = (draftFilters[exactKey] ?? '') === option.value;
                                                    return (
                                                        <button
                                                            key={option.value || 'any'}
                                                            type="button"
                                                            onClick={() => onUpdate(exactKey, option.value || null)}
                                                            className={cn(
                                                                'cursor-pointer py-1.5 font-mono text-[10px] uppercase transition-colors',
                                                                isSelected
                                                                    ? 'bg-foreground text-background'
                                                                    : 'bg-background text-muted-foreground hover:text-foreground',
                                                            )}
                                                        >
                                                            {option.label}
                                                        </button>
                                                    );
                                                })}
                                            </div>
                                        )}

                                        {!isNumeric && facet.dataType !== 'boolean' && facet.options.length > 0 && (
                                            <>
                                                {facet.options.length > OPTION_SEARCH_THRESHOLD && (
                                                    <Input
                                                        value={optionQueries[facet.key] ?? ''}
                                                        onChange={(event) =>
                                                            setOptionQueries((prev) => ({
                                                                ...prev,
                                                                [facet.key]: event.target.value,
                                                            }))
                                                        }
                                                        placeholder={t.category.filterOptionsPlaceholder}
                                                        className="h-7 rounded-none bg-background font-mono text-[11px]"
                                                    />
                                                )}

                                                <div
                                                    className={cn(
                                                        'flex flex-wrap gap-1.5',
                                                        optionOverflowActive && 'max-h-44 overflow-y-auto pe-1',
                                                    )}
                                                >
                                                    {visibleOptions.map((option) => {
                                                        const isSelected = activeOption === option;
                                                        return (
                                                            <button
                                                                key={option}
                                                                type="button"
                                                                onClick={() =>
                                                                    onUpdate(exactKey, isSelected ? null : option)
                                                                }
                                                                className={cn(
                                                                    'cursor-pointer border px-2 py-1 font-mono text-[10px] transition-colors',
                                                                    isSelected
                                                                        ? 'border-primary bg-primary text-primary-foreground'
                                                                        : 'border-border bg-background text-muted-foreground hover:border-foreground hover:text-foreground',
                                                                )}
                                                            >
                                                                {option}
                                                            </button>
                                                        );
                                                    })}
                                                </div>

                                                {!optionQuery && facet.options.length > INITIAL_VISIBLE_OPTIONS && (
                                                    <button
                                                        type="button"
                                                        onClick={() =>
                                                            setExpandedOptions((prev) => ({
                                                                ...prev,
                                                                [facet.key]: !prev[facet.key],
                                                            }))
                                                        }
                                                        className="w-fit cursor-pointer font-mono text-[10px] font-medium text-primary hover:underline"
                                                    >
                                                        {showAllOpts
                                                            ? t.category.showFewer
                                                            : `+ ${t.category.showAll} (${facet.options.length})`}
                                                    </button>
                                                )}
                                            </>
                                        )}
                                    </div>
                                )}
                            </div>
                        );
                    })}
                </div>
            </div>

            <div className="grid shrink-0 grid-cols-2 gap-2 border-t border-border bg-card px-4 py-3">
                <Button type="button" variant="outline" size="sm" className="rounded-none" onClick={onReset}>
                    {t.common.reset}
                </Button>
                <Button type="button" size="sm" className="rounded-none" onClick={onApply}>
                    {t.common.apply}
                </Button>
            </div>
        </div>
    );
}

export default function CategoryShow({
    category,
    parent,
    isHub,
    subCategories,
    filterDefinitions,
    brands,
    products,
    activeFilters,
    featuredComparisons,
    relatedPosts,
}: CategoryShowPageProps) {
    const { locale, dir, currency, exchangeRates } = usePage<CategoryShowPageProps>().props;
    const t = getMessages(locale);
    const { hasItem, getItems, toggleItem } = useCompareTray();

    const [draftFilters, setDraftFilters] = useState<Record<string, string>>(activeFilters);
    const [drawerOpen, setDrawerOpen] = useState(false);

    useEffect(() => {
        setDraftFilters(activeFilters);
    }, [activeFilters]);

    const currentSort: SortValue = SORT_VALUES.includes((activeFilters.sort ?? 'newest') as SortValue)
        ? (activeFilters.sort as SortValue)
        : 'newest';

    const visitWithFilters = (nextParams: Record<string, string>) => {
        const cleaned: Record<string, string> = {};
        for (const [key, value] of Object.entries(nextParams)) {
            const trimmed = value.trim();
            if (trimmed.length > 0) {
                cleaned[key] = trimmed;
            }
        }
        router.get(localePath(locale, `c/${category.slug}`), cleaned, {
            preserveState: true,
            preserveScroll: false,
        });
    };

    const handleUpdateDraft = (key: string, value: string | null) => {
        setDraftFilters((prev) => {
            const next = { ...prev };
            if (!value || value.trim().length === 0) {
                delete next[key];
            } else {
                next[key] = value;
            }
            return next;
        });
    };

    const handleToggleBrand = (slug: string) => {
        const current = (draftFilters.brand ?? '')
            .split(',')
            .map((s) => s.trim())
            .filter(Boolean);
        const exists = current.includes(slug);
        const updated = exists ? current.filter((item) => item !== slug) : [...current, slug];
        handleUpdateDraft('brand', updated.length > 0 ? updated.join(',') : null);
    };

    const handleApply = () => {
        setDrawerOpen(false);
        visitWithFilters(draftFilters);
    };

    const handleReset = () => {
        setDrawerOpen(false);
        setDraftFilters({});
        visitWithFilters({});
    };

    const handleRemoveActiveChip = (key: string) => {
        const next = { ...activeFilters };
        delete next[key];
        visitWithFilters(next);
    };

    const handleSortChange = (value: string | null) => {
        if (!value) return;
        const next = { ...activeFilters };
        if (value === 'newest') {
            delete next.sort;
        } else {
            next.sort = value;
        }
        visitWithFilters(next);
    };

    const handleToggleCompare = (product: ProductSummary) => {
        toggleItem({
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
        });
    };

    const activeChipEntries = Object.entries(activeFilters).filter(([key]) => key !== 'sort');
    const trayFull = getItems(category.slug).length >= MAX_COMPARE_ITEMS;
    const eyebrow = category.landingConfig?.heroEyebrow ?? (isHub ? t.category.hubEyebrow : t.category.leafEyebrow);
    const highlights = Array.isArray(category.landingConfig?.highlights) ? category.landingConfig.highlights : [];
    const presets = Array.isArray(category.scoringPresets) ? category.scoringPresets : [];

    return (
        <PublicLayout activeCategorySlug={category.slug}>
            <Head title={`${category.name} — PICAPARE`} />

            <section className="border-b border-border bg-card">
                <div className="mx-auto max-w-7xl px-4 py-10 sm:px-6">
                    <nav
                        aria-label="Breadcrumb"
                        className="mb-4 flex flex-wrap items-center gap-2 font-mono text-[11px] text-muted-foreground"
                    >
                        <Link href={localePath(locale)} className="hover:text-primary">
                            {t.category.homeBreadcrumb}
                        </Link>
                        <span>/</span>
                        {parent && (
                            <>
                                <Link href={localePath(locale, `c/${parent.slug}`)} className="hover:text-primary">
                                    {parent.name}
                                </Link>
                                <span>/</span>
                            </>
                        )}
                        <span className="text-foreground">{category.name}</span>
                    </nav>

                    <div className="flex flex-col gap-4 text-start lg:flex-row lg:items-end lg:justify-between">
                        <div className="flex max-w-3xl flex-col gap-2.5">
                            <div className="inline-flex w-fit items-center gap-2 border border-border bg-background px-2 py-0.5 font-mono text-[10px] tracking-[0.16em] text-primary uppercase">
                                <span className="size-1.5 bg-primary" aria-hidden="true" />
                                <span>{eyebrow}</span>
                            </div>
                            <h1 className="text-3xl font-semibold tracking-tight text-foreground sm:text-4xl">
                                {category.name}
                            </h1>
                            <p className="text-sm leading-relaxed text-muted-foreground">{category.tagline}</p>

                            {highlights.length > 0 && (
                                <div className="flex flex-wrap gap-1.5 pt-1">
                                    {highlights.map((item) => (
                                        <span
                                            key={item}
                                            className="border border-border bg-background px-2 py-0.5 font-mono text-[10px] text-muted-foreground"
                                        >
                                            {item}
                                        </span>
                                    ))}
                                </div>
                            )}
                        </div>

                        {isHub ? (
                            <div className="w-full lg:w-72">
                                <CategoryDrawing slug={category.slug} />
                            </div>
                        ) : (
                            <div className="flex flex-col items-start gap-2 lg:items-end">
                                <div className="border border-border bg-background px-3 py-2 font-mono text-xs tabular-nums">
                                    <span className="font-semibold text-foreground">{products.total}</span>{' '}
                                    <span className="text-muted-foreground uppercase">{t.category.productsCount}</span>
                                </div>
                                {presets.length > 0 && (
                                    <div className="flex flex-wrap items-center gap-1">
                                        <span className="me-1 font-mono text-[10px] text-muted-foreground uppercase">
                                            {t.category.scoringPresetsLabel}:
                                        </span>
                                        {presets.map((preset) => (
                                            <Badge
                                                key={preset.slug}
                                                variant="outline"
                                                className="rounded-none font-mono text-[9px] uppercase"
                                            >
                                                {preset.label}
                                            </Badge>
                                        ))}
                                    </div>
                                )}
                            </div>
                        )}
                    </div>
                </div>
            </section>

            {isHub ? (
                <MotionSection className="mx-auto max-w-7xl px-4 py-12 sm:px-6">
                    <div className="mb-5 flex items-end justify-between border-b border-border pb-3 text-start">
                        <h2 className="text-xl font-semibold tracking-tight text-foreground">
                            {t.category.subCategoriesTitle}
                        </h2>
                        <span className="font-mono text-[11px] text-muted-foreground tabular-nums">
                            {subCategories.length}
                        </span>
                    </div>

                    {subCategories.length === 0 ? (
                        <div className="border border-border bg-card p-10 text-center font-mono text-xs text-muted-foreground">
                            {t.category.subCategoriesEmpty}
                        </div>
                    ) : (
                        <div className="grid grid-cols-1 gap-px border border-border bg-border md:grid-cols-2 lg:grid-cols-3">
                            {subCategories.map((sub) => (
                                <Link
                                    key={sub.id}
                                    href={localePath(locale, `c/${sub.slug}`)}
                                    className="group flex flex-col gap-3 bg-card p-6 text-start transition-colors hover:bg-muted/50"
                                >
                                    <div className="flex items-center justify-between gap-2">
                                        <span className="font-mono text-[10px] tracking-widest text-primary uppercase">
                                            /{sub.slug}
                                        </span>
                                        <Badge
                                            variant="outline"
                                            className="rounded-none font-mono text-[10px] tabular-nums"
                                        >
                                            {sub.productCount} {t.category.productsCount}
                                        </Badge>
                                    </div>
                                    <h3 className="text-xl font-semibold text-foreground transition-colors group-hover:text-primary">
                                        {sub.name}
                                    </h3>
                                    <p className="text-xs leading-relaxed text-muted-foreground">{sub.tagline}</p>
                                    <div className="mt-auto inline-flex items-center gap-1.5 border-t border-border pt-3 font-mono text-[11px] font-medium text-foreground uppercase group-hover:text-primary">
                                        <span>{t.home.leafBadge}</span>
                                        <ArrowRightIcon className="size-3.5 transition-transform group-hover:translate-x-0.5 rtl:rotate-180 rtl:group-hover:-translate-x-0.5" />
                                    </div>
                                </Link>
                            ))}
                        </div>
                    )}
                </MotionSection>
            ) : (
                <section className="mx-auto flex max-w-7xl flex-col gap-6 px-4 py-8 sm:px-6 lg:flex-row lg:items-start">
                    <aside className="hidden w-64 shrink-0 border border-border bg-card lg:sticky lg:top-20 lg:flex lg:max-h-[calc(100vh-6rem)] lg:flex-col">
                        <div className="flex shrink-0 items-center justify-between border-b border-border px-4 pt-4 pb-3">
                            <h2 className="font-mono text-[11px] font-semibold tracking-[0.14em] text-foreground uppercase">
                                {t.category.filtersTitle}
                            </h2>
                            {activeChipEntries.length > 0 && (
                                <Badge variant="default" className="rounded-none font-mono text-[9px] tabular-nums">
                                    {activeChipEntries.length}
                                </Badge>
                            )}
                        </div>
                        <FilterSidebarContent
                            brands={brands}
                            filterDefinitions={filterDefinitions}
                            draftFilters={draftFilters}
                            onUpdate={handleUpdateDraft}
                            onToggleBrand={handleToggleBrand}
                            onApply={handleApply}
                            onReset={handleReset}
                            locale={locale}
                        />
                    </aside>

                    <div className="flex min-w-0 flex-1 flex-col gap-4">
                        <div className="flex flex-wrap items-center justify-between gap-3 border border-border bg-card p-3">
                            <div className="flex flex-wrap items-center gap-2">
                                <Sheet open={drawerOpen} onOpenChange={setDrawerOpen}>
                                    <SheetTrigger
                                        render={
                                            <Button
                                                type="button"
                                                variant="outline"
                                                size="sm"
                                                className="gap-1.5 rounded-none lg:hidden"
                                            />
                                        }
                                    >
                                        <SlidersHorizontalIcon className="size-3.5" />
                                        <span>{t.category.openFilters}</span>
                                        {activeChipEntries.length > 0 && (
                                            <span className="font-mono text-[10px] text-primary tabular-nums">
                                                ({activeChipEntries.length})
                                            </span>
                                        )}
                                    </SheetTrigger>
                                    <SheetContent
                                        side={dir === 'rtl' ? 'right' : 'left'}
                                        className="flex w-80 flex-col gap-0 rounded-none border-border bg-card p-0 shadow-none"
                                    >
                                        <SheetHeader className="shrink-0 border-b border-border px-4 pt-4 pb-3 text-start">
                                            <SheetTitle className="font-mono text-xs tracking-[0.14em] uppercase">
                                                {t.category.filtersTitle}
                                            </SheetTitle>
                                        </SheetHeader>
                                        <FilterSidebarContent
                                            brands={brands}
                                            filterDefinitions={filterDefinitions}
                                            draftFilters={draftFilters}
                                            onUpdate={handleUpdateDraft}
                                            onToggleBrand={handleToggleBrand}
                                            onApply={handleApply}
                                            onReset={handleReset}
                                            locale={locale}
                                        />
                                    </SheetContent>
                                </Sheet>

                                <span className="font-mono text-xs text-muted-foreground tabular-nums">
                                    {products.total} {t.common.results}
                                </span>
                            </div>

                            <div className="flex items-center gap-2">
                                <span className="hidden font-mono text-[10px] tracking-widest text-muted-foreground uppercase sm:inline">
                                    {t.category.sortLabel}
                                </span>
                                <Select value={currentSort} onValueChange={handleSortChange}>
                                    <SelectTrigger className="h-8 w-44 rounded-none bg-background font-mono text-[11px]">
                                        <SelectValue>{t.category.sortOptions[currentSort]}</SelectValue>
                                    </SelectTrigger>
                                    <SelectContent className="rounded-none border border-border shadow-none">
                                        {SORT_VALUES.map((option) => (
                                            <SelectItem
                                                key={option}
                                                value={option}
                                                className="rounded-none font-mono text-xs"
                                            >
                                                {t.category.sortOptions[option]}
                                            </SelectItem>
                                        ))}
                                    </SelectContent>
                                </Select>
                            </div>
                        </div>

                        {activeChipEntries.length > 0 && (
                            <div className="flex flex-wrap items-center gap-1.5">
                                {activeChipEntries.map(([key, value]) => (
                                    <button
                                        key={key}
                                        type="button"
                                        onClick={() => handleRemoveActiveChip(key)}
                                        className="inline-flex cursor-pointer items-center gap-1.5 border border-primary bg-background px-2 py-1 font-mono text-[10px] text-foreground transition-colors hover:bg-primary hover:text-primary-foreground"
                                    >
                                        <span>
                                            {key}: {value}
                                        </span>
                                        <XIcon className="size-3" />
                                    </button>
                                ))}
                                <button
                                    type="button"
                                    onClick={handleReset}
                                    className="cursor-pointer px-2 py-1 font-mono text-[10px] text-muted-foreground underline-offset-4 hover:text-primary hover:underline"
                                >
                                    {t.common.reset}
                                </button>
                            </div>
                        )}

                        {products.data.length === 0 ? (
                            <div className="flex flex-col items-center justify-center gap-3 border border-border bg-card px-6 py-16 text-center">
                                <h3 className="text-base font-semibold text-foreground">{t.category.emptyTitle}</h3>
                                <p className="max-w-md text-xs text-muted-foreground">{t.category.emptyDescription}</p>
                                <Button type="button" variant="outline" size="sm" onClick={handleReset}>
                                    {t.common.reset}
                                </Button>
                            </div>
                        ) : (
                            <div className="grid grid-cols-1 gap-px border border-border bg-border sm:grid-cols-2 xl:grid-cols-3">
                                {products.data.map((product) => {
                                    const inTray = hasItem(category.slug, product.slug);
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
                                                    categorySlug={category.slug}
                                                    className="aspect-[4/3] w-full"
                                                />
                                                {product.overallScore !== null && (
                                                    <span className="absolute end-3 top-3 border border-border bg-background/95 px-1.5 py-0.5 font-mono text-xs font-semibold text-primary tabular-nums">
                                                        {formatScore(product.overallScore)}
                                                    </span>
                                                )}
                                            </Link>

                                            <div className="flex flex-1 flex-col gap-2.5 p-4">
                                                <div className="flex items-center justify-between gap-2 font-mono text-[10px] text-muted-foreground uppercase">
                                                    <BrandBadge
                                                        name={product.brand.name}
                                                        logoUrl={product.brand.logoUrl}
                                                        size="sm"
                                                    />
                                                    <span className="truncate">{product.modelCode}</span>
                                                </div>

                                                <Link
                                                    href={localePath(locale, `p/${product.slug}`)}
                                                    className="line-clamp-1 text-sm font-semibold text-foreground transition-colors hover:text-primary"
                                                >
                                                    {product.name}
                                                </Link>

                                                <p className="line-clamp-2 text-xs leading-relaxed text-muted-foreground">
                                                    {product.summary}
                                                </p>

                                                <div className="flex flex-col gap-1">
                                                    <div className="flex items-center justify-between font-mono text-[10px] text-muted-foreground">
                                                        <span>{t.common.completeness}</span>
                                                        <span className="tabular-nums">
                                                            {Math.round(product.dataCompleteness)}%
                                                        </span>
                                                    </div>
                                                    <div className="h-1 w-full bg-muted">
                                                        <div
                                                            className="h-full bg-foreground"
                                                            style={{
                                                                width: `${Math.max(0, Math.min(100, product.dataCompleteness))}%`,
                                                            }}
                                                        />
                                                    </div>
                                                </div>

                                                <div className="mt-auto flex items-end justify-between gap-2 border-t border-border pt-3">
                                                    <div className="flex min-w-0 flex-col">
                                                        <span className="truncate font-mono text-xs font-semibold text-foreground tabular-nums">
                                                            {formatPrice(
                                                                product.defaultVariant,
                                                                currency,
                                                                exchangeRates,
                                                                locale,
                                                            )}
                                                        </span>
                                                        {product.defaultVariant?.price.isRegionalOverride && (
                                                            <span className="font-mono text-[9px] tracking-wider text-primary uppercase">
                                                                {t.common.regionalPrice}
                                                            </span>
                                                        )}
                                                    </div>

                                                    <div className="flex items-center gap-1.5">
                                                        <Link
                                                            href={localePath(locale, `p/${product.slug}`)}
                                                            className="inline-flex h-6 items-center border border-border bg-background px-2 font-mono text-[10px] text-foreground uppercase hover:border-foreground"
                                                        >
                                                            {t.common.viewSpecs}
                                                        </Link>
                                                        <Button
                                                            type="button"
                                                            size="xs"
                                                            variant={inTray ? 'default' : 'outline'}
                                                            disabled={!inTray && trayFull}
                                                            onClick={() => handleToggleCompare(product)}
                                                            className="gap-1 rounded-none font-mono text-[10px] uppercase"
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
                                            </div>
                                        </article>
                                    );
                                })}
                            </div>
                        )}

                        {products.last_page > 1 && products.links.length > 0 && (
                            <nav
                                aria-label="Pagination"
                                className="flex flex-wrap items-center justify-center gap-1 pt-4 font-mono text-xs"
                            >
                                {products.links.map((link, index) => {
                                    const isPrev = index === 0 || link.label.includes('Previous');
                                    const isNext = index === products.links.length - 1 || link.label.includes('Next');
                                    const content = isPrev ? (
                                        <span className="inline-flex items-center gap-1">
                                            <ChevronLeftIcon className="size-3.5 rtl:rotate-180" />
                                            <span>{t.common.previous}</span>
                                        </span>
                                    ) : isNext ? (
                                        <span className="inline-flex items-center gap-1">
                                            <span>{t.common.next}</span>
                                            <ChevronRightIcon className="size-3.5 rtl:rotate-180" />
                                        </span>
                                    ) : (
                                        <span>{link.label}</span>
                                    );

                                    if (!link.url) {
                                        return (
                                            <span
                                                key={`${link.label}-${index}`}
                                                className="inline-flex h-8 items-center border border-border bg-muted/40 px-2.5 text-muted-foreground/60"
                                            >
                                                {content}
                                            </span>
                                        );
                                    }

                                    return (
                                        <Link
                                            key={`${link.label}-${index}`}
                                            href={link.url}
                                            aria-current={link.active ? 'page' : undefined}
                                            className={cn(
                                                'inline-flex h-8 items-center border px-2.5 tabular-nums transition-colors',
                                                link.active
                                                    ? 'border-primary bg-primary text-primary-foreground'
                                                    : 'border-border bg-card text-foreground hover:border-foreground',
                                            )}
                                        >
                                            {content}
                                        </Link>
                                    );
                                })}
                            </nav>
                        )}
                    </div>
                </section>
            )}

            {featuredComparisons.length > 0 && (
                <MotionSection className="mx-auto max-w-7xl px-4 py-10 sm:px-6">
                    <div className="mb-5 border-b border-border pb-3 text-start">
                        <h2 className="text-xl font-semibold tracking-tight text-foreground">
                            {t.category.featuredTitle}
                        </h2>
                    </div>
                    <div className="grid grid-cols-1 gap-4 lg:grid-cols-2">
                        {featuredComparisons.map((comparison) => (
                            <Link
                                key={comparison.id}
                                href={localePath(locale, `compare/s/${comparison.shortSlug}`)}
                                className="group flex items-center justify-between gap-4 border border-border bg-card p-4 text-start transition-colors hover:border-primary"
                            >
                                <div className="min-w-0 flex-1">
                                    <div className="flex items-center gap-2 font-mono text-[10px] text-muted-foreground uppercase">
                                        <span>{comparison.category.name}</span>
                                        <span className="inline-flex items-center gap-1 tabular-nums">
                                            <EyeIcon className="size-3" />
                                            {comparison.viewsCount}
                                        </span>
                                    </div>
                                    <h3 className="mt-1 truncate text-sm font-semibold text-foreground group-hover:text-primary">
                                        {comparison.title}
                                    </h3>
                                </div>
                                <span className="inline-flex shrink-0 items-center gap-1 font-mono text-[11px] font-medium text-primary uppercase">
                                    <span>{t.category.openMatrix}</span>
                                    <ArrowRightIcon className="size-3.5 rtl:rotate-180" />
                                </span>
                            </Link>
                        ))}
                    </div>
                </MotionSection>
            )}

            {relatedPosts.length > 0 && (
                <MotionSection className="mx-auto max-w-7xl px-4 py-10 sm:px-6">
                    <div className="mb-5 border-b border-border pb-3 text-start">
                        <h2 className="text-xl font-semibold tracking-tight text-foreground">
                            {t.category.guidesTitle}
                        </h2>
                    </div>
                    <div className="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3">
                        {relatedPosts.map((post) => (
                            <Link
                                key={post.id}
                                href={localePath(locale, `blog/${post.slug}`)}
                                className="group flex flex-col border border-border bg-card text-start transition-colors hover:border-primary"
                            >
                                <ProductImage
                                    src={post.coverImageUrl}
                                    alt={post.title}
                                    categorySlug={editorialCoverCategory(post.tags, category.slug)}
                                    className="aspect-[16/9] w-full border-b border-border"
                                />
                                <div className="flex flex-1 flex-col gap-2 p-4">
                                    <div className="flex items-center justify-between font-mono text-[10px] text-muted-foreground uppercase">
                                        <span className="text-primary">{post.category.name}</span>
                                        <span className="tabular-nums">
                                            {post.readingTimeMin} {t.common.minRead}
                                        </span>
                                    </div>
                                    <h3 className="line-clamp-2 text-sm font-semibold text-foreground group-hover:text-primary">
                                        {post.title}
                                    </h3>
                                    <p className="line-clamp-2 text-xs text-muted-foreground">{post.excerpt}</p>
                                </div>
                            </Link>
                        ))}
                    </div>
                </MotionSection>
            )}
        </PublicLayout>
    );
}

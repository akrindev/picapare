import { Head, Link, usePage } from '@inertiajs/react';
import {
    ArrowRightIcon,
    BookOpenIcon,
    CheckIcon,
    CoinsIcon,
    Columns3Icon,
    EyeIcon,
    LanguagesIcon,
    LayoutGridIcon,
    PlusIcon,
    ScaleIcon,
    SearchIcon,
} from 'lucide-react';
import { useState } from 'react';
import { CategoryDrawing } from '@/components/illustrations/CategoryDrawing';
import { Processor } from '@/components/illustrations/Processor';
import { MotionSection } from '@/components/motion/motion-section';
import { Badge } from '@/components/ui/badge';
import { BrandBadge } from '@/components/ui/brand-badge';
import { Button } from '@/components/ui/button';
import { ProductImage } from '@/components/ui/product-image';
import { PublicLayout } from '@/layouts/PublicLayout';
import { editorialCoverCategory } from '@/lib/blog';
import { MAX_COMPARE_ITEMS, useCompareTray } from '@/lib/compare-tray';
import { formatMinorAmount, formatPrice, formatScore } from '@/lib/currency';
import { getMessages, localePath, SUPPORTED_CURRENCIES, SUPPORTED_LOCALES } from '@/lib/i18n';
import { cn } from '@/lib/utils';
import type { BlogPostSummary, ComparisonSummary, HomePageProps, ProductSummary } from '@/types/picapare';

function formatShortDate(raw: string | null): string {
    if (!raw) return '';
    return raw.trim().slice(0, 10);
}

function FeaturedComparisonCard({
    comparison,
    locale,
}: {
    comparison: ComparisonSummary;
    locale: HomePageProps['locale'];
}) {
    const t = getMessages(locale);

    return (
        <Link
            href={localePath(locale, `compare/s/${comparison.shortSlug}`)}
            className="group flex flex-col justify-between gap-4 border border-border bg-card p-4 text-start transition-colors hover:border-primary"
        >
            <div className="flex flex-col gap-2">
                <div className="flex items-center justify-between gap-2">
                    <Badge variant="outline" className="rounded-none font-mono text-[10px] tracking-wider uppercase">
                        {comparison.category.name}
                    </Badge>
                    <span className="inline-flex items-center gap-1 font-mono text-[10px] text-muted-foreground tabular-nums">
                        <EyeIcon className="size-3" />
                        {comparison.viewsCount}
                    </span>
                </div>
                <h3 className="text-sm font-semibold text-foreground transition-colors group-hover:text-primary">
                    {comparison.title}
                </h3>
            </div>

            <div className="grid grid-cols-2 gap-px border border-border bg-border sm:grid-cols-3">
                {comparison.items.slice(0, 3).map((item) => (
                    <div key={`${comparison.id}-${item.productId}`} className="flex flex-col gap-1.5 bg-background p-2">
                        <ProductImage
                            src={item.primaryImage?.url}
                            brandName={item.brandName}
                            specs={item.previewSpecs}
                            alt={item.name}
                            categorySlug={comparison.category.slug}
                            className="aspect-[4/3] w-full border border-border"
                        />
                        <BrandBadge name={item.brandName} logoUrl={item.brandLogoUrl} size="xs" />
                        <p className="truncate text-[11px] font-medium text-foreground">{item.name}</p>
                        <div className="mt-auto flex items-center justify-between gap-1 font-mono text-[10px] tabular-nums">
                            <span className="font-semibold text-primary">
                                {item.overallScore !== null ? formatScore(item.overallScore) : '—'}
                            </span>
                            <span className="truncate text-muted-foreground">
                                {item.price
                                    ? formatMinorAmount(item.price.amountMinor, item.price.currency, locale)
                                    : t.common.noPrice}
                            </span>
                        </div>
                    </div>
                ))}
            </div>

            <div className="flex items-center justify-between border-t border-border pt-2.5 font-mono text-[11px]">
                <span className="text-muted-foreground uppercase">
                    {comparison.items.length} {t.common.products}
                </span>
                <span className="inline-flex items-center gap-1 font-medium text-foreground group-hover:text-primary">
                    {t.common.openComparison}
                    <ArrowRightIcon className="size-3.5 transition-transform group-hover:translate-x-0.5 rtl:rotate-180 rtl:group-hover:-translate-x-0.5" />
                </span>
            </div>
        </Link>
    );
}

function ProductGridCard({
    product,
    locale,
    currency,
    exchangeRates,
    inTray,
    trayFull,
    onToggleCompare,
}: {
    product: ProductSummary;
    locale: HomePageProps['locale'];
    currency: HomePageProps['currency'];
    exchangeRates: HomePageProps['exchangeRates'];
    inTray: boolean;
    trayFull: boolean;
    onToggleCompare: (product: ProductSummary) => void;
}) {
    const t = getMessages(locale);

    return (
        <article className="flex flex-col bg-card text-start">
            <Link
                href={localePath(locale, `p/${product.slug}`)}
                className="group relative block border-b border-border bg-muted p-3"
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

            <div className="flex flex-1 flex-col gap-2.5 p-4">
                <div className="flex items-center justify-between gap-2">
                    <BrandBadge name={product.brand.name} logoUrl={product.brand.logoUrl} size="sm" />
                    <Link
                        href={localePath(locale, `c/${product.category.slug}`)}
                        className="truncate font-mono text-[10px] text-muted-foreground hover:text-primary"
                    >
                        {product.category.name}
                    </Link>
                </div>

                <div>
                    <Link
                        href={localePath(locale, `p/${product.slug}`)}
                        className="line-clamp-1 text-sm font-semibold text-foreground transition-colors hover:text-primary"
                    >
                        {product.name}
                    </Link>
                    <p className="mt-0.5 font-mono text-[10px] text-muted-foreground">{product.modelCode}</p>
                </div>

                <div className="flex flex-col gap-1">
                    <div className="flex items-center justify-between font-mono text-[10px] text-muted-foreground">
                        <span>{t.common.completeness}</span>
                        <span className="tabular-nums">{Math.round(product.dataCompleteness)}%</span>
                    </div>
                    <div className="h-1 w-full bg-muted">
                        <div
                            className="h-full bg-foreground"
                            style={{ width: `${Math.max(0, Math.min(100, product.dataCompleteness))}%` }}
                        />
                    </div>
                </div>

                <div className="mt-auto flex items-end justify-between gap-2 border-t border-border pt-3">
                    <div className="flex min-w-0 flex-col">
                        <span className="truncate font-mono text-xs font-semibold text-foreground tabular-nums">
                            {formatPrice(product.defaultVariant, currency, exchangeRates, locale)}
                        </span>
                        {product.defaultVariant?.price.isRegionalOverride && (
                            <span className="font-mono text-[9px] tracking-wider text-primary uppercase">
                                {t.common.regionalPrice}
                            </span>
                        )}
                    </div>

                    <Button
                        type="button"
                        size="xs"
                        variant={inTray ? 'default' : 'outline'}
                        disabled={!inTray && trayFull}
                        onClick={() => onToggleCompare(product)}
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
                        ) : trayFull ? (
                            t.common.compareFull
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
}

function GuideCard({ post, locale }: { post: BlogPostSummary; locale: HomePageProps['locale'] }) {
    const t = getMessages(locale);

    return (
        <Link
            href={localePath(locale, `blog/${post.slug}`)}
            className="group flex flex-col border border-border bg-card text-start transition-colors hover:border-primary"
        >
            <ProductImage
                src={post.coverImageUrl}
                alt={post.title}
                categorySlug={editorialCoverCategory(post.tags)}
                className="aspect-[16/9] w-full border-b border-border"
            />
            <div className="flex flex-1 flex-col gap-2 p-4">
                <div className="flex items-center justify-between gap-2 font-mono text-[10px] text-muted-foreground uppercase">
                    <span className="truncate text-primary">{post.category.name}</span>
                    <span className="shrink-0 tabular-nums">
                        {post.readingTimeMin} {t.common.minRead}
                    </span>
                </div>
                <h3 className="line-clamp-2 text-sm font-semibold text-foreground transition-colors group-hover:text-primary">
                    {post.title}
                </h3>
                <p className="line-clamp-2 text-xs leading-relaxed text-muted-foreground">{post.excerpt}</p>
                <div className="mt-auto flex items-center justify-between border-t border-border pt-2.5 font-mono text-[10px] text-muted-foreground">
                    <span className="truncate">{post.author.name}</span>
                    <span className="shrink-0 tabular-nums">{formatShortDate(post.publishedAt)}</span>
                </div>
            </div>
        </Link>
    );
}

export default function Home({ featuredComparisons, latestProducts, latestPosts }: HomePageProps) {
    const { locale, currency, exchangeRates, categories } = usePage<HomePageProps>().props;
    const t = getMessages(locale);
    const { hasItem, getItems, toggleItem } = useCompareTray();
    const [searchOpen, setSearchOpen] = useState(false);

    const leafCount = categories.reduce((sum, cat) => sum + (cat.children.length > 0 ? cat.children.length : 1), 0);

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
        <PublicLayout searchOpenExternal={searchOpen} onSearchOpenChange={setSearchOpen}>
            <Head title={`PICAPARE — ${t.common.brandTagline}`} />

            <section className="relative overflow-hidden border-b border-border bg-card">
                <div
                    aria-hidden="true"
                    className="pointer-events-none absolute inset-0 opacity-[0.35] dark:opacity-[0.2]"
                    style={{
                        backgroundImage:
                            'linear-gradient(to right, var(--border) 1px, transparent 1px), linear-gradient(to bottom, var(--border) 1px, transparent 1px)',
                        backgroundSize: '48px 48px',
                    }}
                />
                <div className="relative mx-auto grid max-w-7xl items-center gap-6 px-4 py-10 sm:px-6 lg:grid-cols-[0.95fr_1.05fr] lg:gap-0 lg:py-12">
                    <div className="flex flex-col gap-5 text-start lg:gap-6">
                        <div className="inline-flex w-fit items-center gap-2 font-mono text-[10px] font-medium tracking-[0.13em] text-primary uppercase sm:text-[11px]">
                            <span className="size-2 shrink-0 bg-primary" aria-hidden="true" />
                            <span>{t.home.eyebrow}</span>
                        </div>

                        <h1 className="text-[clamp(2.45rem,8vw,4.25rem)] leading-[1.02] font-semibold tracking-[-0.04em] text-balance text-foreground lg:text-[clamp(3rem,5vw,4.25rem)] rtl:leading-tight rtl:tracking-normal">
                            {t.home.heroTitleStart}
                            <span className="font-serif font-normal tracking-tight text-primary italic">
                                {t.home.heroTitleAccent}
                            </span>
                            {t.home.heroTitleEnd}
                        </h1>

                        <p className="max-w-lg text-sm leading-relaxed text-muted-foreground sm:text-base">
                            {t.home.heroSubtitle}
                        </p>

                        <div className="flex flex-wrap items-center gap-2 sm:gap-3">
                            <a
                                href="#categories"
                                className="inline-flex h-11 items-center gap-2 bg-primary px-3 text-sm font-semibold text-primary-foreground transition-colors hover:bg-primary/90 sm:px-5"
                            >
                                <ScaleIcon className="size-4" />
                                <span>{t.home.primaryCta}</span>
                            </a>
                            <Button
                                type="button"
                                variant="outline"
                                size="lg"
                                onClick={() => setSearchOpen(true)}
                                className="h-11 gap-2 rounded-none border-border bg-card px-3 text-sm font-semibold sm:px-5"
                            >
                                <SearchIcon className="size-4" />
                                <span>{t.home.secondaryCta}</span>
                            </Button>
                        </div>
                    </div>
                    <Processor locale={locale} />
                </div>
            </section>

            <div className="border-b border-border bg-card">
                <div className="mx-auto grid max-w-7xl grid-cols-2 px-4 sm:px-6 md:grid-cols-4">
                    {[
                        { Icon: LayoutGridIcon, value: leafCount, label: t.home.metricCategories },
                        { Icon: LanguagesIcon, value: SUPPORTED_LOCALES.length, label: t.home.metricLocales },
                        { Icon: CoinsIcon, value: SUPPORTED_CURRENCIES.length, label: t.home.metricCurrencies },
                        { Icon: Columns3Icon, value: MAX_COMPARE_ITEMS, label: t.home.metricMaxSlots },
                    ].map(({ Icon, value, label }) => (
                        <div
                            key={label}
                            className="flex items-center gap-2 border-s border-border px-3 py-3 even:border-e sm:gap-3 md:justify-center md:py-4 md:even:border-e-0 md:last:border-e"
                        >
                            <Icon className="hidden size-4 text-primary sm:block" />
                            <span className="font-mono text-base font-semibold tabular-nums sm:text-xl">{value}</span>
                            <span className="font-mono text-[10px] tracking-wider text-muted-foreground uppercase sm:text-[11px]">
                                {label}
                            </span>
                        </div>
                    ))}
                </div>
            </div>

            <MotionSection id="categories" className="mx-auto max-w-7xl scroll-mt-14 px-4 py-10 sm:px-6">
                <div className="mb-6 flex flex-wrap items-end justify-between gap-4 border-b border-border pb-4 text-start">
                    <div>
                        <p className="font-mono text-[10px] tracking-[0.18em] text-primary uppercase">
                            {t.home.categoriesEyebrow}
                        </p>
                        <h2 className="mt-1 text-2xl font-semibold tracking-tight text-foreground">
                            {t.home.categoriesTitle}
                        </h2>
                    </div>
                    <span className="font-mono text-[11px] text-muted-foreground uppercase tabular-nums">
                        {categories.length} {t.common.categories}
                    </span>
                </div>

                <div className="grid grid-cols-1 gap-px border border-border bg-border md:grid-cols-2 lg:grid-cols-4">
                    {categories.map((cat) => (
                        <div key={cat.id} className="flex flex-col gap-4 bg-card p-5 text-start">
                            <Link
                                href={localePath(locale, `c/${cat.slug}`)}
                                className="group flex flex-col gap-4 text-lg font-semibold text-foreground transition-colors hover:text-primary"
                            >
                                <CategoryDrawing slug={cat.slug} />
                                <span className="inline-flex items-center justify-between gap-2">
                                    {cat.name}
                                    <ArrowRightIcon className="size-4 transition-transform group-hover:translate-x-0.5 rtl:rotate-180 rtl:group-hover:-translate-x-0.5" />
                                </span>
                            </Link>
                            <p className="text-xs leading-relaxed text-muted-foreground">{cat.tagline}</p>

                            {cat.children.length > 0 ? (
                                <div className="mt-auto flex flex-col gap-1 border-t border-border pt-3">
                                    <span className="mb-1 font-mono text-[9px] tracking-widest text-muted-foreground uppercase">
                                        {cat.children.length} {t.home.subCategoriesCount}
                                    </span>
                                    {cat.children.map((child) => (
                                        <Link
                                            key={child.id}
                                            href={localePath(locale, `c/${child.slug}`)}
                                            className="group flex items-center justify-between border border-border bg-background px-2.5 py-1.5 text-xs font-medium text-foreground transition-colors hover:border-primary hover:text-primary"
                                        >
                                            <span>{child.name}</span>
                                            <ArrowRightIcon className="size-3 opacity-60 rtl:rotate-180" />
                                        </Link>
                                    ))}
                                </div>
                            ) : (
                                <div className="mt-auto border-t border-border pt-3">
                                    <Link
                                        href={localePath(locale, `c/${cat.slug}`)}
                                        className="inline-flex items-center gap-1.5 font-mono text-[11px] font-medium text-primary uppercase hover:underline"
                                    >
                                        <span>/{cat.slug}</span>
                                        <ArrowRightIcon className="size-3 rtl:rotate-180" />
                                    </Link>
                                </div>
                            )}
                        </div>
                    ))}
                </div>
            </MotionSection>

            <MotionSection className="border-y border-border bg-muted/30">
                <div className="mx-auto max-w-7xl px-4 py-14 sm:px-6">
                    <div className="mb-6 flex flex-wrap items-end justify-between gap-4 border-b border-border pb-4 text-start">
                        <div>
                            <p className="font-mono text-[10px] tracking-[0.18em] text-primary uppercase">
                                {t.home.featuredEyebrow}
                            </p>
                            <h2 className="mt-1 text-2xl font-semibold tracking-tight text-foreground">
                                {t.home.featuredTitle}
                            </h2>
                        </div>
                    </div>

                    {featuredComparisons.length === 0 ? (
                        <div className="border border-border bg-card p-10 text-center font-mono text-xs text-muted-foreground">
                            {t.home.featuredEmpty}
                        </div>
                    ) : (
                        <div className="grid grid-cols-1 gap-4 lg:grid-cols-2">
                            {featuredComparisons.map((comparison) => (
                                <FeaturedComparisonCard key={comparison.id} comparison={comparison} locale={locale} />
                            ))}
                        </div>
                    )}
                </div>
            </MotionSection>

            <MotionSection className="mx-auto max-w-7xl px-4 py-14 sm:px-6">
                <div className="mb-6 flex flex-wrap items-end justify-between gap-4 border-b border-border pb-4 text-start">
                    <div>
                        <p className="font-mono text-[10px] tracking-[0.18em] text-primary uppercase">
                            {t.home.latestProductsEyebrow}
                        </p>
                        <h2 className="mt-1 text-2xl font-semibold tracking-tight text-foreground">
                            {t.home.latestProductsTitle}
                        </h2>
                    </div>
                    <span className="font-mono text-[11px] text-muted-foreground uppercase tabular-nums">
                        {latestProducts.length} {t.common.products}
                    </span>
                </div>

                {latestProducts.length === 0 ? (
                    <div className="border border-border bg-card p-10 text-center font-mono text-xs text-muted-foreground">
                        {t.home.latestProductsEmpty}
                    </div>
                ) : (
                    <div className="grid grid-cols-1 gap-px border border-border bg-border sm:grid-cols-2 lg:grid-cols-4">
                        {latestProducts.map((product) => (
                            <ProductGridCard
                                key={product.id}
                                product={product}
                                locale={locale}
                                currency={currency}
                                exchangeRates={exchangeRates}
                                inTray={hasItem(product.category.slug, product.slug)}
                                trayFull={getItems(product.category.slug).length >= MAX_COMPARE_ITEMS}
                                onToggleCompare={handleToggleCompare}
                            />
                        ))}
                    </div>
                )}
            </MotionSection>

            <MotionSection className="mx-auto max-w-7xl px-4 py-4 sm:px-6">
                <div className="mb-6 flex flex-wrap items-end justify-between gap-4 border-b border-border pb-4 text-start">
                    <div>
                        <p className="font-mono text-[10px] tracking-[0.18em] text-primary uppercase">
                            {t.home.latestPostsEyebrow}
                        </p>
                        <h2 className="mt-1 text-2xl font-semibold tracking-tight text-foreground">
                            {t.home.latestPostsTitle}
                        </h2>
                    </div>
                    <Link
                        href={localePath(locale, 'blog')}
                        className="inline-flex items-center gap-1.5 font-mono text-xs font-medium text-foreground uppercase hover:text-primary"
                    >
                        <BookOpenIcon className="size-3.5" />
                        <span>{t.home.readAllPosts}</span>
                        <ArrowRightIcon className="size-3.5 rtl:rotate-180" />
                    </Link>
                </div>

                {latestPosts.length === 0 ? (
                    <div className="border border-border bg-card p-10 text-center font-mono text-xs text-muted-foreground">
                        {t.home.latestPostsEmpty}
                    </div>
                ) : (
                    <div className="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-4">
                        {latestPosts.map((post) => (
                            <GuideCard key={post.id} post={post} locale={locale} />
                        ))}
                    </div>
                )}
            </MotionSection>
        </PublicLayout>
    );
}

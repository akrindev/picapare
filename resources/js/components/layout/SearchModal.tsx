import { Link, router, usePage } from '@inertiajs/react';
import { ArrowRightIcon, FolderIcon, SearchIcon } from 'lucide-react';
import { useEffect, useState } from 'react';
import { Badge } from '@/components/ui/badge';
import { BrandBadge } from '@/components/ui/brand-badge';
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Input } from '@/components/ui/input';
import { ProductImage } from '@/components/ui/product-image';
import { formatPrice, formatScore } from '@/lib/currency';
import { getMessages, localePath } from '@/lib/i18n';
import type { ProductSummary, SearchResponse, SharedProps } from '@/types/picapare';

export interface SearchModalProps {
    open: boolean;
    onOpenChange: (open: boolean) => void;
    categorySlug?: string;
    onSelectProduct?: (product: ProductSummary) => void;
    excludeProductSlugs?: string[];
    titleOverride?: string;
    descriptionOverride?: string;
}

export function SearchModal({
    open,
    onOpenChange,
    categorySlug,
    onSelectProduct,
    excludeProductSlugs,
    titleOverride,
    descriptionOverride,
}: SearchModalProps) {
    const { locale, currency, exchangeRates } = usePage<SharedProps>().props;
    const t = getMessages(locale);

    const [query, setQuery] = useState('');
    const [results, setResults] = useState<SearchResponse>({ products: [], categories: [] });
    const [loading, setLoading] = useState(false);

    useEffect(() => {
        if (!open) {
            setQuery('');
            return;
        }

        const controller = new AbortController();
        const timeoutId = window.setTimeout(async () => {
            setLoading(true);
            try {
                const params = new URLSearchParams({ limit: '8' });
                if (query.trim().length > 0) params.set('q', query.trim());
                if (categorySlug) params.set('category', categorySlug);

                const response = await fetch(`/api/search?${params.toString()}`, {
                    headers: { Accept: 'application/json' },
                    signal: controller.signal,
                });
                if (response.ok) {
                    const data = (await response.json()) as SearchResponse;
                    setResults({
                        products: Array.isArray(data.products) ? data.products : [],
                        categories: Array.isArray(data.categories) ? data.categories : [],
                    });
                }
            } catch (error) {
                if ((error as Error).name !== 'AbortError') {
                    setResults({ products: [], categories: [] });
                }
            } finally {
                if (!controller.signal.aborted) {
                    setLoading(false);
                }
            }
        }, 180);

        return () => {
            window.clearTimeout(timeoutId);
            controller.abort();
        };
    }, [open, query, categorySlug]);

    const filteredProducts = excludeProductSlugs?.length
        ? results.products.filter((product) => !excludeProductSlugs.includes(product.slug))
        : results.products;

    const showCategories = !onSelectProduct && results.categories.length > 0;

    const handleSubmit = (event: React.FormEvent) => {
        event.preventDefault();
        const firstProduct = filteredProducts[0];
        if (firstProduct) {
            onOpenChange(false);
            if (onSelectProduct) {
                onSelectProduct(firstProduct);
            } else {
                router.visit(localePath(locale, `p/${firstProduct.slug}`));
            }
            return;
        }
        if (onSelectProduct) return;
        const firstCategory = results.categories[0];
        if (firstCategory) {
            onOpenChange(false);
            router.visit(localePath(locale, `c/${firstCategory.slug}`));
        }
    };

    const hasResults = filteredProducts.length > 0 || showCategories;

    return (
        <Dialog open={open} onOpenChange={onOpenChange}>
            <DialogContent
                showCloseButton={true}
                className="max-w-2xl gap-0 rounded-none border border-border bg-card p-0 shadow-none ring-0 sm:max-w-2xl"
            >
                <DialogHeader className="border-b border-border px-4 pt-4 pb-3 pe-12 text-start">
                    <DialogTitle className="font-mono text-xs font-semibold tracking-[0.14em] uppercase">
                        {titleOverride ?? t.searchModal.title}
                    </DialogTitle>
                    <DialogDescription className="text-xs text-muted-foreground">
                        {descriptionOverride ?? t.searchModal.description}
                    </DialogDescription>
                </DialogHeader>

                <form onSubmit={handleSubmit} className="border-b border-border px-4 py-3">
                    <div className="relative flex items-center">
                        <SearchIcon className="pointer-events-none absolute start-2.5 size-4 text-muted-foreground" />
                        <Input
                            autoFocus
                            value={query}
                            onChange={(event) => setQuery(event.target.value)}
                            placeholder={t.common.searchPlaceholder}
                            className="h-9 rounded-none border-border bg-background ps-9 pe-3 font-mono text-xs"
                        />
                    </div>
                </form>

                <div className="max-h-[60vh] overflow-y-auto p-4">
                    {loading && (
                        <p className="py-6 text-center font-mono text-xs text-muted-foreground">
                            {t.searchModal.searching}
                        </p>
                    )}

                    {!loading && !hasResults && (
                        <p className="py-8 text-center text-xs text-muted-foreground">
                            {query.trim().length > 0 ? t.searchModal.noResults : t.searchModal.emptyPrompt}
                        </p>
                    )}

                    {!loading && hasResults && (
                        <div className="flex flex-col gap-5">
                            {showCategories && (
                                <section className="flex flex-col gap-2">
                                    <h3 className="font-mono text-[10px] tracking-[0.16em] text-muted-foreground uppercase">
                                        {t.searchModal.categoriesHeading}
                                    </h3>
                                    <div className="grid grid-cols-1 gap-1.5 sm:grid-cols-2">
                                        {results.categories.map((cat) => (
                                            <Link
                                                key={cat.id}
                                                href={localePath(locale, `c/${cat.slug}`)}
                                                onClick={() => onOpenChange(false)}
                                                className="group flex items-center justify-between gap-2 border border-border bg-background px-3 py-2 text-start transition-colors hover:border-primary"
                                            >
                                                <div className="flex min-w-0 items-center gap-2">
                                                    <FolderIcon className="size-3.5 shrink-0 text-muted-foreground group-hover:text-primary" />
                                                    <div className="min-w-0">
                                                        <p className="truncate text-xs font-medium text-foreground">
                                                            {cat.name}
                                                        </p>
                                                        <p className="truncate font-mono text-[10px] text-muted-foreground">
                                                            /{cat.slug}
                                                        </p>
                                                    </div>
                                                </div>
                                                <ArrowRightIcon className="size-3.5 shrink-0 text-muted-foreground transition-transform group-hover:translate-x-0.5 group-hover:text-primary rtl:rotate-180 rtl:group-hover:-translate-x-0.5" />
                                            </Link>
                                        ))}
                                    </div>
                                </section>
                            )}

                            {filteredProducts.length > 0 && (
                                <section className="flex flex-col gap-2">
                                    <h3 className="font-mono text-[10px] tracking-[0.16em] text-muted-foreground uppercase">
                                        {t.searchModal.productsHeading}
                                    </h3>
                                    <div className="flex flex-col divide-y divide-border border border-border">
                                        {filteredProducts.map((product) =>
                                            onSelectProduct ? (
                                                <button
                                                    key={product.id}
                                                    type="button"
                                                    onClick={() => {
                                                        onOpenChange(false);
                                                        onSelectProduct(product);
                                                    }}
                                                    className="group flex w-full cursor-pointer items-center gap-3 bg-background p-2.5 text-start transition-colors hover:bg-muted/60"
                                                >
                                                    <ProductImage
                                                        src={product.primaryImage?.url}
                                                        brandName={product.brand.name}
                                                        specs={product.previewSpecs}
                                                        alt={product.name}
                                                        categorySlug={product.category.slug}
                                                        className="size-12 shrink-0 border border-border"
                                                    />
                                                    <div className="min-w-0 flex-1">
                                                        <div className="flex items-center gap-2">
                                                            <BrandBadge
                                                                name={product.brand.name}
                                                                logoUrl={product.brand.logoUrl}
                                                                size="xs"
                                                            />
                                                            <Badge
                                                                variant="outline"
                                                                className="h-4 rounded-none px-1.5 font-mono text-[9px] uppercase"
                                                            >
                                                                {product.category.name}
                                                            </Badge>
                                                        </div>
                                                        <p className="truncate text-xs font-medium text-foreground group-hover:text-primary">
                                                            {product.name}
                                                        </p>
                                                        <p className="truncate font-mono text-[10px] text-muted-foreground">
                                                            {product.modelCode}
                                                        </p>
                                                    </div>
                                                    <div className="flex shrink-0 flex-col items-end gap-0.5 text-end font-mono">
                                                        <span className="text-xs font-semibold text-foreground tabular-nums">
                                                            {formatPrice(
                                                                product.defaultVariant,
                                                                currency,
                                                                exchangeRates,
                                                                locale,
                                                            )}
                                                        </span>
                                                        {product.overallScore !== null && (
                                                            <span className="text-[10px] text-primary tabular-nums">
                                                                {t.common.score} {formatScore(product.overallScore)}
                                                            </span>
                                                        )}
                                                    </div>
                                                </button>
                                            ) : (
                                                <Link
                                                    key={product.id}
                                                    href={localePath(locale, `p/${product.slug}`)}
                                                    onClick={() => onOpenChange(false)}
                                                    className="group flex items-center gap-3 bg-background p-2.5 text-start transition-colors hover:bg-muted/60"
                                                >
                                                    <ProductImage
                                                        src={product.primaryImage?.url}
                                                        brandName={product.brand.name}
                                                        specs={product.previewSpecs}
                                                        alt={product.name}
                                                        categorySlug={product.category.slug}
                                                        className="size-12 shrink-0 border border-border"
                                                    />
                                                    <div className="min-w-0 flex-1">
                                                        <div className="flex items-center gap-2">
                                                            <BrandBadge
                                                                name={product.brand.name}
                                                                logoUrl={product.brand.logoUrl}
                                                                size="xs"
                                                            />
                                                            <Badge
                                                                variant="outline"
                                                                className="h-4 rounded-none px-1.5 font-mono text-[9px] uppercase"
                                                            >
                                                                {product.category.name}
                                                            </Badge>
                                                        </div>
                                                        <p className="truncate text-xs font-medium text-foreground group-hover:text-primary">
                                                            {product.name}
                                                        </p>
                                                        <p className="truncate font-mono text-[10px] text-muted-foreground">
                                                            {product.modelCode}
                                                        </p>
                                                    </div>
                                                    <div className="flex shrink-0 flex-col items-end gap-0.5 text-end font-mono">
                                                        <span className="text-xs font-semibold text-foreground tabular-nums">
                                                            {formatPrice(
                                                                product.defaultVariant,
                                                                currency,
                                                                exchangeRates,
                                                                locale,
                                                            )}
                                                        </span>
                                                        {product.overallScore !== null && (
                                                            <span className="text-[10px] text-primary tabular-nums">
                                                                {t.common.score} {formatScore(product.overallScore)}
                                                            </span>
                                                        )}
                                                    </div>
                                                </Link>
                                            ),
                                        )}
                                    </div>
                                </section>
                            )}
                        </div>
                    )}
                </div>
            </DialogContent>
        </Dialog>
    );
}

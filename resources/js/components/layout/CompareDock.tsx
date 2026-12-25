import { Link, usePage } from '@inertiajs/react';
import { AnimatePresence, motion } from 'motion/react';
import { ArrowLeftIcon, ArrowRightIcon, ChevronDownIcon, ChevronUpIcon, Trash2Icon, XIcon } from 'lucide-react';
import { useEffect, useState } from 'react';
import { EASE_MECHANICAL } from '@/components/motion/motion-section';
import { Badge } from '@/components/ui/badge';
import { BrandBadge } from '@/components/ui/brand-badge';
import { Button } from '@/components/ui/button';
import { ProductImage } from '@/components/ui/product-image';
import { MAX_COMPARE_ITEMS, useCompareTray } from '@/lib/compare-tray';
import { formatScore } from '@/lib/currency';
import { getMessages } from '@/lib/i18n';
import { cn } from '@/lib/utils';
import type { CategoryNode, SharedProps } from '@/types/picapare';

export interface CompareDockProps {
    currentCategorySlug?: string;
}

function findCategoryName(nodes: CategoryNode[], slug: string): string {
    for (const node of nodes) {
        if (node.slug === slug) return node.name;
        const found = findCategoryName(node.children, slug);
        if (found !== slug) return found;
    }
    return slug;
}

export function CompareDock({ currentCategorySlug }: CompareDockProps) {
    const { locale, categories } = usePage<SharedProps>().props;
    const t = getMessages(locale);
    const { hydrated, trays, activeCategories, removeItem, reorderItems, clearCategory, buildCompareUrl } =
        useCompareTray();

    const [expanded, setExpanded] = useState(false);
    const [selectedSlug, setSelectedSlug] = useState<string>('');

    useEffect(() => {
        if (activeCategories.length === 0) {
            setSelectedSlug('');
            setExpanded(false);
            return;
        }
        if (currentCategorySlug && activeCategories.includes(currentCategorySlug)) {
            setSelectedSlug(currentCategorySlug);
            return;
        }
        if (!selectedSlug || !activeCategories.includes(selectedSlug)) {
            setSelectedSlug(activeCategories[0]);
        }
    }, [activeCategories, currentCategorySlug, selectedSlug]);

    const activeSlug = selectedSlug && trays[selectedSlug]?.length ? selectedSlug : activeCategories[0];
    const items = activeSlug ? (trays[activeSlug] ?? []) : [];
    const compareUrl = activeSlug ? buildCompareUrl(locale, activeSlug) : '#';

    return (
        <AnimatePresence>
            {hydrated && activeCategories.length > 0 && activeSlug && (
                <motion.aside
                    aria-label={t.compareDock.trayLabel}
                    initial={{ y: 96, opacity: 0 }}
                    animate={{ y: 0, opacity: 1 }}
                    exit={{ y: 96, opacity: 0 }}
                    transition={{ duration: 0.28, ease: EASE_MECHANICAL }}
                    className="fixed inset-x-0 bottom-0 z-40 border-t border-border bg-card/98 backdrop-blur-xs"
                >
                    <div className="mx-auto max-w-7xl px-4 sm:px-6">
                        {activeCategories.length > 1 && (
                            <div className="flex items-center gap-1 overflow-x-auto border-b border-border py-1.5">
                                <span className="me-1 shrink-0 font-mono text-[10px] tracking-widest text-muted-foreground uppercase">
                                    {t.compareDock.otherTrays}:
                                </span>
                                {activeCategories.map((slug) => (
                                    <button
                                        key={slug}
                                        type="button"
                                        onClick={() => setSelectedSlug(slug)}
                                        className={cn(
                                            'inline-flex shrink-0 cursor-pointer items-center gap-1.5 border px-2 py-0.5 font-mono text-[10px] transition-colors',
                                            slug === activeSlug
                                                ? 'border-primary bg-primary text-primary-foreground'
                                                : 'border-border bg-background text-muted-foreground hover:text-foreground',
                                        )}
                                    >
                                        <span>{findCategoryName(categories, slug)}</span>
                                        <span className="tabular-nums">
                                            {trays[slug]?.length ?? 0}/{MAX_COMPARE_ITEMS}
                                        </span>
                                    </button>
                                ))}
                            </div>
                        )}

                        <AnimatePresence initial={false}>
                            {expanded && (
                                <motion.div
                                    initial={{ opacity: 0, height: 0 }}
                                    animate={{ opacity: 1, height: 'auto' }}
                                    exit={{ opacity: 0, height: 0 }}
                                    transition={{ duration: 0.24, ease: EASE_MECHANICAL }}
                                    className="overflow-hidden border-b border-border"
                                >
                                    <div className="grid grid-cols-1 gap-2 py-3 sm:grid-cols-2 lg:grid-cols-5">
                                        {items.map((item, index) => (
                                            <div
                                                key={item.productSlug}
                                                className="flex flex-col gap-2 border border-border bg-background p-2"
                                            >
                                                <div className="flex items-start gap-2">
                                                    <div className="relative shrink-0">
                                                        <ProductImage
                                                            src={item.imageUrl}
                                                            brandName={item.brandName}
                                                            alt={item.name}
                                                            categorySlug={item.categorySlug}
                                                            className="size-10 border border-border"
                                                        />
                                                        <span className="absolute start-0 top-0 bg-foreground px-1 font-mono text-[9px] leading-4 text-background tabular-nums">
                                                            #{index + 1}
                                                        </span>
                                                    </div>
                                                    <div className="min-w-0 flex-1 text-start">
                                                        <BrandBadge
                                                            name={item.brandName}
                                                            logoUrl={item.brandLogoUrl}
                                                            size="xs"
                                                        />
                                                        <p className="truncate text-xs font-medium text-foreground">
                                                            {item.name}
                                                        </p>
                                                        {item.overallScore !== undefined &&
                                                            item.overallScore !== null && (
                                                                <p className="font-mono text-[10px] text-primary tabular-nums">
                                                                    {formatScore(item.overallScore)}
                                                                </p>
                                                            )}
                                                    </div>
                                                </div>
                                                <div className="flex items-center justify-between gap-1 border-t border-border pt-1.5">
                                                    <div className="flex items-center gap-1">
                                                        <Button
                                                            type="button"
                                                            variant="outline"
                                                            size="icon-xs"
                                                            disabled={index === 0}
                                                            onClick={() => reorderItems(activeSlug, index, index - 1)}
                                                            aria-label={t.compareDock.moveEarlier}
                                                        >
                                                            <ArrowLeftIcon className="size-3 rtl:rotate-180" />
                                                        </Button>
                                                        <Button
                                                            type="button"
                                                            variant="outline"
                                                            size="icon-xs"
                                                            disabled={index === items.length - 1}
                                                            onClick={() => reorderItems(activeSlug, index, index + 1)}
                                                            aria-label={t.compareDock.moveLater}
                                                        >
                                                            <ArrowRightIcon className="size-3 rtl:rotate-180" />
                                                        </Button>
                                                    </div>
                                                    <Button
                                                        type="button"
                                                        variant="ghost"
                                                        size="icon-xs"
                                                        onClick={() => removeItem(activeSlug, item.productSlug)}
                                                        aria-label={t.compareDock.removeItem}
                                                        className="text-muted-foreground hover:text-destructive"
                                                    >
                                                        <XIcon className="size-3" />
                                                    </Button>
                                                </div>
                                            </div>
                                        ))}
                                    </div>
                                </motion.div>
                            )}
                        </AnimatePresence>

                        <div className="flex flex-wrap items-center justify-between gap-3 py-2.5">
                            <div className="flex min-w-0 items-center gap-3">
                                <button
                                    type="button"
                                    onClick={() => setExpanded((prev) => !prev)}
                                    className="flex cursor-pointer items-center gap-2 text-start outline-none"
                                >
                                    <Badge
                                        variant="default"
                                        className="rounded-none bg-foreground font-mono text-[10px] text-background tabular-nums"
                                    >
                                        {items.length}/{MAX_COMPARE_ITEMS}
                                    </Badge>
                                    <span className="truncate font-mono text-xs font-medium text-foreground">
                                        {findCategoryName(categories, activeSlug)}
                                    </span>
                                    {expanded ? (
                                        <ChevronDownIcon className="size-3.5 text-muted-foreground" />
                                    ) : (
                                        <ChevronUpIcon className="size-3.5 text-muted-foreground" />
                                    )}
                                </button>

                                <div className="hidden items-center gap-1 md:flex">
                                    {items.slice(0, 6).map((item) => (
                                        <button
                                            key={item.productSlug}
                                            type="button"
                                            title={`${item.name} — ${t.compareDock.removeItem}`}
                                            onClick={() => removeItem(activeSlug, item.productSlug)}
                                            className="group relative size-8 shrink-0 cursor-pointer border border-border bg-background"
                                        >
                                            <ProductImage
                                                src={item.imageUrl}
                                                brandName={item.brandName}
                                                alt={item.name}
                                                categorySlug={item.categorySlug}
                                                className="size-full"
                                            />
                                            <span className="absolute inset-0 hidden items-center justify-center bg-background/85 text-foreground group-hover:flex">
                                                <XIcon className="size-3" />
                                            </span>
                                        </button>
                                    ))}
                                    {items.length > 6 && (
                                        <span className="flex size-8 items-center justify-center border border-border bg-muted font-mono text-[10px] text-muted-foreground tabular-nums">
                                            +{items.length - 6}
                                        </span>
                                    )}
                                </div>

                                {items.length === 1 && (
                                    <span className="hidden text-xs text-muted-foreground xl:inline">
                                        {t.compareDock.addMoreHint}
                                    </span>
                                )}
                            </div>

                            <div className="flex items-center gap-2">
                                <Button
                                    type="button"
                                    variant="ghost"
                                    size="sm"
                                    onClick={() => clearCategory(activeSlug)}
                                    className="gap-1.5 rounded-none text-muted-foreground hover:text-destructive"
                                >
                                    <Trash2Icon className="size-3.5" />
                                    <span className="hidden sm:inline">{t.compareDock.clearTray}</span>
                                </Button>
                                <Button
                                    type="button"
                                    variant="outline"
                                    size="sm"
                                    onClick={() => setExpanded((prev) => !prev)}
                                    className="hidden rounded-none sm:inline-flex"
                                >
                                    {expanded ? t.compareDock.collapseTray : t.compareDock.openTray}
                                </Button>
                                <Link
                                    href={compareUrl}
                                    className={cn(
                                        'inline-flex h-7 items-center gap-1.5 bg-primary px-3 font-mono text-xs font-medium tracking-wider text-primary-foreground uppercase transition-colors hover:bg-primary/90',
                                        items.length < 2 && 'opacity-80',
                                    )}
                                >
                                    <span>
                                        {t.compareDock.compareNow} ({items.length})
                                    </span>
                                    <ArrowRightIcon className="size-3.5 rtl:rotate-180" />
                                </Link>
                            </div>
                        </div>
                    </div>
                </motion.aside>
            )}
        </AnimatePresence>
    );
}

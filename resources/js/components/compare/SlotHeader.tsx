import { Link } from '@inertiajs/react';
import { ChevronLeftIcon, ChevronRightIcon, PinIcon, XIcon } from 'lucide-react';
import { getSlotColor, SlotBadge } from '@/components/charts/palette';
import {
    formatSignedPriceDelta,
    formatSignedScoreDelta,
    type ComputedSlotMetrics,
} from '@/components/compare/compare-utils';
import { BrandBadge } from '@/components/ui/brand-badge';
import { ProductImage } from '@/components/ui/product-image';
import { formatScore } from '@/lib/currency';
import { getMessages, localePath } from '@/lib/i18n';
import { cn } from '@/lib/utils';
import type { Currency, Locale } from '@/types/picapare';

export interface SlotHeaderProps {
    metric: ComputedSlotMetrics;
    categorySlug: string;
    locale: Locale;
    currency: Currency;
    isBaseline: boolean;
    baselineMetric: ComputedSlotMetrics | null;
    isValuePreset: boolean;
    deltaMode: boolean;
    isHighlighted: boolean;
    canRemove: boolean;
    isFirst: boolean;
    isLast: boolean;
    onPinBaseline: () => void;
    onMoveStart: () => void;
    onMoveEnd: () => void;
    onRemove: () => void;
    onSwitchVariant: (variantSlug: string) => void;
    onHover: (active: boolean) => void;
}

export function SlotHeader({
    metric,
    categorySlug,
    locale,
    currency,
    isBaseline,
    baselineMetric,
    isValuePreset,
    deltaMode,
    isHighlighted,
    canRemove,
    isFirst,
    isLast,
    onPinBaseline,
    onMoveStart,
    onMoveEnd,
    onRemove,
    onSwitchVariant,
    onHover,
}: SlotHeaderProps) {
    const t = getMessages(locale);
    const { slot, slotIndex } = metric;
    const accent = getSlotColor(slotIndex);

    const scoreDelta =
        deltaMode && !isBaseline && baselineMetric
            ? formatSignedScoreDelta(metric.displayScore, baselineMetric.displayScore)
            : null;
    const priceDelta =
        deltaMode && !isBaseline && baselineMetric && metric.priceMinor !== null && baselineMetric.priceMinor !== null
            ? formatSignedPriceDelta(metric.priceMinor, baselineMetric.priceMinor, currency, locale)
            : null;

    return (
        <div
            onMouseEnter={() => onHover(true)}
            onMouseLeave={() => onHover(false)}
            className={cn(
                'flex h-full flex-col gap-2 bg-card p-3 text-start transition-colors',
                isHighlighted && 'bg-muted/35',
            )}
            style={{ borderTop: `3px solid ${accent}` }}
        >
            <div className="flex items-center justify-between gap-1">
                <div className="flex items-center gap-1.5">
                    <SlotBadge index={slotIndex} size="sm" active={isHighlighted} />
                    <button
                        type="button"
                        onClick={onPinBaseline}
                        aria-pressed={isBaseline}
                        title={isBaseline ? t.compare.unpinBaseline : t.compare.pinBaseline}
                        className={cn(
                            'inline-flex h-5 cursor-pointer items-center gap-1 rounded-none border px-1.5 font-mono text-[9px] font-semibold uppercase transition-colors',
                            isBaseline
                                ? 'border-primary bg-primary text-primary-foreground'
                                : 'border-border bg-background text-muted-foreground hover:border-foreground hover:text-foreground',
                        )}
                    >
                        <PinIcon className="size-2.5" aria-hidden="true" />
                        <span>{isBaseline ? t.compare.baselineBadge : t.compare.pinBaseline}</span>
                    </button>
                </div>

                <div className="flex items-center gap-0.5">
                    <button
                        type="button"
                        onClick={onMoveStart}
                        disabled={isFirst || isBaseline}
                        aria-label={t.compare.moveStart}
                        title={t.compare.moveStart}
                        className="inline-flex size-5 cursor-pointer items-center justify-center border border-border bg-background text-muted-foreground hover:text-foreground disabled:cursor-not-allowed disabled:opacity-30"
                    >
                        <ChevronLeftIcon className="size-3 rtl:rotate-180" />
                    </button>
                    <button
                        type="button"
                        onClick={onMoveEnd}
                        disabled={isLast || isBaseline}
                        aria-label={t.compare.moveEnd}
                        title={t.compare.moveEnd}
                        className="inline-flex size-5 cursor-pointer items-center justify-center border border-border bg-background text-muted-foreground hover:text-foreground disabled:cursor-not-allowed disabled:opacity-30"
                    >
                        <ChevronRightIcon className="size-3 rtl:rotate-180" />
                    </button>
                    {canRemove && (
                        <button
                            type="button"
                            onClick={onRemove}
                            aria-label={t.compare.removeSlot}
                            title={t.compare.removeSlot}
                            className="inline-flex size-5 cursor-pointer items-center justify-center border border-border bg-background text-muted-foreground hover:border-destructive hover:text-destructive"
                        >
                            <XIcon className="size-3" />
                        </button>
                    )}
                </div>
            </div>

            <Link
                href={localePath(
                    locale,
                    slot.activeVariant
                        ? `p/${slot.slug}?variant=${encodeURIComponent(slot.activeVariant.slug)}`
                        : `p/${slot.slug}`,
                )}
                className="group block"
            >
                <ProductImage
                    src={slot.primaryImage?.url}
                    brandName={slot.brand.name}
                    specs={slot.effectiveSpecs}
                    alt={slot.name}
                    categorySlug={categorySlug}
                    className="h-24 w-full border border-border"
                />
                <BrandBadge name={slot.brand.name} logoUrl={slot.brand.logoUrl} size="xs" className="mt-2" />
                <p className="line-clamp-2 min-h-[2.25rem] text-xs leading-snug font-semibold text-foreground group-hover:text-primary">
                    {slot.name}
                </p>
            </Link>

            <div className="mt-auto flex flex-col gap-2 pt-1">
                {slot.variants.length > 1 ? (
                    <label className="flex flex-col gap-1">
                        <span className="sr-only">{t.compare.variantLabel}</span>
                        <select
                            value={slot.activeVariant?.slug ?? ''}
                            onChange={(event) => onSwitchVariant(event.target.value)}
                            className="h-7 w-full cursor-pointer rounded-none border border-input bg-background px-1.5 font-mono text-[10px] text-foreground focus-visible:border-primary focus-visible:outline-none"
                        >
                            {slot.variants.map((variant) => (
                                <option key={variant.id} value={variant.slug}>
                                    {variant.label}
                                </option>
                            ))}
                        </select>
                    </label>
                ) : slot.activeVariant ? (
                    <span className="truncate border border-border bg-muted/50 px-1.5 py-1 font-mono text-[10px] text-muted-foreground">
                        {slot.activeVariant.label}
                    </span>
                ) : null}

                <div className="flex items-end justify-between gap-2 border-t border-border pt-2">
                    <div className="flex flex-col">
                        <div className="flex items-baseline gap-1 font-mono tabular-nums">
                            <span className="text-xl leading-none font-bold text-primary">
                                {formatScore(metric.displayScore)}
                            </span>
                            {isValuePreset && (
                                <span className="border border-primary/50 bg-primary/10 px-1 py-px text-[8px] font-semibold text-primary uppercase">
                                    {t.compare.valueBadge}
                                </span>
                            )}
                        </div>
                        {scoreDelta?.text && (
                            <span
                                className={cn(
                                    'mt-0.5 font-mono text-[9px] font-semibold tabular-nums',
                                    scoreDelta.sentiment === 'better' && 'text-[#007A59] dark:text-[#34D399]',
                                    scoreDelta.sentiment === 'worse' && 'text-destructive',
                                    scoreDelta.sentiment === 'neutral' && 'text-muted-foreground',
                                )}
                            >
                                {scoreDelta.text}
                            </span>
                        )}
                    </div>

                    <div className="flex flex-col items-end text-end font-mono tabular-nums">
                        <span className="text-[11px] font-semibold text-foreground">{metric.priceFormatted}</span>
                        {metric.priceInfo?.isRegionalOverride && (
                            <span className="text-[8px] font-semibold tracking-wider text-primary uppercase">
                                {t.common.regionalPrice}
                            </span>
                        )}
                        {priceDelta && (
                            <span
                                className={cn(
                                    'text-[9px] font-semibold',
                                    priceDelta.sentiment === 'better' && 'text-[#007A59] dark:text-[#34D399]',
                                    priceDelta.sentiment === 'worse' && 'text-destructive',
                                    priceDelta.sentiment === 'neutral' && 'text-muted-foreground',
                                )}
                            >
                                {priceDelta.text}
                            </span>
                        )}
                    </div>
                </div>
            </div>
        </div>
    );
}

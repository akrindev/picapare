import { ChevronDownIcon, ChevronRightIcon, InfoIcon } from 'lucide-react';
import { Fragment, useEffect, useMemo, useRef, useState } from 'react';
import { SlotBadge } from '@/components/charts/palette';
import { SpecSparkbar } from '@/components/charts/SpecSparkbar';
import {
    analyzeSpecRow,
    formatSignedPriceDelta,
    formatSignedScoreDelta,
    type ComputedSlotMetrics,
} from '@/components/compare/compare-utils';
import { SlotHeader } from '@/components/compare/SlotHeader';
import { Tooltip, TooltipContent, TooltipProvider, TooltipTrigger } from '@/components/ui/tooltip';
import { formatScore } from '@/lib/currency';
import { getMessages } from '@/lib/i18n';
import { cn } from '@/lib/utils';
import type { Currency, Direction, Locale, SpecGroupRow } from '@/types/picapare';

export interface DesktopCompareMatrixProps {
    metrics: ComputedSlotMetrics[];
    specGroups: SpecGroupRow[];
    categorySlug: string;
    locale: Locale;
    dir: Direction;
    currency: Currency;
    baselineId: number | null;
    highlightedId: number | null;
    isValuePreset: boolean;
    diffOnly: boolean;
    autoWinner: boolean;
    deltaMode: boolean;
    searchSpec: string;
    expandedGroups: Record<number, boolean>;
    onToggleGroup: (groupId: number) => void;
    onPinBaseline: (productId: number) => void;
    onMoveSlot: (fromIndex: number, toIndex: number) => void;
    onRemoveSlot: (productId: number) => void;
    onSwitchVariant: (productId: number, variantSlug: string) => void;
    onHighlight: (productId: number | null) => void;
}

export function DesktopCompareMatrix({
    metrics,
    specGroups,
    categorySlug,
    locale,
    dir,
    currency,
    baselineId,
    highlightedId,
    isValuePreset,
    diffOnly,
    autoWinner,
    deltaMode,
    searchSpec,
    expandedGroups,
    onToggleGroup,
    onPinBaseline,
    onMoveSlot,
    onRemoveSlot,
    onSwitchVariant,
    onHighlight,
}: DesktopCompareMatrixProps) {
    const t = getMessages(locale);
    const scrollContainerRef = useRef<HTMLDivElement | null>(null);
    const headerCellRefs = useRef<Record<number, HTMLTableCellElement | null>>({});
    const [hasOverflowEnd, setHasOverflowEnd] = useState(false);

    const orderedMetrics = useMemo(() => {
        if (baselineId === null) return metrics;
        const base = metrics.find((entry) => entry.slot.productId === baselineId);
        if (!base) return metrics;
        return [base, ...metrics.filter((entry) => entry.slot.productId !== baselineId)];
    }, [metrics, baselineId]);

    const baselineMetric =
        orderedMetrics.find((entry) => entry.slot.productId === baselineId) ?? orderedMetrics[0] ?? null;
    const rawSlots = useMemo(() => orderedMetrics.map((entry) => entry.slot), [orderedMetrics]);

    const updateOverflowState = () => {
        const el = scrollContainerRef.current;
        if (!el) return;
        const remaining = el.scrollWidth - el.clientWidth - Math.abs(el.scrollLeft);
        setHasOverflowEnd(el.scrollWidth > el.clientWidth + 4 && remaining > 8);
    };

    useEffect(() => {
        updateOverflowState();
        window.addEventListener('resize', updateOverflowState);
        return () => window.removeEventListener('resize', updateOverflowState);
    }, [orderedMetrics.length, diffOnly, searchSpec]);

    const jumpToSlot = (productId: number) => {
        const target = headerCellRefs.current[productId];
        if (target) {
            target.scrollIntoView({ behavior: 'smooth', inline: 'center', block: 'nearest' });
            onHighlight(productId);
        }
    };

    const query = searchSpec.trim().toLowerCase();

    const filteredGroups = useMemo(() => {
        return specGroups
            .map((group) => {
                const rows = group.definitions
                    .filter((def) => {
                        if (!query) return true;
                        return (
                            def.label.toLowerCase().includes(query) ||
                            def.key.toLowerCase().includes(query) ||
                            group.name.toLowerCase().includes(query)
                        );
                    })
                    .map((def) => ({
                        def,
                        analysis: analyzeSpecRow(
                            rawSlots,
                            def,
                            baselineMetric?.slot.productId ?? null,
                            t.common.yes,
                            t.common.no,
                            locale,
                        ),
                    }))
                    .filter(({ analysis }) => !diffOnly || analysis.hasDifference);

                return { group, rows };
            })
            .filter(({ rows }) => rows.length > 0);
    }, [specGroups, query, rawSlots, baselineMetric, t.common.yes, t.common.no, locale, diffOnly]);

    const validPrices = orderedMetrics.map((m) => m.priceMinor).filter((n): n is number => n !== null);
    const minPrice = validPrices.length >= 2 ? Math.min(...validPrices) : null;
    const priceWinners = new Set<number>();
    if (minPrice !== null) {
        const leaders = orderedMetrics.filter((m) => m.priceMinor === minPrice);
        if (leaders.length > 0 && leaders.length < validPrices.length) {
            for (const entry of leaders) priceWinners.add(entry.slot.productId);
        }
    }

    const validScores = orderedMetrics.map((m) => m.displayScore).filter((n): n is number => n !== null);
    const maxScore = validScores.length >= 2 ? Math.max(...validScores) : null;
    const scoreWinners = new Set<number>();
    if (maxScore !== null) {
        const leaders = orderedMetrics.filter(
            (m) => m.displayScore !== null && Math.abs(m.displayScore - maxScore) < 0.05,
        );
        if (leaders.length > 0 && leaders.length < validScores.length) {
            for (const entry of leaders) scoreWinners.add(entry.slot.productId);
        }
    }

    const getStickyBaselineClass = (isBase: boolean, isHead: boolean, solidBg = 'bg-card') =>
        cn(
            isBase && `sticky start-[200px] xl:start-[232px] border-e-2 border-primary/50 ${solidBg}`,
            isBase && (isHead ? 'z-[35]' : 'z-10'),
        );

    return (
        <TooltipProvider delay={120}>
            <div className="flex flex-col border border-border bg-card">
                <div className="flex flex-wrap items-center justify-between gap-2 border-b border-border bg-muted/40 px-3 py-2">
                    <div className="flex flex-wrap items-center gap-1.5">
                        <span className="font-mono text-[10px] tracking-[0.12em] text-muted-foreground uppercase">
                            {t.compare.quickJump}
                        </span>
                        {metrics.map((metric) => {
                            const isBase = metric.slot.productId === baselineMetric?.slot.productId;
                            const isHl = metric.slot.productId === highlightedId;
                            return (
                                <button
                                    key={metric.slot.productId}
                                    type="button"
                                    onClick={() => jumpToSlot(metric.slot.productId)}
                                    className={cn(
                                        'inline-flex cursor-pointer items-center gap-1 rounded-none border px-1.5 py-0.5 text-[10px] transition-colors',
                                        isHl
                                            ? 'border-foreground bg-foreground text-background'
                                            : isBase
                                              ? 'border-primary bg-background text-foreground'
                                              : 'border-border bg-background text-muted-foreground hover:text-foreground',
                                    )}
                                >
                                    <SlotBadge index={metric.slotIndex} size="xs" />
                                    <span className="max-w-[90px] truncate">{metric.slot.name}</span>
                                </button>
                            );
                        })}
                    </div>

                    {hasOverflowEnd && (
                        <span className="font-mono text-[10px] text-muted-foreground">{t.compare.scrollHint} →</span>
                    )}
                </div>

                <div className="relative">
                    <div
                        ref={scrollContainerRef}
                        onScroll={updateOverflowState}
                        className="max-h-[78vh] overflow-auto snap-x snap-mandatory xl:snap-none"
                    >
                        <table className="w-max min-w-full table-fixed border-separate border-spacing-0 text-xs">
                            <thead>
                                <tr>
                                    <th className="sticky start-0 top-0 z-40 w-[200px] min-w-[200px] border-e border-b border-border bg-card p-3 text-start align-bottom xl:w-[232px] xl:min-w-[232px]">
                                        <span className="font-mono text-[10px] tracking-[0.14em] text-muted-foreground uppercase">
                                            {t.compare.keySpecsHeading}
                                        </span>
                                        <p className="mt-1 font-mono text-[11px] font-semibold text-foreground tabular-nums">
                                            {orderedMetrics.length} {t.compare.slotsCount}
                                        </p>
                                    </th>

                                    {orderedMetrics.map((metric) => {
                                        const isBase = metric.slot.productId === baselineMetric?.slot.productId;
                                        const origIdx = metric.slotIndex;
                                        return (
                                            <th
                                                key={metric.slot.productId}
                                                ref={(el) => {
                                                    headerCellRefs.current[metric.slot.productId] = el;
                                                }}
                                                className={cn(
                                                    'sticky top-0 w-[224px] min-w-[224px] snap-start border-e border-b border-border bg-card p-0 align-top last:border-e-0 xl:w-[216px] xl:min-w-[216px]',
                                                    isBase ? 'z-[35]' : 'z-30',
                                                    getStickyBaselineClass(isBase, true),
                                                )}
                                            >
                                                <SlotHeader
                                                    metric={metric}
                                                    categorySlug={categorySlug}
                                                    locale={locale}
                                                    currency={currency}
                                                    isBaseline={isBase}
                                                    baselineMetric={baselineMetric}
                                                    isValuePreset={isValuePreset}
                                                    deltaMode={deltaMode}
                                                    isHighlighted={highlightedId === metric.slot.productId}
                                                    canRemove={metrics.length > 2}
                                                    isFirst={origIdx === 0}
                                                    isLast={origIdx === metrics.length - 1}
                                                    onPinBaseline={() => onPinBaseline(metric.slot.productId)}
                                                    onMoveStart={() => onMoveSlot(origIdx, origIdx - 1)}
                                                    onMoveEnd={() => onMoveSlot(origIdx, origIdx + 1)}
                                                    onRemove={() => onRemoveSlot(metric.slot.productId)}
                                                    onSwitchVariant={(slug) =>
                                                        onSwitchVariant(metric.slot.productId, slug)
                                                    }
                                                    onHighlight={(active) =>
                                                        onHighlight(active ? metric.slot.productId : null)
                                                    }
                                                />
                                            </th>
                                        );
                                    })}
                                </tr>
                            </thead>

                            <tbody>
                                <tr>
                                    <th className="sticky start-0 z-20 border-e border-b border-border bg-muted/40 px-3 py-2.5 text-start font-mono text-[10px] font-semibold tracking-wider text-foreground uppercase">
                                        {t.compare.priceRow} ({currency})
                                    </th>
                                    {orderedMetrics.map((metric) => {
                                        const isBase = metric.slot.productId === baselineMetric?.slot.productId;
                                        const priceDelta =
                                            deltaMode &&
                                            !isBase &&
                                            baselineMetric?.priceMinor !== null &&
                                            baselineMetric?.priceMinor !== undefined &&
                                            metric.priceMinor !== null
                                                ? formatSignedPriceDelta(
                                                      metric.priceMinor,
                                                      baselineMetric.priceMinor,
                                                      currency,
                                                      locale,
                                                  )
                                                : null;
                                        return (
                                            <td
                                                key={metric.slot.productId}
                                                className={cn(
                                                    'border-e border-b border-border bg-card px-3 py-2.5 align-top last:border-e-0',
                                                    getStickyBaselineClass(isBase, false),
                                                    highlightedId === metric.slot.productId &&
                                                        (isBase ? 'bg-muted' : 'bg-muted/35'),
                                                )}
                                            >
                                                <SpecSparkbar
                                                    slotIndex={metric.slotIndex}
                                                    formattedValue={metric.priceFormatted}
                                                    numericValue={metric.priceMinor}
                                                    minValue={validPrices.length > 0 ? Math.min(...validPrices) : null}
                                                    maxValue={validPrices.length > 0 ? Math.max(...validPrices) : null}
                                                    isWinner={priceWinners.has(metric.slot.productId)}
                                                    isBaseline={isBase}
                                                    deltaText={priceDelta?.text ?? null}
                                                    deltaSentiment={priceDelta?.sentiment ?? null}
                                                    deltaMode={deltaMode}
                                                    showAutoWinner={autoWinner}
                                                    winnerLabel={t.compare.winnerBadge}
                                                    sameLabel={t.compare.sameAsBaseline}
                                                    dir={dir}
                                                    compact
                                                />
                                            </td>
                                        );
                                    })}
                                </tr>

                                <tr>
                                    <th className="sticky start-0 z-20 border-e border-b border-border bg-muted/40 px-3 py-2.5 text-start font-mono text-[10px] font-semibold tracking-wider text-foreground uppercase">
                                        {t.compare.scoreRow}
                                        {isValuePreset && (
                                            <span className="ms-1.5 border border-primary/50 bg-primary/10 px-1 py-px text-[8px] text-primary">
                                                {t.compare.valueBadge}
                                            </span>
                                        )}
                                    </th>
                                    {orderedMetrics.map((metric) => {
                                        const isBase = metric.slot.productId === baselineMetric?.slot.productId;
                                        const scoreDelta =
                                            deltaMode && !isBase && baselineMetric
                                                ? formatSignedScoreDelta(
                                                      metric.displayScore,
                                                      baselineMetric.displayScore,
                                                  )
                                                : null;
                                        return (
                                            <td
                                                key={metric.slot.productId}
                                                className={cn(
                                                    'border-e border-b border-border bg-card px-3 py-2.5 align-top last:border-e-0',
                                                    getStickyBaselineClass(isBase, false),
                                                    highlightedId === metric.slot.productId &&
                                                        (isBase ? 'bg-muted' : 'bg-muted/35'),
                                                )}
                                            >
                                                <SpecSparkbar
                                                    slotIndex={metric.slotIndex}
                                                    formattedValue={formatScore(metric.displayScore)}
                                                    numericValue={metric.displayScore}
                                                    minValue={0}
                                                    maxValue={100}
                                                    isWinner={scoreWinners.has(metric.slot.productId)}
                                                    isBaseline={isBase}
                                                    deltaText={scoreDelta?.text ?? null}
                                                    deltaSentiment={scoreDelta?.sentiment ?? null}
                                                    deltaMode={deltaMode}
                                                    showAutoWinner={autoWinner}
                                                    winnerLabel={t.compare.winnerBadge}
                                                    sameLabel={t.compare.sameAsBaseline}
                                                    dir={dir}
                                                    compact
                                                />
                                            </td>
                                        );
                                    })}
                                </tr>

                                <tr>
                                    <th className="sticky start-0 z-20 border-e border-b border-border bg-muted/40 px-3 py-2.5 text-start font-mono text-[10px] font-semibold tracking-wider text-muted-foreground uppercase">
                                        {t.compare.completenessRow}
                                    </th>
                                    {orderedMetrics.map((metric) => {
                                        const isBase = metric.slot.productId === baselineMetric?.slot.productId;
                                        const diff =
                                            deltaMode && !isBase && baselineMetric
                                                ? Math.round(metric.completeness - baselineMetric.completeness)
                                                : null;
                                        return (
                                            <td
                                                key={metric.slot.productId}
                                                className={cn(
                                                    'border-e border-b border-border bg-card px-3 py-2.5 align-top font-mono text-[11px] text-muted-foreground tabular-nums last:border-e-0',
                                                    getStickyBaselineClass(isBase, false),
                                                )}
                                            >
                                                <span>{Math.round(metric.completeness)}%</span>
                                                {diff !== null && (
                                                    <span
                                                        className={cn(
                                                            'ms-2 text-[10px] font-semibold',
                                                            diff > 0 && 'text-[#007A59] dark:text-[#34D399]',
                                                            diff < 0 && 'text-destructive',
                                                        )}
                                                    >
                                                        {diff === 0 ? '=' : diff > 0 ? `+${diff}%` : `${diff}%`}
                                                    </span>
                                                )}
                                            </td>
                                        );
                                    })}
                                </tr>

                                {filteredGroups.length === 0 ? (
                                    <tr>
                                        <td
                                            colSpan={orderedMetrics.length + 1}
                                            className="px-4 py-10 text-center font-mono text-xs text-muted-foreground"
                                        >
                                            {t.compare.noMatchingSpecs}
                                        </td>
                                    </tr>
                                ) : (
                                    filteredGroups.map(({ group, rows }) => {
                                        const isExpanded = expandedGroups[group.id] !== false;
                                        return (
                                            <Fragment key={group.id}>
                                                <tr>
                                                    <th className="sticky start-0 z-20 border-e border-b border-border bg-muted px-3 py-2 text-start">
                                                        <button
                                                            type="button"
                                                            onClick={() => onToggleGroup(group.id)}
                                                            aria-expanded={isExpanded}
                                                            className="flex w-full cursor-pointer items-center justify-between gap-2 text-start"
                                                        >
                                                            <span className="flex items-center gap-1.5 font-mono text-[10px] font-semibold tracking-[0.12em] text-foreground uppercase">
                                                                {isExpanded ? (
                                                                    <ChevronDownIcon className="size-3.5 shrink-0" />
                                                                ) : (
                                                                    <ChevronRightIcon className="size-3.5 shrink-0 rtl:rotate-180" />
                                                                )}
                                                                <span>{group.name}</span>
                                                            </span>
                                                            <span className="font-mono text-[9px] text-muted-foreground tabular-nums">
                                                                {rows.length}
                                                            </span>
                                                        </button>
                                                    </th>
                                                    {orderedMetrics.map((metric) => {
                                                        const isBase =
                                                            metric.slot.productId === baselineMetric?.slot.productId;
                                                        const gScore = metric.groupScores[group.slug];
                                                        const numericScore =
                                                            typeof gScore === 'number' && Number.isFinite(gScore)
                                                                ? gScore
                                                                : null;
                                                        return (
                                                            <td
                                                                key={metric.slot.productId}
                                                                className={cn(
                                                                    'border-e border-b border-border bg-muted px-3 py-2 font-mono text-[10px] tabular-nums last:border-e-0',
                                                                    getStickyBaselineClass(isBase, false, 'bg-muted'),
                                                                )}
                                                            >
                                                                <span className="text-muted-foreground">
                                                                    {t.common.score}:{' '}
                                                                </span>
                                                                <strong className="text-foreground">
                                                                    {formatScore(numericScore)}
                                                                </strong>
                                                            </td>
                                                        );
                                                    })}
                                                </tr>

                                                {isExpanded &&
                                                    rows.map(({ def, analysis }) => (
                                                        <tr key={def.id}>
                                                            <th className="sticky start-0 z-20 border-e border-b border-border bg-card px-3 py-2.5 text-start align-top">
                                                                <div className="flex items-start gap-1.5">
                                                                    <span
                                                                        className={cn(
                                                                            'text-xs leading-snug',
                                                                            def.isKeySpec
                                                                                ? 'font-semibold text-foreground'
                                                                                : 'font-normal text-foreground/90',
                                                                        )}
                                                                    >
                                                                        {def.label}
                                                                    </span>
                                                                    {def.tooltip && (
                                                                        <Tooltip>
                                                                            <TooltipTrigger
                                                                                render={
                                                                                    <button
                                                                                        type="button"
                                                                                        aria-label={def.tooltip}
                                                                                        className="mt-0.5 inline-flex shrink-0 cursor-help text-muted-foreground hover:text-foreground"
                                                                                    />
                                                                                }
                                                                            >
                                                                                <InfoIcon className="size-3" />
                                                                            </TooltipTrigger>
                                                                            <TooltipContent
                                                                                side="top"
                                                                                className="rounded-none text-[11px]"
                                                                            >
                                                                                {def.tooltip}
                                                                            </TooltipContent>
                                                                        </Tooltip>
                                                                    )}
                                                                </div>
                                                            </th>

                                                            {orderedMetrics.map((metric) => {
                                                                const isBase =
                                                                    metric.slot.productId ===
                                                                    baselineMetric?.slot.productId;
                                                                const cell = analysis.perSlot[metric.slot.productId];
                                                                const isWinner = analysis.winnerIds.has(
                                                                    metric.slot.productId,
                                                                );
                                                                return (
                                                                    <td
                                                                        key={metric.slot.productId}
                                                                        onMouseEnter={() =>
                                                                            onHighlight(metric.slot.productId)
                                                                        }
                                                                        onMouseLeave={() => onHighlight(null)}
                                                                        className={cn(
                                                                            'border-e border-b border-border bg-card px-3 py-2.5 align-top transition-colors last:border-e-0',
                                                                            getStickyBaselineClass(isBase, false),
                                                                            highlightedId === metric.slot.productId &&
                                                                                (isBase ? 'bg-muted' : 'bg-muted/35'),
                                                                        )}
                                                                    >
                                                                        <SpecSparkbar
                                                                            slotIndex={metric.slotIndex}
                                                                            formattedValue={cell?.formatted ?? '—'}
                                                                            numericValue={cell?.numeric ?? null}
                                                                            minValue={analysis.minValue}
                                                                            maxValue={analysis.maxValue}
                                                                            isWinner={isWinner}
                                                                            isBaseline={isBase}
                                                                            isOverridden={cell?.isOverridden ?? false}
                                                                            deltaText={cell?.deltaText ?? null}
                                                                            deltaSentiment={
                                                                                cell?.deltaSentiment ?? null
                                                                            }
                                                                            deltaMode={deltaMode}
                                                                            showAutoWinner={autoWinner}
                                                                            winnerLabel={t.compare.winnerBadge}
                                                                            overrideLabel={t.product.overrideBadge}
                                                                            sameLabel={t.compare.sameAsBaseline}
                                                                            dir={dir}
                                                                        />
                                                                    </td>
                                                                );
                                                            })}
                                                        </tr>
                                                    ))}
                                            </Fragment>
                                        );
                                    })
                                )}
                            </tbody>
                        </table>
                    </div>

                    {hasOverflowEnd && (
                        <div
                            aria-hidden="true"
                            className="pointer-events-none absolute inset-y-0 end-0 z-30 w-10"
                            style={{
                                background:
                                    dir === 'rtl'
                                        ? 'linear-gradient(to right, var(--card), transparent)'
                                        : 'linear-gradient(to left, var(--card), transparent)',
                            }}
                        />
                    )}
                </div>
            </div>
        </TooltipProvider>
    );
}

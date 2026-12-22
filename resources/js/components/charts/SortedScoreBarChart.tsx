import { motion } from 'motion/react';
import { useMemo, useState } from 'react';
import { getSlotColor, SlotBadge } from '@/components/charts/palette';
import { EASE_MECHANICAL } from '@/components/motion/motion-section';
import { formatScore } from '@/lib/currency';
import { getMessages } from '@/lib/i18n';
import { cn } from '@/lib/utils';
import type { Direction, Locale, SpecGroupRow } from '@/types/picapare';

export interface ChartScoreItem {
    productId: number;
    slotIndex: number;
    name: string;
    brandName: string;
    overallScore: number | null;
    groupScores: Record<string, number | null>;
}

export interface SortedScoreBarChartProps {
    items: ChartScoreItem[];
    specGroups: SpecGroupRow[];
    baselineId: number | null;
    highlightedId: number | null;
    onHighlight: (productId: number | null) => void;
    activePresetLabel: string;
    locale: Locale;
    dir: Direction;
}

const OVERALL_METRIC_KEY = '__overall__';

export function SortedScoreBarChart({
    items,
    specGroups,
    baselineId,
    highlightedId,
    onHighlight,
    activePresetLabel,
    locale,
    dir,
}: SortedScoreBarChartProps) {
    const t = getMessages(locale);
    const [activeMetric, setActiveMetric] = useState<string>(OVERALL_METRIC_KEY);

    const scorableGroups = useMemo(
        () =>
            specGroups.filter((group) =>
                items.some((item) => {
                    const value = item.groupScores[group.slug];
                    return typeof value === 'number' && Number.isFinite(value);
                }),
            ),
        [specGroups, items],
    );

    const effectiveMetric =
        activeMetric === OVERALL_METRIC_KEY || scorableGroups.some((g) => g.slug === activeMetric)
            ? activeMetric
            : OVERALL_METRIC_KEY;

    const getScore = (item: ChartScoreItem): number | null => {
        const raw = effectiveMetric === OVERALL_METRIC_KEY ? item.overallScore : item.groupScores[effectiveMetric];
        return typeof raw === 'number' && Number.isFinite(raw) ? raw : null;
    };

    const sortedItems = useMemo(() => {
        return [...items].sort((a, b) => {
            const sa =
                effectiveMetric === OVERALL_METRIC_KEY ? a.overallScore : (a.groupScores[effectiveMetric] ?? null);
            const sb =
                effectiveMetric === OVERALL_METRIC_KEY ? b.overallScore : (b.groupScores[effectiveMetric] ?? null);
            if (sa === null && sb === null) return a.slotIndex - b.slotIndex;
            if (sa === null) return 1;
            if (sb === null) return -1;
            if (sb !== sa) return sb - sa;
            return a.slotIndex - b.slotIndex;
        });
    }, [items, effectiveMetric]);

    const baselineItem = items.find((item) => item.productId === baselineId) ?? null;
    const baselineScore = baselineItem ? getScore(baselineItem) : null;
    const metricLabel =
        effectiveMetric === OVERALL_METRIC_KEY
            ? `${t.compare.barMetricOverall} (${activePresetLabel})`
            : (scorableGroups.find((g) => g.slug === effectiveMetric)?.name ?? t.compare.barMetricOverall);

    return (
        <div className="flex h-full flex-col border border-border bg-card text-start">
            <div className="flex flex-col gap-3 border-b border-border p-4">
                <div className="flex items-start justify-between gap-2">
                    <div>
                        <p className="font-mono text-[10px] tracking-[0.14em] text-muted-foreground uppercase">
                            {metricLabel}
                        </p>
                        <h3 className="mt-0.5 text-sm font-semibold text-foreground">{t.compare.barChartTitle}</h3>
                    </div>
                    <span className="shrink-0 border border-border bg-muted px-1.5 py-0.5 font-mono text-[10px] text-muted-foreground tabular-nums">
                        0–100
                    </span>
                </div>

                <div className="flex flex-wrap gap-1">
                    <button
                        type="button"
                        onClick={() => setActiveMetric(OVERALL_METRIC_KEY)}
                        aria-pressed={effectiveMetric === OVERALL_METRIC_KEY}
                        className={cn(
                            'cursor-pointer rounded-none border px-2 py-1 font-mono text-[10px] uppercase transition-colors',
                            effectiveMetric === OVERALL_METRIC_KEY
                                ? 'border-primary bg-primary text-primary-foreground'
                                : 'border-border bg-background text-muted-foreground hover:text-foreground',
                        )}
                    >
                        {t.compare.barMetricOverall}
                    </button>
                    {scorableGroups.map((group) => {
                        const isActive = effectiveMetric === group.slug;
                        return (
                            <button
                                key={group.id}
                                type="button"
                                onClick={() => setActiveMetric(group.slug)}
                                aria-pressed={isActive}
                                className={cn(
                                    'cursor-pointer rounded-none border px-2 py-1 font-mono text-[10px] transition-colors',
                                    isActive
                                        ? 'border-primary bg-primary text-primary-foreground'
                                        : 'border-border bg-background text-muted-foreground hover:text-foreground',
                                )}
                            >
                                {group.name}
                            </button>
                        );
                    })}
                </div>
            </div>

            <div className="flex flex-1 flex-col justify-between gap-3 p-4">
                <div className="flex flex-col gap-2.5">
                    {sortedItems.map((item, rankIndex) => {
                        const score = getScore(item);
                        const clamped = score !== null ? Math.max(0, Math.min(100, score)) : 0;
                        const isBaseline = item.productId === baselineId;
                        const isHighlighted = highlightedId === item.productId;
                        const isDimmed = highlightedId !== null && !isHighlighted && !isBaseline;
                        const delta =
                            score !== null && baselineScore !== null && !isBaseline ? score - baselineScore : null;
                        const barX = dir === 'rtl' ? 100 - clamped : 0;
                        const baseLineX =
                            baselineScore !== null
                                ? dir === 'rtl'
                                    ? 100 - Math.max(0, Math.min(100, baselineScore))
                                    : Math.max(0, Math.min(100, baselineScore))
                                : null;

                        return (
                            <button
                                key={item.productId}
                                type="button"
                                onMouseEnter={() => onHighlight(item.productId)}
                                onMouseLeave={() => onHighlight(null)}
                                onFocus={() => onHighlight(item.productId)}
                                onBlur={() => onHighlight(null)}
                                onClick={() => onHighlight(highlightedId === item.productId ? null : item.productId)}
                                className={cn(
                                    'flex w-full cursor-pointer flex-col gap-1 border p-2 text-start transition-opacity',
                                    isHighlighted
                                        ? 'border-foreground bg-muted/40'
                                        : 'border-transparent hover:border-border',
                                    isDimmed && 'opacity-45',
                                )}
                            >
                                <div className="flex items-center justify-between gap-2">
                                    <div className="flex min-w-0 items-center gap-2">
                                        <span className="w-4 shrink-0 font-mono text-[10px] text-muted-foreground tabular-nums">
                                            {rankIndex + 1}.
                                        </span>
                                        <SlotBadge index={item.slotIndex} size="xs" active={isHighlighted} />
                                        <span className="truncate text-xs font-medium text-foreground">
                                            <span className="text-muted-foreground">{item.brandName}</span> {item.name}
                                        </span>
                                        {isBaseline && (
                                            <span className="shrink-0 border border-primary/60 bg-primary/10 px-1 py-px font-mono text-[8px] font-semibold tracking-wider text-primary uppercase">
                                                {t.compare.baselineBadge}
                                            </span>
                                        )}
                                    </div>
                                    <div className="flex shrink-0 items-baseline gap-1.5 font-mono tabular-nums">
                                        {delta !== null && (
                                            <span
                                                className={cn(
                                                    'text-[10px] font-medium',
                                                    delta > 0.05 && 'text-[#007A59] dark:text-[#34D399]',
                                                    delta < -0.05 && 'text-destructive',
                                                    Math.abs(delta) <= 0.05 && 'text-muted-foreground',
                                                )}
                                            >
                                                {delta > 0.05
                                                    ? `+${delta.toFixed(1)}`
                                                    : delta < -0.05
                                                      ? delta.toFixed(1)
                                                      : '0.0'}
                                            </span>
                                        )}
                                        <span className="text-xs font-semibold text-foreground">
                                            {formatScore(score)}
                                        </span>
                                    </div>
                                </div>

                                <svg
                                    viewBox="0 0 100 12"
                                    preserveAspectRatio="none"
                                    aria-hidden="true"
                                    className="h-3.5 w-full rounded-none bg-muted"
                                >
                                    {[25, 50, 75].map((tick) => (
                                        <line
                                            key={tick}
                                            x1={tick}
                                            y1={0}
                                            x2={tick}
                                            y2={12}
                                            stroke="currentColor"
                                            strokeOpacity={0.14}
                                            strokeWidth={0.4}
                                        />
                                    ))}
                                    {score !== null && (
                                        <motion.rect
                                            y={0}
                                            height={12}
                                            initial={false}
                                            animate={{
                                                x: barX,
                                                width: clamped,
                                            }}
                                            transition={{ duration: 0.32, ease: EASE_MECHANICAL }}
                                            fill={getSlotColor(item.slotIndex)}
                                        />
                                    )}
                                    {baseLineX !== null && !isBaseline && (
                                        <line
                                            x1={baseLineX}
                                            y1={0}
                                            x2={baseLineX}
                                            y2={12}
                                            stroke="currentColor"
                                            strokeWidth={0.8}
                                            strokeDasharray="1.5 1.5"
                                            strokeOpacity={0.85}
                                        />
                                    )}
                                </svg>
                            </button>
                        );
                    })}
                </div>

                <div className="flex items-center justify-between border-t border-border pt-2 font-mono text-[9px] text-muted-foreground tabular-nums">
                    <span>0</span>
                    <span>25</span>
                    <span>50</span>
                    <span>75</span>
                    <span>100</span>
                </div>
            </div>
        </div>
    );
}

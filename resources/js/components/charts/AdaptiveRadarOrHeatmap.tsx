import { motion } from 'motion/react';
import { useEffect, useMemo, useState } from 'react';
import { getSlotColor, SlotBadge } from '@/components/charts/palette';
import type { ChartScoreItem } from '@/components/charts/SortedScoreBarChart';
import { EASE_MECHANICAL } from '@/components/motion/motion-section';
import { formatScore } from '@/lib/currency';
import { getMessages } from '@/lib/i18n';
import { cn } from '@/lib/utils';
import type { Direction, Locale, SpecGroupRow } from '@/types/picapare';

export interface AdaptiveRadarOrHeatmapProps {
    items: ChartScoreItem[];
    specGroups: SpecGroupRow[];
    baselineId: number | null;
    highlightedId: number | null;
    onHover: (productId: number | null) => void;
    onSelect: (productId: number) => void;
    locale: Locale;
    dir: Direction;
}

type VizMode = 'radar' | 'heatmap';

const RADAR_CX = 230;
const RADAR_CY = 178;
const RADAR_RADIUS = 114;
const GRID_LEVELS = [25, 50, 75, 100] as const;

function polarToCartesian(cx: number, cy: number, radius: number, angleRad: number): { x: number; y: number } {
    return {
        x: cx + radius * Math.cos(angleRad),
        y: cy + radius * Math.sin(angleRad),
    };
}

function heatmapCellStyle(score: number | null): { bgClass: string; textClass: string } {
    if (score === null || !Number.isFinite(score)) {
        return { bgClass: 'bg-muted/60', textClass: 'text-muted-foreground' };
    }
    if (score >= 85) {
        return { bgClass: 'bg-[#007A59] dark:bg-[#047857]', textClass: 'text-white' };
    }
    if (score >= 70) {
        return { bgClass: 'bg-[#007A59]/22 dark:bg-[#007A59]/45', textClass: 'text-foreground' };
    }
    if (score >= 50) {
        return { bgClass: 'bg-[#E69F00]/22 dark:bg-[#E69F00]/35', textClass: 'text-foreground' };
    }
    if (score >= 30) {
        return { bgClass: 'bg-[#D94E2A]/18 dark:bg-[#D94E2A]/35', textClass: 'text-foreground' };
    }
    return { bgClass: 'bg-[#D94E2A]/82 dark:bg-[#B83B1D]', textClass: 'text-white' };
}

function shortAxisLabel(label: string): string {
    return label.length > 16 ? `${label.slice(0, 15)}…` : label;
}

export function AdaptiveRadarOrHeatmap({
    items,
    specGroups,
    baselineId,
    highlightedId,
    onHover,
    onSelect,
    locale,
    dir,
}: AdaptiveRadarOrHeatmapProps) {
    const t = getMessages(locale);
    const forceSpotlight = items.length >= 5;
    const [mode, setMode] = useState<VizMode>(forceSpotlight ? 'heatmap' : 'radar');
    const [spotlight, setSpotlight] = useState<boolean>(false);

    useEffect(() => {
        setMode(items.length >= 5 ? 'heatmap' : 'radar');
    }, [items.length]);

    const effectiveSpotlight = forceSpotlight || spotlight;

    const axes = useMemo(
        () =>
            specGroups.filter((group) =>
                items.some((item) => {
                    const raw = item.groupScores[group.slug];
                    return typeof raw === 'number' && Number.isFinite(raw);
                }),
            ),
        [specGroups, items],
    );

    const effectiveMode: VizMode = mode === 'radar' && axes.length < 3 ? 'heatmap' : mode;

    const orderedHeatmapItems = useMemo(() => {
        if (baselineId === null) return items;
        const baseline = items.find((item) => item.productId === baselineId);
        if (!baseline) return items;
        return [baseline, ...items.filter((item) => item.productId !== baselineId)];
    }, [items, baselineId]);

    const radarAngles = useMemo(() => {
        if (axes.length === 0) return [];
        const step = (Math.PI * 2) / axes.length;
        return axes.map((_, idx) => -Math.PI / 2 + idx * step);
    }, [axes]);

    const activeSpotlightIds = useMemo(() => {
        const set = new Set<number>();
        if (baselineId !== null) set.add(baselineId);
        if (highlightedId !== null) set.add(highlightedId);
        if (set.size === 0 && items[0]) set.add(items[0].productId);
        return set;
    }, [baselineId, highlightedId, items]);

    const missingAxisItems = useMemo(
        () =>
            items.filter((item) =>
                axes.some((axis) => {
                    const score = item.groupScores[axis.slug];
                    return typeof score !== 'number' || !Number.isFinite(score);
                }),
            ),
        [items, axes],
    );

    const focusedItemId = highlightedId ?? baselineId ?? items[0]?.productId ?? null;
    const focusedItem = items.find((item) => item.productId === focusedItemId) ?? null;

    return (
        <div className="flex h-full flex-col border border-border bg-card text-start">
            <div className="flex flex-col gap-3 border-b border-border p-4">
                <div className="flex flex-wrap items-start justify-between gap-2">
                    <div>
                        <p className="font-mono text-[10px] tracking-[0.14em] text-muted-foreground uppercase">
                            {forceSpotlight ? t.compare.autoHeatmapNote : `${items.length} ${t.compare.slotsCount}`}
                        </p>
                        <h3 className="mt-0.5 text-sm font-semibold text-foreground">
                            {effectiveMode === 'radar' ? t.compare.radarTitle : t.compare.heatmapTitle}
                        </h3>
                    </div>

                    <div className="flex flex-wrap items-center gap-1.5">
                        {effectiveMode === 'radar' && (
                            <button
                                type="button"
                                disabled={forceSpotlight}
                                onClick={() => setSpotlight((prev) => !prev)}
                                aria-pressed={effectiveSpotlight}
                                title={t.compare.spotlightHint}
                                className={cn(
                                    'cursor-pointer rounded-none border px-2 py-1 font-mono text-[10px] uppercase transition-colors disabled:cursor-not-allowed',
                                    effectiveSpotlight
                                        ? 'border-primary bg-primary text-primary-foreground'
                                        : 'border-border bg-background text-muted-foreground hover:text-foreground',
                                )}
                            >
                                {t.compare.spotlightRadar}
                            </button>
                        )}

                        <div className="flex gap-px border border-border bg-border">
                            <button
                                type="button"
                                disabled={axes.length < 3}
                                onClick={() => setMode('radar')}
                                aria-pressed={effectiveMode === 'radar'}
                                className={cn(
                                    'cursor-pointer rounded-none px-2 py-1 font-mono text-[10px] uppercase transition-colors disabled:cursor-not-allowed disabled:opacity-40',
                                    effectiveMode === 'radar'
                                        ? 'bg-foreground text-background'
                                        : 'bg-background text-muted-foreground hover:text-foreground',
                                )}
                            >
                                {t.compare.viewRadar}
                            </button>
                            <button
                                type="button"
                                onClick={() => setMode('heatmap')}
                                aria-pressed={effectiveMode === 'heatmap'}
                                className={cn(
                                    'cursor-pointer rounded-none px-2 py-1 font-mono text-[10px] uppercase transition-colors',
                                    effectiveMode === 'heatmap'
                                        ? 'bg-foreground text-background'
                                        : 'bg-background text-muted-foreground hover:text-foreground',
                                )}
                            >
                                {t.compare.viewHeatmap}
                            </button>
                        </div>
                    </div>
                </div>

                {effectiveMode === 'radar' && (effectiveSpotlight || missingAxisItems.length > 0) && (
                    <div className="flex flex-col gap-1">
                        {effectiveSpotlight && (
                            <p className="border-s-2 border-primary ps-2 font-mono text-[10px] text-muted-foreground">
                                {t.compare.spotlightHint}
                            </p>
                        )}
                        {missingAxisItems.length > 0 && (
                            <p className="font-mono text-[10px] text-muted-foreground">
                                {t.product.groupScores}: {missingAxisItems.length}/{items.length} (—)
                            </p>
                        )}
                    </div>
                )}
            </div>

            <div className="flex flex-1 flex-col justify-between gap-3 p-4">
                {axes.length === 0 ? (
                    <div className="flex min-h-[240px] items-center justify-center border border-dashed border-border p-6 text-center font-mono text-xs text-muted-foreground">
                        {t.product.noScores}
                    </div>
                ) : effectiveMode === 'radar' ? (
                    <div className="flex flex-1 flex-col items-center justify-center gap-2">
                        {axes.length < 3 ? (
                            <p className="py-12 font-mono text-xs text-muted-foreground">{t.compare.radarTooFewAxes}</p>
                        ) : (
                            <svg
                                viewBox="0 0 460 356"
                                className="mx-auto h-auto max-h-[340px] w-full max-w-[460px]"
                                role="img"
                                aria-label={t.compare.radarTitle}
                            >
                                {GRID_LEVELS.map((level) => {
                                    const pts = radarAngles
                                        .map((angle) => {
                                            const p = polarToCartesian(
                                                RADAR_CX,
                                                RADAR_CY,
                                                (RADAR_RADIUS * level) / 100,
                                                angle,
                                            );
                                            return `${p.x.toFixed(1)},${p.y.toFixed(1)}`;
                                        })
                                        .join(' ');
                                    const labelPt = polarToCartesian(
                                        RADAR_CX,
                                        RADAR_CY,
                                        (RADAR_RADIUS * level) / 100,
                                        -Math.PI / 2,
                                    );
                                    return (
                                        <g key={level}>
                                            <polygon
                                                points={pts}
                                                fill="none"
                                                stroke="currentColor"
                                                strokeOpacity={level === 100 ? 0.35 : 0.16}
                                                strokeWidth={level === 100 ? 1 : 0.75}
                                            />
                                            <text
                                                x={labelPt.x + 4}
                                                y={labelPt.y + 3}
                                                direction="ltr"
                                                textAnchor="start"
                                                fontSize={8}
                                                fill="currentColor"
                                                fillOpacity={0.5}
                                                className="font-mono"
                                            >
                                                {level}
                                            </text>
                                        </g>
                                    );
                                })}

                                {axes.map((axis, idx) => {
                                    const angle = radarAngles[idx];
                                    const outer = polarToCartesian(RADAR_CX, RADAR_CY, RADAR_RADIUS, angle);
                                    const labelPos = polarToCartesian(RADAR_CX, RADAR_CY, RADAR_RADIUS + 20, angle);
                                    const cos = Math.cos(angle);
                                    const anchor =
                                        dir === 'rtl'
                                            ? cos > 0.25
                                                ? 'end'
                                                : cos < -0.25
                                                  ? 'start'
                                                  : 'middle'
                                            : cos > 0.25
                                              ? 'start'
                                              : cos < -0.25
                                                ? 'end'
                                                : 'middle';
                                    const focusedScore = focusedItem ? focusedItem.groupScores[axis.slug] : null;
                                    const isFocusedMissing =
                                        focusedItem !== null &&
                                        (typeof focusedScore !== 'number' || !Number.isFinite(focusedScore));

                                    return (
                                        <g key={axis.id}>
                                            <line
                                                x1={RADAR_CX}
                                                y1={RADAR_CY}
                                                x2={outer.x}
                                                y2={outer.y}
                                                stroke="currentColor"
                                                strokeOpacity={isFocusedMissing ? 0.5 : 0.18}
                                                strokeWidth={isFocusedMissing ? 1.1 : 0.75}
                                                strokeDasharray={isFocusedMissing ? '3 3' : undefined}
                                            />
                                            <text
                                                x={labelPos.x}
                                                y={labelPos.y + 3}
                                                textAnchor={anchor}
                                                fontSize={10}
                                                fill="currentColor"
                                                fillOpacity={isFocusedMissing ? 0.5 : 0.85}
                                                className="font-sans font-medium"
                                            >
                                                {shortAxisLabel(axis.name)}
                                                {isFocusedMissing ? ' (—)' : ''}
                                            </text>
                                        </g>
                                    );
                                })}

                                {items.map((item) => {
                                    const color = getSlotColor(item.slotIndex);
                                    const isFocused = effectiveSpotlight
                                        ? activeSpotlightIds.has(item.productId)
                                        : highlightedId === null || highlightedId === item.productId;
                                    const strokeOpacity = effectiveSpotlight
                                        ? activeSpotlightIds.has(item.productId)
                                            ? 1
                                            : 0.1
                                        : highlightedId === null
                                          ? 0.92
                                          : isFocused
                                            ? 1
                                            : 0.16;
                                    const fillOpacity = effectiveSpotlight
                                        ? activeSpotlightIds.has(item.productId)
                                            ? 0.18
                                            : 0.02
                                        : highlightedId === null
                                          ? 0.1
                                          : isFocused
                                            ? 0.22
                                            : 0.02;

                                    const validPoints: { x: number; y: number }[] = [];
                                    for (let i = 0; i < axes.length; i += 1) {
                                        const score = item.groupScores[axes[i].slug];
                                        const clamped =
                                            typeof score === 'number' && Number.isFinite(score)
                                                ? Math.max(0, Math.min(100, score))
                                                : null;
                                        if (clamped !== null) {
                                            validPoints.push(
                                                polarToCartesian(
                                                    RADAR_CX,
                                                    RADAR_CY,
                                                    (RADAR_RADIUS * clamped) / 100,
                                                    radarAngles[i],
                                                ),
                                            );
                                        }
                                    }
                                    if (validPoints.length < 3) return null;

                                    const polygonPoints = validPoints
                                        .map((pt) => `${pt.x.toFixed(1)},${pt.y.toFixed(1)}`)
                                        .join(' ');
                                    const hasMissingAxis = validPoints.length < axes.length;

                                    return (
                                        <g
                                            key={item.productId}
                                            className="cursor-pointer"
                                            onMouseEnter={() => onHover(item.productId)}
                                            onMouseLeave={() => onHover(null)}
                                            onClick={() => onSelect(item.productId)}
                                        >
                                            <motion.polygon
                                                initial={false}
                                                animate={{
                                                    points: polygonPoints,
                                                    strokeOpacity,
                                                    fillOpacity,
                                                }}
                                                transition={{ duration: 0.28, ease: EASE_MECHANICAL }}
                                                fill={color}
                                                stroke={color}
                                                strokeDasharray={hasMissingAxis ? '4 2' : undefined}
                                                strokeWidth={
                                                    highlightedId === item.productId || item.productId === baselineId
                                                        ? 2.25
                                                        : 1.5
                                                }
                                            />
                                            {isFocused &&
                                                validPoints.map((pt, ptIdx) => (
                                                    <rect
                                                        key={`${item.productId}-${ptIdx}`}
                                                        x={pt.x - 2.5}
                                                        y={pt.y - 2.5}
                                                        width={5}
                                                        height={5}
                                                        fill={color}
                                                        fillOpacity={strokeOpacity}
                                                    />
                                                ))}
                                        </g>
                                    );
                                })}
                            </svg>
                        )}
                    </div>
                ) : (
                    <div className="overflow-x-auto border border-border">
                        <table className="w-full border-collapse text-[11px]">
                            <thead>
                                <tr className="border-b border-border bg-muted/60">
                                    <th className="sticky start-0 z-10 min-w-[120px] border-e border-border bg-muted px-2.5 py-2 text-start font-mono text-[10px] font-semibold tracking-wider text-muted-foreground uppercase">
                                        {t.product.groupScores}
                                    </th>
                                    {orderedHeatmapItems.map((item) => {
                                        const isBaseline = item.productId === baselineId;
                                        const isHighlighted = highlightedId === item.productId;
                                        return (
                                            <th
                                                key={item.productId}
                                                className={cn(
                                                    'min-w-[60px] border-e border-border px-1.5 py-2 text-center last:border-e-0',
                                                    isHighlighted && 'bg-foreground/10',
                                                )}
                                            >
                                                <button
                                                    type="button"
                                                    onMouseEnter={() => onHover(item.productId)}
                                                    onMouseLeave={() => onHover(null)}
                                                    onClick={() => onSelect(item.productId)}
                                                    title={`${item.brandName} ${item.name}`}
                                                    className="inline-flex cursor-pointer flex-col items-center gap-1"
                                                >
                                                    <SlotBadge
                                                        index={item.slotIndex}
                                                        size="xs"
                                                        active={isHighlighted}
                                                    />
                                                    {isBaseline && (
                                                        <span className="font-mono text-[8px] font-bold text-primary uppercase">
                                                            {t.compare.baselineBadge}
                                                        </span>
                                                    )}
                                                </button>
                                            </th>
                                        );
                                    })}
                                </tr>
                            </thead>
                            <tbody>
                                {axes.map((group) => (
                                    <tr key={group.id} className="border-b border-border last:border-b-0">
                                        <th className="sticky start-0 z-10 border-e border-border bg-card px-2.5 py-2 text-start text-[11px] font-medium text-foreground">
                                            {group.name}
                                        </th>
                                        {orderedHeatmapItems.map((item) => {
                                            const raw = item.groupScores[group.slug];
                                            const score = typeof raw === 'number' && Number.isFinite(raw) ? raw : null;
                                            const style = heatmapCellStyle(score);
                                            const isDimmed =
                                                highlightedId !== null &&
                                                highlightedId !== item.productId &&
                                                item.productId !== baselineId;
                                            return (
                                                <td
                                                    key={item.productId}
                                                    onMouseEnter={() => onHover(item.productId)}
                                                    onMouseLeave={() => onHover(null)}
                                                    onClick={() => onSelect(item.productId)}
                                                    className={cn(
                                                        'cursor-pointer border-e border-border px-1.5 py-2 text-center font-mono text-[11px] font-semibold tabular-nums transition-opacity last:border-e-0',
                                                        style.bgClass,
                                                        style.textClass,
                                                        isDimmed && 'opacity-35',
                                                    )}
                                                >
                                                    {score !== null ? score.toFixed(0) : '—'}
                                                </td>
                                            );
                                        })}
                                    </tr>
                                ))}
                                <tr className="border-t-2 border-foreground/20 bg-muted/40">
                                    <th className="sticky start-0 z-10 border-e border-border bg-muted px-2.5 py-2 text-start font-mono text-[10px] font-semibold tracking-wider text-foreground uppercase">
                                        {t.compare.barMetricOverall}
                                    </th>
                                    {orderedHeatmapItems.map((item) => {
                                        const score =
                                            typeof item.overallScore === 'number' && Number.isFinite(item.overallScore)
                                                ? item.overallScore
                                                : null;
                                        const style = heatmapCellStyle(score);
                                        const isDimmed =
                                            highlightedId !== null &&
                                            highlightedId !== item.productId &&
                                            item.productId !== baselineId;
                                        return (
                                            <td
                                                key={item.productId}
                                                onMouseEnter={() => onHover(item.productId)}
                                                onMouseLeave={() => onHover(null)}
                                                onClick={() => onSelect(item.productId)}
                                                className={cn(
                                                    'cursor-pointer border-e border-border px-1.5 py-2 text-center font-mono text-[11px] font-bold tabular-nums transition-opacity last:border-e-0',
                                                    style.bgClass,
                                                    style.textClass,
                                                    isDimmed && 'opacity-35',
                                                )}
                                            >
                                                {formatScore(score)}
                                            </td>
                                        );
                                    })}
                                </tr>
                            </tbody>
                        </table>
                    </div>
                )}

                <div className="flex flex-wrap items-center gap-1.5 border-t border-border pt-2.5">
                    {items.map((item) => {
                        const isHighlighted = highlightedId === item.productId;
                        const isBaseline = item.productId === baselineId;
                        const isDimmed =
                            effectiveSpotlight && effectiveMode === 'radar'
                                ? !activeSpotlightIds.has(item.productId)
                                : highlightedId !== null && !isHighlighted && !isBaseline;
                        return (
                            <button
                                key={item.productId}
                                type="button"
                                onMouseEnter={() => onHover(item.productId)}
                                onMouseLeave={() => onHover(null)}
                                onClick={() => onSelect(item.productId)}
                                className={cn(
                                    'inline-flex cursor-pointer items-center gap-1.5 rounded-none border px-1.5 py-1 text-[10px] transition-opacity',
                                    isHighlighted
                                        ? 'border-foreground bg-muted font-semibold text-foreground'
                                        : 'border-border bg-background text-muted-foreground hover:text-foreground',
                                    isDimmed && 'opacity-40',
                                )}
                            >
                                <SlotBadge index={item.slotIndex} size="xs" />
                                <span className="max-w-[100px] truncate">{item.name}</span>
                                {isBaseline && (
                                    <span className="font-mono text-[8px] font-bold text-primary uppercase">
                                        {t.compare.baselineBadge}
                                    </span>
                                )}
                            </button>
                        );
                    })}
                </div>
            </div>
        </div>
    );
}

import { motion } from 'motion/react';
import { useMemo, useState } from 'react';
import { getSlotColor, getSlotSwatch, SlotBadge } from '@/components/charts/palette';
import { EASE_MECHANICAL } from '@/components/motion/motion-section';
import { formatMinorAmount, formatScore } from '@/lib/currency';
import { CURRENCY_META, getMessages, LOCALE_META } from '@/lib/i18n';
import type { Currency, Locale, SpecGroupRow } from '@/types/picapare';

export interface ChartScatterItem {
    productId: number;
    slotIndex: number;
    name: string;
    brandName: string;
    overallScore: number | null;
    groupScores: Record<string, number | null>;
    priceMinor: number | null;
    effectiveSpecs: Record<string, unknown>;
}

export interface TradeOffScatterPlotProps {
    items: ChartScatterItem[];
    specGroups: SpecGroupRow[];
    currency: Currency;
    locale: Locale;
    baselineId: number | null;
    highlightedId: number | null;
    onHover: (productId: number | null) => void;
    onSelect: (productId: number) => void;
}

interface AxisOption {
    key: string;
    label: string;
    unit: string | null;
    kind: 'price' | 'score' | 'group' | 'spec';
    lowerBetter: boolean;
    getValue: (item: ChartScatterItem) => number | null;
    formatValue: (value: number) => string;
}

const PLOT_W = 680;
const PLOT_H = 320;
const PAD_START = 74;
const PAD_END = 28;
const PAD_TOP = 24;
const PAD_BOTTOM = 44;

function formatCompactAxisPrice(amountMinor: number, currency: Currency, locale: Locale): string {
    const decimals = CURRENCY_META[currency]?.decimals ?? 2;
    const major = decimals === 0 ? amountMinor : amountMinor / 10 ** decimals;
    const intlLocale = LOCALE_META[locale]?.intl ?? 'en-US';
    return new Intl.NumberFormat(intlLocale, {
        notation: 'compact',
        maximumFractionDigits: decimals === 0 ? 1 : 2,
    }).format(major);
}

function formatAxisNumber(value: number, unit: string | null, locale: Locale): string {
    const intlLocale = LOCALE_META[locale]?.intl ?? 'en-US';
    const num = new Intl.NumberFormat(intlLocale, {
        maximumFractionDigits: Math.abs(value) >= 100 ? 0 : 1,
    }).format(value);
    return unit ? `${num} ${unit}` : num;
}

export function TradeOffScatterPlot({
    items,
    specGroups,
    currency,
    locale,
    baselineId,
    highlightedId,
    onHover,
    onSelect,
}: TradeOffScatterPlotProps) {
    const t = getMessages(locale);
    const [xKey, setXKey] = useState<string>('__price__');
    const [yKey, setYKey] = useState<string>('__score__');

    const axisOptions = useMemo<AxisOption[]>(() => {
        const list: AxisOption[] = [
            {
                key: '__price__',
                label: `${t.compare.axisPrice} (${currency})`,
                unit: null,
                kind: 'price',
                lowerBetter: true,
                getValue: (item) =>
                    typeof item.priceMinor === 'number' && Number.isFinite(item.priceMinor) && item.priceMinor > 0
                        ? item.priceMinor
                        : null,
                formatValue: (value) => formatMinorAmount(Math.round(value), currency, locale),
            },
            {
                key: '__score__',
                label: t.compare.axisScore,
                unit: null,
                kind: 'score',
                lowerBetter: false,
                getValue: (item) =>
                    typeof item.overallScore === 'number' && Number.isFinite(item.overallScore)
                        ? item.overallScore
                        : null,
                formatValue: (value) => formatScore(value),
            },
        ];

        for (const group of specGroups) {
            const hasAny = items.some((item) => {
                const raw = item.groupScores[group.slug];
                return typeof raw === 'number' && Number.isFinite(raw);
            });
            if (hasAny) {
                list.push({
                    key: `__group__:${group.slug}`,
                    label: `${group.name} (${t.common.score})`,
                    unit: null,
                    kind: 'group',
                    lowerBetter: false,
                    getValue: (item) => {
                        const raw = item.groupScores[group.slug];
                        return typeof raw === 'number' && Number.isFinite(raw) ? raw : null;
                    },
                    formatValue: (value) => formatScore(value),
                });
            }
        }

        for (const group of specGroups) {
            for (const def of group.definitions) {
                const isNumeric = def.dataType === 'number' || def.dataType === 'integer';
                if (!def.isChartable || !isNumeric) continue;
                const hasAny = items.some((item) => {
                    const raw = item.effectiveSpecs[def.key];
                    return typeof raw === 'number' && Number.isFinite(raw);
                });
                if (!hasAny) continue;

                list.push({
                    key: `spec:${def.key}`,
                    label: def.unit ? `${def.label} (${def.unit})` : def.label,
                    unit: def.unit,
                    kind: 'spec',
                    lowerBetter: def.polarity === 'lower_better',
                    getValue: (item) => {
                        const raw = item.effectiveSpecs[def.key];
                        return typeof raw === 'number' && Number.isFinite(raw) ? raw : null;
                    },
                    formatValue: (value) => formatAxisNumber(value, def.unit, locale),
                });
            }
        }

        return list;
    }, [specGroups, items, currency, locale, t.compare.axisPrice, t.compare.axisScore, t.common.score]);

    const xAxis = axisOptions.find((opt) => opt.key === xKey) ?? axisOptions[0];
    const yAxis = axisOptions.find((opt) => opt.key === yKey) ?? axisOptions[1] ?? axisOptions[0];

    const points = useMemo(() => {
        return items
            .map((item) => {
                const xv = xAxis.getValue(item);
                const yv = yAxis.getValue(item);
                if (xv === null || yv === null) return null;
                return { item, x: xv, y: yv };
            })
            .filter((entry): entry is { item: ChartScatterItem; x: number; y: number } => entry !== null);
    }, [items, xAxis, yAxis]);

    const bounds = useMemo(() => {
        if (points.length === 0) return null;
        let minX = Math.min(...points.map((p) => p.x));
        let maxX = Math.max(...points.map((p) => p.x));
        let minY = Math.min(...points.map((p) => p.y));
        let maxY = Math.max(...points.map((p) => p.y));

        const spanX = maxX - minX;
        const spanY = maxY - minY;
        const padX = spanX === 0 ? Math.max(Math.abs(minX) * 0.1, 1) : spanX * 0.12;
        const padY = spanY === 0 ? Math.max(Math.abs(minY) * 0.1, 5) : spanY * 0.14;

        minX = xAxis.kind === 'score' || xAxis.kind === 'group' ? Math.max(0, minX - padX) : Math.max(0, minX - padX);
        maxX = xAxis.kind === 'score' || xAxis.kind === 'group' ? Math.min(100, maxX + padX) : maxX + padX;
        minY = yAxis.kind === 'score' || yAxis.kind === 'group' ? Math.max(0, minY - padY) : minY - padY;
        maxY = yAxis.kind === 'score' || yAxis.kind === 'group' ? Math.min(100, maxY + padY) : maxY + padY;

        if (maxX <= minX) maxX = minX + 1;
        if (maxY <= minY) maxY = minY + 1;

        return { minX, maxX, minY, maxY };
    }, [points, xAxis.kind, yAxis.kind]);

    const innerW = PLOT_W - PAD_START - PAD_END;
    const innerH = PLOT_H - PAD_TOP - PAD_BOTTOM;

    const scaleX = (value: number) => {
        if (!bounds) return PAD_START;
        return PAD_START + ((value - bounds.minX) / (bounds.maxX - bounds.minX)) * innerW;
    };
    const scaleY = (value: number) => {
        if (!bounds) return PAD_TOP + innerH;
        return PAD_TOP + innerH - ((value - bounds.minY) / (bounds.maxY - bounds.minY)) * innerH;
    };

    const focusedPoint =
        points.find((p) => p.item.productId === highlightedId) ??
        points.find((p) => p.item.productId === baselineId) ??
        points[0] ??
        null;

    const isDefaultValueZone = xAxis.kind === 'price' && (yAxis.kind === 'score' || yAxis.kind === 'group');
    const ticks = [0, 0.25, 0.5, 0.75, 1];

    const formatTick = (axis: AxisOption, val: number): string => {
        if (axis.kind === 'price') return formatCompactAxisPrice(val, currency, locale);
        if (axis.kind === 'score' || axis.kind === 'group') return Math.round(val).toString();
        return formatAxisNumber(val, null, locale);
    };

    return (
        <div className="flex flex-col border border-border bg-card text-start">
            <div className="flex flex-col gap-3 border-b border-border p-4 lg:flex-row lg:items-end lg:justify-between">
                <div>
                    <p className="font-mono text-[10px] tracking-[0.14em] text-muted-foreground uppercase">
                        {xAxis.label} × {yAxis.label}
                    </p>
                    <h3 className="mt-0.5 text-sm font-semibold text-foreground">{t.compare.scatterTitle}</h3>
                </div>

                <div className="grid grid-cols-1 gap-2 sm:grid-cols-2">
                    <label className="flex items-center gap-2 text-xs">
                        <span className="shrink-0 font-mono text-[10px] text-muted-foreground uppercase">
                            {t.compare.axisX}
                        </span>
                        <select
                            value={xAxis.key}
                            onChange={(event) => setXKey(event.target.value)}
                            className="h-8 min-w-[160px] cursor-pointer rounded-none border border-input bg-background px-2 font-mono text-[11px] text-foreground focus-visible:border-primary focus-visible:outline-none"
                        >
                            {axisOptions.map((opt) => (
                                <option key={opt.key} value={opt.key}>
                                    {opt.label}
                                </option>
                            ))}
                        </select>
                    </label>
                    <label className="flex items-center gap-2 text-xs">
                        <span className="shrink-0 font-mono text-[10px] text-muted-foreground uppercase">
                            {t.compare.axisY}
                        </span>
                        <select
                            value={yAxis.key}
                            onChange={(event) => setYKey(event.target.value)}
                            className="h-8 min-w-[160px] cursor-pointer rounded-none border border-input bg-background px-2 font-mono text-[11px] text-foreground focus-visible:border-primary focus-visible:outline-none"
                        >
                            {axisOptions.map((opt) => (
                                <option key={opt.key} value={opt.key}>
                                    {opt.label}
                                </option>
                            ))}
                        </select>
                    </label>
                </div>
            </div>

            <div className="p-4">
                {points.length < 2 || !bounds ? (
                    <div className="flex min-h-[220px] items-center justify-center border border-dashed border-border p-6 text-center font-mono text-xs text-muted-foreground">
                        {t.compare.scatterTooFewPoints}
                    </div>
                ) : (
                    <div className="flex flex-col gap-3">
                        <div className="w-full overflow-x-auto">
                            <svg
                                viewBox={`0 0 ${PLOT_W} ${PLOT_H}`}
                                className="h-auto min-w-[520px] w-full"
                                role="img"
                                aria-label={t.compare.scatterTitle}
                            >
                                {isDefaultValueZone && (
                                    <g>
                                        <rect
                                            x={PAD_START}
                                            y={PAD_TOP}
                                            width={innerW / 2}
                                            height={innerH / 2}
                                            fill="#007A59"
                                            fillOpacity={0.07}
                                        />
                                        <text
                                            x={PAD_START + 8}
                                            y={PAD_TOP + 15}
                                            fontSize={9}
                                            fill="#007A59"
                                            className="font-mono font-semibold"
                                        >
                                            {t.compare.valueZone}
                                        </text>
                                    </g>
                                )}

                                {ticks.map((fraction) => {
                                    const xv = bounds.minX + fraction * (bounds.maxX - bounds.minX);
                                    const yv = bounds.minY + fraction * (bounds.maxY - bounds.minY);
                                    const px = scaleX(xv);
                                    const py = scaleY(yv);

                                    return (
                                        <g key={fraction}>
                                            <line
                                                x1={px}
                                                y1={PAD_TOP}
                                                x2={px}
                                                y2={PAD_TOP + innerH}
                                                stroke="currentColor"
                                                strokeOpacity={fraction === 0 ? 0.3 : 0.1}
                                                strokeDasharray={fraction === 0 ? undefined : '3 3'}
                                            />
                                            <line
                                                x1={PAD_START}
                                                y1={py}
                                                x2={PAD_START + innerW}
                                                y2={py}
                                                stroke="currentColor"
                                                strokeOpacity={fraction === 0 ? 0.3 : 0.1}
                                                strokeDasharray={fraction === 0 ? undefined : '3 3'}
                                            />
                                            <text
                                                x={px}
                                                y={PAD_TOP + innerH + 18}
                                                direction="ltr"
                                                textAnchor="middle"
                                                fontSize={9}
                                                fill="currentColor"
                                                fillOpacity={0.65}
                                                className="font-mono"
                                            >
                                                {formatTick(xAxis, xv)}
                                            </text>
                                            <text
                                                x={PAD_START - 8}
                                                y={py + 3}
                                                direction="ltr"
                                                textAnchor="end"
                                                fontSize={9}
                                                fill="currentColor"
                                                fillOpacity={0.65}
                                                className="font-mono"
                                            >
                                                {formatTick(yAxis, yv)}
                                            </text>
                                        </g>
                                    );
                                })}

                                <line
                                    x1={PAD_START}
                                    y1={PAD_TOP}
                                    x2={PAD_START}
                                    y2={PAD_TOP + innerH}
                                    stroke="currentColor"
                                    strokeOpacity={0.45}
                                    strokeWidth={1}
                                />
                                <line
                                    x1={PAD_START}
                                    y1={PAD_TOP + innerH}
                                    x2={PAD_START + innerW}
                                    y2={PAD_TOP + innerH}
                                    stroke="currentColor"
                                    strokeOpacity={0.45}
                                    strokeWidth={1}
                                />

                                <text
                                    x={PAD_START + innerW / 2}
                                    y={PLOT_H - 6}
                                    textAnchor="middle"
                                    fontSize={10}
                                    fill="currentColor"
                                    fillOpacity={0.7}
                                    className="font-mono"
                                >
                                    {xAxis.label}
                                </text>

                                {focusedPoint && (
                                    <g aria-hidden="true">
                                        <line
                                            x1={scaleX(focusedPoint.x)}
                                            y1={PAD_TOP}
                                            x2={scaleX(focusedPoint.x)}
                                            y2={PAD_TOP + innerH}
                                            stroke={getSlotColor(focusedPoint.item.slotIndex)}
                                            strokeOpacity={0.35}
                                            strokeDasharray="2 2"
                                        />
                                        <line
                                            x1={PAD_START}
                                            y1={scaleY(focusedPoint.y)}
                                            x2={PAD_START + innerW}
                                            y2={scaleY(focusedPoint.y)}
                                            stroke={getSlotColor(focusedPoint.item.slotIndex)}
                                            strokeOpacity={0.35}
                                            strokeDasharray="2 2"
                                        />
                                    </g>
                                )}

                                {points.map(({ item, x, y }) => {
                                    const cx = scaleX(x);
                                    const cy = scaleY(y);
                                    const swatch = getSlotSwatch(item.slotIndex);
                                    const isBaseline = item.productId === baselineId;
                                    const isHighlighted = highlightedId === item.productId;
                                    const isDimmed = highlightedId !== null && !isHighlighted && !isBaseline;
                                    const boxSize = isHighlighted ? 26 : 22;

                                    return (
                                        <motion.g
                                            key={item.productId}
                                            initial={false}
                                            animate={{
                                                x: cx,
                                                y: cy,
                                                opacity: isDimmed ? 0.25 : 1,
                                            }}
                                            transition={{ duration: 0.3, ease: EASE_MECHANICAL }}
                                            className="cursor-pointer"
                                            onMouseEnter={() => onHover(item.productId)}
                                            onMouseLeave={() => onHover(null)}
                                            onClick={() => onSelect(item.productId)}
                                        >
                                            {isBaseline && (
                                                <rect
                                                    x={-boxSize / 2 - 3}
                                                    y={-boxSize / 2 - 3}
                                                    width={boxSize + 6}
                                                    height={boxSize + 6}
                                                    fill="none"
                                                    stroke="currentColor"
                                                    strokeWidth={1.25}
                                                />
                                            )}
                                            <rect
                                                x={-boxSize / 2}
                                                y={-boxSize / 2}
                                                width={boxSize}
                                                height={boxSize}
                                                fill={swatch.color}
                                                stroke={isHighlighted ? 'currentColor' : swatch.color}
                                                strokeWidth={isHighlighted ? 1.5 : 0.75}
                                            />
                                            <text
                                                x={0}
                                                y={3.5}
                                                direction="ltr"
                                                textAnchor="middle"
                                                fontSize={9}
                                                fill={swatch.textColor}
                                                className="font-mono font-bold select-none"
                                            >
                                                {item.slotIndex + 1}
                                            </text>
                                        </motion.g>
                                    );
                                })}
                            </svg>
                        </div>

                        {focusedPoint && (
                            <div className="flex flex-wrap items-center justify-between gap-3 border border-border bg-muted/40 px-3 py-2 text-xs">
                                <div className="flex min-w-0 items-center gap-2">
                                    <SlotBadge index={focusedPoint.item.slotIndex} size="sm" />
                                    <div className="min-w-0">
                                        <span className="truncate font-semibold text-foreground">
                                            {focusedPoint.item.brandName} {focusedPoint.item.name}
                                        </span>
                                        {focusedPoint.item.productId === baselineId && (
                                            <span className="ms-2 border border-primary/50 bg-primary/10 px-1 py-px font-mono text-[9px] font-semibold text-primary uppercase">
                                                {t.compare.baselineBadge}
                                            </span>
                                        )}
                                    </div>
                                </div>
                                <div className="flex flex-wrap items-center gap-4 font-mono text-[11px] tabular-nums">
                                    <span className="text-muted-foreground">
                                        {t.compare.axisX}:{' '}
                                        <strong className="text-foreground">{xAxis.formatValue(focusedPoint.x)}</strong>
                                    </span>
                                    <span className="text-muted-foreground">
                                        {t.compare.axisY}:{' '}
                                        <strong className="text-foreground">{yAxis.formatValue(focusedPoint.y)}</strong>
                                    </span>
                                </div>
                            </div>
                        )}
                    </div>
                )}
            </div>
        </div>
    );
}

import { useMemo, useState } from 'react';
import { formatScore, resolveVariantPrice } from '@/lib/currency';
import { getMessages } from '@/lib/i18n';
import { cn } from '@/lib/utils';
import type {
    ComputedScores,
    Currency,
    ExchangeRateMap,
    Locale,
    ProductSummary,
    ScoringPreset,
    SpecGroupRow,
    VariantDetail,
} from '@/types/picapare';

export interface ScoreBreakdownProps {
    locale: Locale;
    activeScores: ComputedScores;
    specGroups: SpecGroupRow[];
    scoringPresets: ScoringPreset[];
    activeVariant: VariantDetail | null;
    rivals: ProductSummary[];
    dataCompleteness: number;
    currency: Currency;
    exchangeRates: ExchangeRateMap;
}

const VALUE_PRESET_SLUG = '__value__';

function computeWeightedScore(
    groupScores: Record<string, number | null>,
    weights: Record<string, number>,
): number | null {
    let weightedSum = 0;
    let weightSum = 0;

    for (const [groupSlug, weight] of Object.entries(weights)) {
        if (!Number.isFinite(weight) || weight <= 0) continue;
        const score = groupScores[groupSlug];
        if (typeof score === 'number' && Number.isFinite(score)) {
            weightedSum += score * weight;
            weightSum += weight;
        }
    }

    if (weightSum <= 0) return null;
    return Math.max(0, Math.min(100, Math.round((weightedSum / weightSum) * 100) / 100));
}

function computeMedian(values: number[]): number | null {
    const valid = values.filter((n) => Number.isFinite(n) && n > 0).sort((a, b) => a - b);
    if (valid.length === 0) return null;
    const mid = Math.floor(valid.length / 2);
    return valid.length % 2 === 0 ? (valid[mid - 1] + valid[mid]) / 2 : valid[mid];
}

export function ScoreBreakdown({
    locale,
    activeScores,
    specGroups,
    scoringPresets,
    activeVariant,
    rivals,
    dataCompleteness,
    currency,
    exchangeRates,
}: ScoreBreakdownProps) {
    const t = getMessages(locale);
    const groupScores = useMemo(() => activeScores.groups ?? {}, [activeScores.groups]);

    const presets = useMemo<ScoringPreset[]>(() => {
        const list = Array.isArray(scoringPresets) ? scoringPresets.filter((p) => p && p.slug && p.weights) : [];
        if (list.some((p) => p.slug === 'balanced')) {
            return list;
        }
        const fallbackWeights: Record<string, number> = {};
        for (const group of specGroups) {
            if (group.scoreWeight > 0) {
                fallbackWeights[group.slug] = group.scoreWeight;
            }
        }
        return [
            {
                slug: 'balanced',
                label: t.product.presetBalanced,
                weights: fallbackWeights,
            },
            ...list,
        ];
    }, [scoringPresets, specGroups, t.product.presetBalanced]);

    const [selectedSlug, setSelectedSlug] = useState<string>(presets[0]?.slug ?? 'balanced');

    const effectiveSlug =
        selectedSlug === VALUE_PRESET_SLUG || presets.some((p) => p.slug === selectedSlug)
            ? selectedSlug
            : (presets[0]?.slug ?? VALUE_PRESET_SLUG);

    const balancedPreset = presets.find((p) => p.slug === 'balanced') ?? presets[0];

    const balancedScore = useMemo(() => {
        if (balancedPreset) {
            const computed = computeWeightedScore(groupScores, balancedPreset.weights);
            if (computed !== null) return computed;
        }
        return typeof activeScores.overall === 'number' && Number.isFinite(activeScores.overall)
            ? activeScores.overall
            : null;
    }, [balancedPreset, groupScores, activeScores.overall]);

    const valueMetrics = useMemo(() => {
        const activePrice = resolveVariantPrice(activeVariant, currency, exchangeRates);
        if (!activePrice || activePrice.amountMinor <= 0 || balancedScore === null) {
            return { score: null as number | null, ratio: null as number | null };
        }

        const peerPrices: number[] = [activePrice.amountMinor];
        for (const rival of rivals) {
            const resolved = resolveVariantPrice(rival.defaultVariant, currency, exchangeRates);
            if (resolved && resolved.amountMinor > 0) {
                peerPrices.push(resolved.amountMinor);
            }
        }

        const median = computeMedian(peerPrices);
        if (!median || median <= 0) {
            return { score: balancedScore, ratio: 1 };
        }

        const ratio = activePrice.amountMinor / median;
        const priceFactor = 0.5 + 0.5 * Math.log2(1 + ratio);
        if (!Number.isFinite(priceFactor) || priceFactor <= 0) {
            return { score: balancedScore, ratio };
        }

        const adjusted = Math.max(0, Math.min(100, Math.round((balancedScore / priceFactor) * 100) / 100));
        return { score: adjusted, ratio };
    }, [activeVariant, currency, exchangeRates, balancedScore, rivals]);

    const activePreset = effectiveSlug === VALUE_PRESET_SLUG ? null : presets.find((p) => p.slug === effectiveSlug);

    const displayedScore = useMemo(() => {
        if (effectiveSlug === VALUE_PRESET_SLUG) {
            return valueMetrics.score;
        }
        if (activePreset) {
            const weighted = computeWeightedScore(groupScores, activePreset.weights);
            if (weighted !== null) return weighted;
        }
        return typeof activeScores.overall === 'number' && Number.isFinite(activeScores.overall)
            ? activeScores.overall
            : null;
    }, [effectiveSlug, valueMetrics.score, activePreset, groupScores, activeScores.overall]);

    const displayedWeights =
        effectiveSlug === VALUE_PRESET_SLUG ? (balancedPreset?.weights ?? {}) : (activePreset?.weights ?? {});

    const completeness = Math.max(
        0,
        Math.min(
            100,
            typeof activeScores.data_completeness === 'number' && Number.isFinite(activeScores.data_completeness)
                ? activeScores.data_completeness
                : dataCompleteness,
        ),
    );

    const hasMetricCounts =
        typeof activeScores.available_metrics === 'number' && typeof activeScores.total_metrics === 'number';

    const activePresetLabel =
        effectiveSlug === VALUE_PRESET_SLUG
            ? t.product.presetValue
            : activePreset?.slug === 'balanced'
              ? t.product.presetBalanced
              : (activePreset?.label ?? t.product.presetBalanced);

    return (
        <div className="border border-border bg-card text-start">
            <div className="flex flex-col gap-3 border-b border-border p-4 sm:flex-row sm:items-end sm:justify-between sm:p-5">
                <div>
                    <h2 className="text-xl font-semibold tracking-tight text-foreground">{t.product.scoresTitle}</h2>
                    <p className="mt-1 text-xs text-muted-foreground">{t.product.scoresSubtitle}</p>
                </div>

                <div className="flex flex-wrap gap-px border border-border bg-border">
                    {presets.map((preset) => {
                        const isActive = effectiveSlug === preset.slug;
                        const label = preset.slug === 'balanced' ? t.product.presetBalanced : preset.label;
                        return (
                            <button
                                key={preset.slug}
                                type="button"
                                onClick={() => setSelectedSlug(preset.slug)}
                                aria-pressed={isActive}
                                className={cn(
                                    'cursor-pointer px-3 py-1.5 font-mono text-[11px] font-medium uppercase transition-colors',
                                    isActive
                                        ? 'bg-primary text-primary-foreground'
                                        : 'bg-background text-muted-foreground hover:text-foreground',
                                )}
                            >
                                {label}
                            </button>
                        );
                    })}
                    <button
                        type="button"
                        onClick={() => setSelectedSlug(VALUE_PRESET_SLUG)}
                        aria-pressed={effectiveSlug === VALUE_PRESET_SLUG}
                        className={cn(
                            'cursor-pointer px-3 py-1.5 font-mono text-[11px] font-medium uppercase transition-colors',
                            effectiveSlug === VALUE_PRESET_SLUG
                                ? 'bg-primary text-primary-foreground'
                                : 'bg-background text-muted-foreground hover:text-foreground',
                        )}
                    >
                        {t.product.presetValue}
                    </button>
                </div>
            </div>

            <div className="grid grid-cols-1 gap-px bg-border lg:grid-cols-12">
                <div className="flex flex-col justify-between gap-5 bg-card p-5 lg:col-span-4">
                    <div>
                        <span className="font-mono text-[10px] tracking-[0.14em] text-muted-foreground uppercase">
                            {t.product.overallScore} // {activePresetLabel}
                        </span>
                        <div className="mt-2 flex items-baseline gap-2">
                            <span className="font-mono text-5xl font-semibold text-primary tabular-nums">
                                {formatScore(displayedScore)}
                            </span>
                            <span className="font-mono text-xs text-muted-foreground">/ 100</span>
                        </div>

                        {effectiveSlug === VALUE_PRESET_SLUG && (
                            <div className="mt-3 border-s-2 border-primary ps-3 text-[11px] text-muted-foreground">
                                <p>{t.product.valueFormulaNote}</p>
                                {valueMetrics.ratio !== null && (
                                    <p className="mt-1 font-mono text-[10px] text-foreground tabular-nums">
                                        {t.product.valueReference}: {(valueMetrics.ratio * 100).toFixed(0)}% ({currency}
                                        )
                                    </p>
                                )}
                            </div>
                        )}
                    </div>

                    <div className="flex flex-col gap-1.5 border-t border-border pt-4">
                        <div className="flex items-center justify-between font-mono text-[11px]">
                            <span className="text-muted-foreground uppercase">{t.common.completeness}</span>
                            <span className="font-semibold text-foreground tabular-nums">
                                {Math.round(completeness)}%
                            </span>
                        </div>
                        <div className="h-1.5 w-full bg-muted">
                            <div className="h-full bg-foreground" style={{ width: `${completeness}%` }} />
                        </div>
                        {hasMetricCounts && (
                            <span className="font-mono text-[10px] text-muted-foreground tabular-nums">
                                {activeScores.available_metrics} / {activeScores.total_metrics}{' '}
                                {t.product.metricsAvailable}
                            </span>
                        )}
                    </div>
                </div>

                <div className="flex flex-col gap-4 bg-card p-5 lg:col-span-8">
                    <div className="flex items-center justify-between border-b border-border pb-2">
                        <span className="font-mono text-[10px] tracking-[0.14em] text-muted-foreground uppercase">
                            {t.product.groupScores}
                        </span>
                        <span className="font-mono text-[10px] text-muted-foreground">0–100</span>
                    </div>

                    {specGroups.length === 0 ? (
                        <p className="py-6 font-mono text-xs text-muted-foreground">{t.product.noScores}</p>
                    ) : (
                        <div className="flex flex-col gap-3.5">
                            {specGroups.map((group) => {
                                const rawScore = groupScores[group.slug];
                                const score =
                                    typeof rawScore === 'number' && Number.isFinite(rawScore) ? rawScore : null;
                                const weight = displayedWeights[group.slug] ?? group.scoreWeight;

                                return (
                                    <div key={group.id} className="flex flex-col gap-1.5">
                                        <div className="flex items-center justify-between gap-2 text-xs">
                                            <div className="flex min-w-0 items-center gap-2">
                                                <span className="truncate font-medium text-foreground">
                                                    {group.name}
                                                </span>
                                                <span className="shrink-0 border border-border bg-muted px-1.5 py-0.5 font-mono text-[9px] text-muted-foreground tabular-nums">
                                                    {t.product.weightLabel}:{weight.toFixed(1)}
                                                </span>
                                            </div>
                                            <span className="shrink-0 font-mono text-xs font-semibold text-foreground tabular-nums">
                                                {score !== null ? formatScore(score) : '—'}
                                            </span>
                                        </div>
                                        <div className="h-2 w-full bg-muted">
                                            {score !== null && (
                                                <div
                                                    className="h-full bg-primary transition-[width] duration-300"
                                                    style={{ width: `${Math.max(0, Math.min(100, score))}%` }}
                                                />
                                            )}
                                        </div>
                                    </div>
                                );
                            })}
                        </div>
                    )}
                </div>
            </div>
        </div>
    );
}

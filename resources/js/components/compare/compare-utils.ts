import type { DeltaSentiment } from '@/components/charts/SpecSparkbar';
import { formatMinorAmount, formatScore, resolveVariantPrice, type ComputedVariantPrice } from '@/lib/currency';
import { CURRENCY_META, LOCALE_META } from '@/lib/i18n';
import type {
    CompareSlot,
    Currency,
    ExchangeRateMap,
    Locale,
    ScoringPreset,
    SpecDefinitionRow,
    SpecGroupRow,
} from '@/types/picapare';

export const VALUE_PRESET_SLUG = '__value__';

export interface ComputedSlotMetrics {
    slot: CompareSlot;
    slotIndex: number;
    groupScores: Record<string, number | null>;
    balancedScore: number | null;
    displayScore: number | null;
    valueRatio: number | null;
    priceInfo: ComputedVariantPrice | null;
    priceMinor: number | null;
    priceFormatted: string;
    completeness: number;
}

export interface RowSlotDatum {
    formatted: string;
    numeric: number | null;
    rankScore: number | null;
    isOverridden: boolean;
    provenance: string | null;
    deltaText: string | null;
    deltaSentiment: DeltaSentiment;
}

export interface RowAnalysis {
    hasDifference: boolean;
    winnerIds: Set<number>;
    minValue: number | null;
    maxValue: number | null;
    perSlot: Record<number, RowSlotDatum>;
}

export function normalizePresets(
    scoringPresets: ScoringPreset[],
    specGroups: SpecGroupRow[],
    balancedLabel: string,
): ScoringPreset[] {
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
            label: balancedLabel,
            weights: fallbackWeights,
        },
        ...list,
    ];
}

export function computeWeightedScore(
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

export function computeMedian(values: number[]): number | null {
    const valid = values.filter((n) => Number.isFinite(n) && n > 0).sort((a, b) => a - b);
    if (valid.length === 0) return null;
    const mid = Math.floor(valid.length / 2);
    return valid.length % 2 === 0 ? (valid[mid - 1] + valid[mid]) / 2 : valid[mid];
}

export function computeSlotMetrics(
    slots: CompareSlot[],
    activePresetSlug: string,
    presets: ScoringPreset[],
    currency: Currency,
    rates: ExchangeRateMap,
    locale: Locale,
): ComputedSlotMetrics[] {
    const balancedPreset = presets.find((p) => p.slug === 'balanced') ?? presets[0];
    const activePreset =
        activePresetSlug === VALUE_PRESET_SLUG ? null : presets.find((p) => p.slug === activePresetSlug);

    const interim = slots.map((slot, slotIndex) => {
        const groupScores = (slot.computedScores?.groups ?? {}) as Record<string, number | null>;
        const priceInfo = resolveVariantPrice(slot.activeVariant, currency, rates);
        const priceMinor = priceInfo && priceInfo.amountMinor > 0 ? priceInfo.amountMinor : null;
        const priceFormatted =
            priceInfo && priceInfo.amountMinor > 0
                ? formatMinorAmount(priceInfo.amountMinor, priceInfo.currency, locale)
                : '—';

        const balancedComputed = balancedPreset ? computeWeightedScore(groupScores, balancedPreset.weights) : null;
        const balancedScore =
            balancedComputed ??
            (typeof slot.overallScore === 'number' && Number.isFinite(slot.overallScore)
                ? slot.overallScore
                : typeof slot.computedScores?.overall === 'number' && Number.isFinite(slot.computedScores.overall)
                  ? slot.computedScores.overall
                  : null);

        const rawCompleteness =
            typeof slot.computedScores?.data_completeness === 'number' &&
            Number.isFinite(slot.computedScores.data_completeness)
                ? slot.computedScores.data_completeness
                : slot.dataCompleteness;
        const completeness = Math.max(0, Math.min(100, rawCompleteness));

        return {
            slot,
            slotIndex,
            groupScores,
            balancedScore,
            priceInfo,
            priceMinor,
            priceFormatted,
            completeness,
        };
    });

    const medianPrice = computeMedian(
        interim.map((entry) => entry.priceMinor).filter((n): n is number => n !== null && n > 0),
    );

    return interim.map((entry) => {
        let displayScore = entry.balancedScore;
        let valueRatio: number | null = null;

        if (activePresetSlug === VALUE_PRESET_SLUG) {
            if (entry.priceMinor !== null && medianPrice !== null && medianPrice > 0 && entry.balancedScore !== null) {
                valueRatio = entry.priceMinor / medianPrice;
                const priceFactor = 0.5 + 0.5 * Math.log2(1 + valueRatio);
                displayScore =
                    Number.isFinite(priceFactor) && priceFactor > 0
                        ? Math.max(0, Math.min(100, Math.round((entry.balancedScore / priceFactor) * 100) / 100))
                        : entry.balancedScore;
            } else {
                displayScore = null;
            }
        } else if (activePreset) {
            const weighted = computeWeightedScore(entry.groupScores, activePreset.weights);
            displayScore =
                weighted !== null
                    ? weighted
                    : activePreset.slug === 'balanced' && Object.keys(activePreset.weights).length === 0
                      ? entry.balancedScore
                      : null;
        }

        return {
            slot: entry.slot,
            slotIndex: entry.slotIndex,
            groupScores: entry.groupScores,
            balancedScore: entry.balancedScore,
            displayScore,
            valueRatio,
            priceInfo: entry.priceInfo,
            priceMinor: entry.priceMinor,
            priceFormatted: entry.priceFormatted,
            completeness: entry.completeness,
        };
    });
}

export function formatSpecCellValue(
    def: SpecDefinitionRow,
    rawValue: unknown,
    yesLabel: string,
    noLabel: string,
    locale: Locale,
): string {
    if (rawValue === null || rawValue === undefined || rawValue === '') return '—';

    if (def.dataType === 'boolean' || typeof rawValue === 'boolean') {
        return rawValue === true ? yesLabel : rawValue === false ? noLabel : '—';
    }

    if (Array.isArray(rawValue)) {
        const cleaned = rawValue
            .filter((entry) => entry !== null && entry !== undefined && String(entry).trim().length > 0)
            .map(String);
        return cleaned.length > 0 ? cleaned.join(', ') : '—';
    }

    if (typeof rawValue === 'number') {
        if (!Number.isFinite(rawValue)) return '—';
        const intlLocale = LOCALE_META[locale]?.intl ?? 'en-US';
        const formatted = new Intl.NumberFormat(intlLocale, {
            maximumFractionDigits: def.dataType === 'integer' ? 0 : 2,
        }).format(def.dataType === 'integer' ? Math.round(rawValue) : rawValue);
        return def.unit ? `${formatted} ${def.unit}` : formatted;
    }

    if (typeof rawValue === 'string') {
        const trimmed = rawValue.trim();
        if (!trimmed) return '—';
        return def.unit ? `${trimmed} ${def.unit}` : trimmed;
    }

    return '—';
}

function getNumeric(def: SpecDefinitionRow, rawValue: unknown): number | null {
    if ((def.dataType === 'number' || def.dataType === 'integer') && typeof rawValue === 'number') {
        return Number.isFinite(rawValue) ? rawValue : null;
    }
    return null;
}

function getRankScore(def: SpecDefinitionRow, rawValue: unknown): number | null {
    if (rawValue === null || rawValue === undefined) return null;
    if (def.polarity === 'info_only') return null;

    if (def.polarity === 'boolean_yes') {
        if (typeof rawValue !== 'boolean') return null;
        return rawValue ? 1 : 0;
    }

    if (def.polarity === 'enum_rank') {
        if (typeof rawValue !== 'string') return null;
        const rank = def.enumRankMap?.[rawValue];
        return typeof rank === 'number' && Number.isFinite(rank) ? rank : null;
    }

    const num = getNumeric(def, rawValue);
    if (num === null) return null;
    return def.polarity === 'lower_better' ? -num : num;
}

function formatNumericDelta(diff: number, def: SpecDefinitionRow, locale: Locale): string {
    const sign = diff > 0 ? '+' : '-';
    const abs = Math.abs(diff);
    const intlLocale = LOCALE_META[locale]?.intl ?? 'en-US';
    const numStr = new Intl.NumberFormat(intlLocale, {
        maximumFractionDigits: def.dataType === 'integer' && Number.isInteger(abs) ? 0 : abs >= 100 ? 0 : 1,
    }).format(abs);
    return def.unit ? `${sign}${numStr} ${def.unit}` : `${sign}${numStr}`;
}

export function formatSignedPriceDelta(
    amountMinor: number,
    baselineMinor: number,
    currency: Currency,
    locale: Locale,
): { text: string; sentiment: DeltaSentiment } {
    const diff = amountMinor - baselineMinor;
    if (diff === 0) {
        return { text: '=', sentiment: 'neutral' };
    }

    const absMinor = Math.abs(diff);
    const decimals = CURRENCY_META[currency]?.decimals ?? 2;
    const absMajor = decimals === 0 ? absMinor : absMinor / 10 ** decimals;
    const sign = diff > 0 ? '+' : '-';
    const intlLocale = LOCALE_META[locale]?.intl ?? 'en-US';

    const formatted =
        decimals === 0 && absMajor >= 1_000_000
            ? new Intl.NumberFormat(intlLocale, {
                  style: 'currency',
                  currency,
                  notation: 'compact',
                  maximumFractionDigits: 1,
              }).format(absMajor)
            : formatMinorAmount(absMinor, currency, locale);

    return {
        text: `${sign}${formatted}`,
        sentiment: diff < 0 ? 'better' : 'worse',
    };
}

export function formatSignedScoreDelta(
    score: number | null,
    baselineScore: number | null,
): { text: string | null; sentiment: DeltaSentiment } {
    if (score === null || baselineScore === null) {
        return { text: null, sentiment: null };
    }
    const diff = score - baselineScore;
    if (Math.abs(diff) < 0.05) {
        return { text: '=', sentiment: 'neutral' };
    }
    return {
        text: diff > 0 ? `+${diff.toFixed(1)}` : diff.toFixed(1),
        sentiment: diff > 0 ? 'better' : 'worse',
    };
}

export function analyzeSpecRow(
    slots: CompareSlot[],
    def: SpecDefinitionRow,
    baselineId: number | null,
    yesLabel: string,
    noLabel: string,
    locale: Locale,
): RowAnalysis {
    const baselineSlot = slots.find((s) => s.productId === baselineId) ?? null;
    const baselineRaw = baselineSlot ? baselineSlot.effectiveSpecs?.[def.key] : undefined;
    const baselineNumeric = baselineRaw !== undefined ? getNumeric(def, baselineRaw) : null;
    const baselineRank = baselineRaw !== undefined ? getRankScore(def, baselineRaw) : null;

    const distinctValues = new Set<string>();
    const numericValues: number[] = [];
    const rankedEntries: { productId: number; rank: number }[] = [];
    const perSlot: Record<number, RowSlotDatum> = {};

    for (const slot of slots) {
        const raw = slot.effectiveSpecs?.[def.key];
        const formatted = formatSpecCellValue(def, raw, yesLabel, noLabel, locale);
        const numeric = getNumeric(def, raw);
        const rankScore = getRankScore(def, raw);
        const isOverridden =
            slot.activeVariant?.specOverrides !== undefined &&
            Object.prototype.hasOwnProperty.call(slot.activeVariant.specOverrides, def.key);
        const provRaw = slot.specProvenance?.[def.key];
        const provenance = typeof provRaw === 'string' && provRaw.trim().length > 0 ? provRaw : null;

        distinctValues.add(formatted);
        if (numeric !== null) numericValues.push(numeric);
        if (rankScore !== null) rankedEntries.push({ productId: slot.productId, rank: rankScore });

        let deltaText: string | null = null;
        let deltaSentiment: DeltaSentiment = null;

        if (baselineSlot && slot.productId !== baselineSlot.productId && formatted !== '—') {
            if (numeric !== null && baselineNumeric !== null) {
                const diff = numeric - baselineNumeric;
                const tol = 1e-9;
                if (Math.abs(diff) <= tol) {
                    deltaText = '=';
                    deltaSentiment = 'neutral';
                } else {
                    deltaText = formatNumericDelta(diff, def, locale);
                    if (def.polarity === 'higher_better') {
                        deltaSentiment = diff > 0 ? 'better' : 'worse';
                    } else if (def.polarity === 'lower_better') {
                        deltaSentiment = diff < 0 ? 'better' : 'worse';
                    } else {
                        deltaSentiment = 'neutral';
                    }
                }
            } else if (def.polarity === 'boolean_yes' && rankScore !== null && baselineRank !== null) {
                if (rankScore === baselineRank) {
                    deltaText = '=';
                    deltaSentiment = 'neutral';
                } else if (rankScore > baselineRank) {
                    deltaText = `+${yesLabel}`;
                    deltaSentiment = 'better';
                } else {
                    deltaText = `-${yesLabel}`;
                    deltaSentiment = 'worse';
                }
            } else if (def.polarity === 'enum_rank' && rankScore !== null && baselineRank !== null) {
                if (rankScore === baselineRank) {
                    deltaText = '=';
                    deltaSentiment = 'neutral';
                } else if (rankScore > baselineRank) {
                    deltaText = '▲';
                    deltaSentiment = 'better';
                } else {
                    deltaText = '▼';
                    deltaSentiment = 'worse';
                }
            }
        }

        perSlot[slot.productId] = {
            formatted,
            numeric,
            rankScore,
            isOverridden,
            provenance,
            deltaText,
            deltaSentiment,
        };
    }

    const winnerIds = new Set<number>();
    if (rankedEntries.length >= 2) {
        const bestRank = Math.max(...rankedEntries.map((entry) => entry.rank));
        const leaders = rankedEntries.filter((entry) => Math.abs(entry.rank - bestRank) <= 1e-9);
        if (leaders.length > 0 && leaders.length < rankedEntries.length) {
            for (const leader of leaders) {
                winnerIds.add(leader.productId);
            }
        }
    }

    return {
        hasDifference: distinctValues.size > 1,
        winnerIds,
        minValue: numericValues.length > 0 ? Math.min(...numericValues) : null,
        maxValue: numericValues.length > 0 ? Math.max(...numericValues) : null,
        perSlot,
    };
}

export function buildComparePathFromSlots(
    locale: Locale,
    categorySlug: string,
    slots: { slug: string; variantSlug: string | null }[],
): string {
    const tokens = slots.map((entry) => (entry.variantSlug ? `${entry.slug}:${entry.variantSlug}` : entry.slug));
    const encoded = encodeURIComponent(tokens.join(',')).replace(/%2C/gi, ',');
    const base = `/${locale}/compare/${encodeURIComponent(categorySlug)}`;
    return tokens.length > 0 ? `${base}?items=${encoded}` : base;
}

export function formatScoreValue(score: number | null): string {
    return formatScore(score);
}

export function computePriceWinners(metrics: ComputedSlotMetrics[]): Set<number> {
    const validPrices = metrics.map((m) => m.priceMinor).filter((n): n is number => n !== null);
    const winners = new Set<number>();
    if (validPrices.length < 2) return winners;
    const minPrice = Math.min(...validPrices);
    const leaders = metrics.filter((m) => m.priceMinor === minPrice);
    if (leaders.length > 0 && leaders.length < validPrices.length) {
        for (const entry of leaders) winners.add(entry.slot.productId);
    }
    return winners;
}

export function computeScoreWinners(metrics: ComputedSlotMetrics[]): Set<number> {
    const validScores = metrics.map((m) => m.displayScore).filter((n): n is number => n !== null);
    const winners = new Set<number>();
    if (validScores.length < 2) return winners;
    const maxScore = Math.max(...validScores);
    const leaders = metrics.filter((m) => m.displayScore !== null && Math.abs(m.displayScore - maxScore) < 0.05);
    if (leaders.length > 0 && leaders.length < validScores.length) {
        for (const entry of leaders) winners.add(entry.slot.productId);
    }
    return winners;
}

export function sortSlotsForRanking(
    metrics: ComputedSlotMetrics[],
    analysis: RowAnalysis,
    def: SpecDefinitionRow,
): ComputedSlotMetrics[] {
    return [...metrics].sort((a, b) => {
        const da = analysis.perSlot[a.slot.productId];
        const db = analysis.perSlot[b.slot.productId];
        const ra = da?.rankScore ?? null;
        const rb = db?.rankScore ?? null;

        if (ra !== null && rb !== null) {
            if (rb !== ra) return rb - ra;
            return a.slotIndex - b.slotIndex;
        }
        if (ra !== null) return -1;
        if (rb !== null) return 1;

        if (def.polarity === 'info_only') {
            const na = da?.numeric ?? null;
            const nb = db?.numeric ?? null;
            if (na !== null && nb !== null && nb !== na) return nb - na;
            if (na !== null && nb === null) return -1;
            if (na === null && nb !== null) return 1;
        }

        const ea = da?.formatted === '—';
        const eb = db?.formatted === '—';
        if (ea !== eb) return ea ? 1 : -1;
        return a.slotIndex - b.slotIndex;
    });
}

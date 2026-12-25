import { AnimatePresence, motion } from 'motion/react';
import { ChevronDownIcon, ChevronLeftIcon, ChevronRightIcon, LockIcon, PinIcon, UnlockIcon } from 'lucide-react';
import { useMemo, useState } from 'react';
import { getSlotColor, SlotBadge } from '@/components/charts/palette';
import { SpecSparkbar } from '@/components/charts/SpecSparkbar';
import {
    analyzeSpecRow,
    computePriceWinners,
    computeScoreWinners,
    formatSignedPriceDelta,
    formatSignedScoreDelta,
    sortSlotsForRanking,
    type ComputedSlotMetrics,
} from '@/components/compare/compare-utils';
import { EASE_MECHANICAL } from '@/components/motion/motion-section';
import { BrandBadge } from '@/components/ui/brand-badge';
import { ProductImage } from '@/components/ui/product-image';
import { formatScore } from '@/lib/currency';
import { getMessages } from '@/lib/i18n';
import { cn } from '@/lib/utils';
import type { Currency, Direction, Locale, SpecGroupRow } from '@/types/picapare';

export interface MobileCompareViewProps {
    metrics: ComputedSlotMetrics[];
    specGroups: SpecGroupRow[];
    categorySlug: string;
    locale: Locale;
    dir: Direction;
    currency: Currency;
    baselineId: number | null;
    isValuePreset: boolean;
    diffOnly: boolean;
    autoWinner: boolean;
    deltaMode: boolean;
    searchSpec: string;
    expandedGroups: Record<number, boolean>;
    onToggleGroup: (groupId: number) => void;
    onPinBaseline: (productId: number) => void;
    onSwitchVariant: (productId: number, variantSlug: string) => void;
}

type MobileMode = 'two-up' | 'ranking';

export function MobileCompareView({
    metrics,
    specGroups,
    categorySlug,
    locale,
    dir,
    currency,
    baselineId,
    isValuePreset,
    diffOnly,
    autoWinner,
    deltaMode,
    searchSpec,
    expandedGroups,
    onToggleGroup,
    onPinBaseline,
    onSwitchVariant,
}: MobileCompareViewProps) {
    const t = getMessages(locale);
    const [mode, setMode] = useState<MobileMode>('two-up');
    const [lockSlotA, setLockSlotA] = useState<boolean>(true);
    const [slotAId, setSlotAId] = useState<number>(baselineId ?? metrics[0]?.slot.productId ?? 0);
    const [slotBId, setSlotBId] = useState<number>(metrics[1]?.slot.productId ?? metrics[0]?.slot.productId ?? 0);

    const effectiveSlotA =
        (lockSlotA && baselineId !== null
            ? metrics.find((entry) => entry.slot.productId === baselineId)
            : metrics.find((entry) => entry.slot.productId === slotAId)) ??
        metrics[0] ??
        null;

    const effectiveSlotB =
        metrics.find(
            (entry) => entry.slot.productId === slotBId && entry.slot.productId !== effectiveSlotA?.slot.productId,
        ) ??
        metrics.find((entry) => entry.slot.productId !== effectiveSlotA?.slot.productId) ??
        metrics[0] ??
        null;

    const rawSlots = useMemo(() => metrics.map((entry) => entry.slot), [metrics]);
    const baselineMetric = metrics.find((entry) => entry.slot.productId === baselineId) ?? metrics[0] ?? null;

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

    const cycleSlotB = (step: -1 | 1) => {
        const candidates = metrics.filter((entry) => entry.slot.productId !== effectiveSlotA?.slot.productId);
        if (candidates.length === 0) return;
        const currentIdx = Math.max(
            0,
            candidates.findIndex((entry) => entry.slot.productId === effectiveSlotB?.slot.productId),
        );
        const nextIdx = (currentIdx + step + candidates.length) % candidates.length;
        setSlotBId(candidates[nextIdx].slot.productId);
    };

    const twoUpPair = [effectiveSlotA, effectiveSlotB].filter((item): item is ComputedSlotMetrics => item !== null);
    const sortedByScore = useMemo(() => {
        return [...metrics].sort((a, b) => {
            if (a.displayScore === null && b.displayScore === null) return a.slotIndex - b.slotIndex;
            if (a.displayScore === null) return 1;
            if (b.displayScore === null) return -1;
            return b.displayScore - a.displayScore;
        });
    }, [metrics]);

    const validPrices = metrics.map((m) => m.priceMinor).filter((n): n is number => n !== null);
    const minPrice = validPrices.length > 0 ? Math.min(...validPrices) : null;
    const maxPrice = validPrices.length > 0 ? Math.max(...validPrices) : null;
    const scoreWinners = useMemo(() => computeScoreWinners(metrics), [metrics]);
    const priceWinners = useMemo(() => computePriceWinners(metrics), [metrics]);

    return (
        <div className="flex flex-col gap-3 text-start">
            <div className="grid grid-cols-2 gap-px border border-border bg-border">
                <button
                    type="button"
                    onClick={() => setMode('two-up')}
                    aria-pressed={mode === 'two-up'}
                    className={cn(
                        'cursor-pointer rounded-none py-2.5 font-mono text-[11px] font-semibold uppercase transition-colors',
                        mode === 'two-up'
                            ? 'bg-primary text-primary-foreground'
                            : 'bg-card text-muted-foreground hover:text-foreground',
                    )}
                >
                    {t.compare.mobileTwoUp}
                </button>
                <button
                    type="button"
                    onClick={() => setMode('ranking')}
                    aria-pressed={mode === 'ranking'}
                    className={cn(
                        'cursor-pointer rounded-none py-2.5 font-mono text-[11px] font-semibold uppercase transition-colors',
                        mode === 'ranking'
                            ? 'bg-primary text-primary-foreground'
                            : 'bg-card text-muted-foreground hover:text-foreground',
                    )}
                >
                    {t.compare.mobileRanking}
                </button>
            </div>

            <AnimatePresence mode="wait" initial={false}>
                {mode === 'two-up' ? (
                    <motion.div
                        key="two-up"
                        initial={{ opacity: 0, y: 6 }}
                        animate={{ opacity: 1, y: 0 }}
                        exit={{ opacity: 0, y: -6 }}
                        transition={{ duration: 0.2, ease: EASE_MECHANICAL }}
                        className="flex flex-col gap-3"
                    >
                        <div className="grid grid-cols-2 gap-px border border-border bg-border">
                            {effectiveSlotA && (
                                <div className="flex flex-col gap-2 bg-card p-2.5">
                                    <div className="flex items-center justify-between gap-1">
                                        <span className="font-mono text-[9px] text-muted-foreground uppercase">
                                            {t.compare.slotALabel}
                                        </span>
                                        <button
                                            type="button"
                                            onClick={() => {
                                                setLockSlotA((prev) => !prev);
                                                setSlotAId(effectiveSlotA.slot.productId);
                                            }}
                                            aria-pressed={lockSlotA}
                                            title={lockSlotA ? t.compare.unlockSlotA : t.compare.lockSlotA}
                                            className={cn(
                                                'inline-flex h-5 cursor-pointer items-center gap-1 border px-1 font-mono text-[8px] uppercase',
                                                lockSlotA
                                                    ? 'border-primary bg-primary text-primary-foreground'
                                                    : 'border-border bg-background text-muted-foreground',
                                            )}
                                        >
                                            {lockSlotA ? (
                                                <LockIcon className="size-2.5" />
                                            ) : (
                                                <UnlockIcon className="size-2.5" />
                                            )}
                                        </button>
                                    </div>
                                    <select
                                        disabled={lockSlotA}
                                        value={effectiveSlotA.slot.productId}
                                        onChange={(event) => setSlotAId(Number(event.target.value))}
                                        className="h-8 w-full rounded-none border border-input bg-background px-1.5 font-mono text-[10px] text-foreground disabled:opacity-70"
                                    >
                                        {metrics.map((m) => (
                                            <option key={m.slot.productId} value={m.slot.productId}>
                                                #{m.slotIndex + 1} {m.slot.name}
                                            </option>
                                        ))}
                                    </select>
                                </div>
                            )}

                            {effectiveSlotB && (
                                <div className="flex flex-col gap-2 bg-card p-2.5">
                                    <div className="flex items-center justify-between gap-1">
                                        <span className="font-mono text-[9px] text-muted-foreground uppercase">
                                            {t.compare.slotBLabel}
                                        </span>
                                        <div className="flex items-center gap-0.5">
                                            <button
                                                type="button"
                                                onClick={() => cycleSlotB(-1)}
                                                aria-label={t.common.previous}
                                                className="inline-flex size-5 cursor-pointer items-center justify-center border border-border bg-background"
                                            >
                                                <ChevronLeftIcon className="size-3 rtl:rotate-180" />
                                            </button>
                                            <button
                                                type="button"
                                                onClick={() => cycleSlotB(1)}
                                                aria-label={t.common.next}
                                                className="inline-flex size-5 cursor-pointer items-center justify-center border border-border bg-background"
                                            >
                                                <ChevronRightIcon className="size-3 rtl:rotate-180" />
                                            </button>
                                        </div>
                                    </div>
                                    <select
                                        value={effectiveSlotB.slot.productId}
                                        onChange={(event) => setSlotBId(Number(event.target.value))}
                                        className="h-8 w-full rounded-none border border-input bg-background px-1.5 font-mono text-[10px] text-foreground"
                                    >
                                        {metrics
                                            .filter((m) => m.slot.productId !== effectiveSlotA?.slot.productId)
                                            .map((m) => (
                                                <option key={m.slot.productId} value={m.slot.productId}>
                                                    #{m.slotIndex + 1} {m.slot.name}
                                                </option>
                                            ))}
                                    </select>
                                </div>
                            )}
                        </div>

                        <div className="grid grid-cols-2 gap-px border border-border bg-border">
                            {twoUpPair.map((metric) => {
                                const isBase = metric.slot.productId === baselineMetric?.slot.productId;
                                const scoreDelta =
                                    deltaMode && !isBase && baselineMetric
                                        ? formatSignedScoreDelta(metric.displayScore, baselineMetric.displayScore)
                                        : null;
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
                                    <div
                                        key={metric.slot.productId}
                                        className="flex flex-col gap-2 bg-card p-3"
                                        style={{ borderTop: `3px solid ${getSlotColor(metric.slotIndex)}` }}
                                    >
                                        <div className="flex items-center justify-between gap-1">
                                            <SlotBadge index={metric.slotIndex} size="xs" />
                                            <button
                                                type="button"
                                                onClick={() => onPinBaseline(metric.slot.productId)}
                                                aria-pressed={isBase}
                                                className={cn(
                                                    'inline-flex h-5 cursor-pointer items-center gap-0.5 border px-1 font-mono text-[8px] uppercase',
                                                    isBase
                                                        ? 'border-primary bg-primary text-primary-foreground'
                                                        : 'border-border bg-background text-muted-foreground',
                                                )}
                                            >
                                                <PinIcon className="size-2" />
                                                <span>{isBase ? t.compare.baselineBadge : t.compare.pinBaseline}</span>
                                            </button>
                                        </div>

                                        <ProductImage
                                            src={metric.slot.primaryImage?.url}
                                            brandName={metric.slot.brand.name}
                                            specs={metric.slot.effectiveSpecs}
                                            alt={metric.slot.name}
                                            categorySlug={categorySlug}
                                            className="h-20 w-full border border-border"
                                        />

                                        <div>
                                            <BrandBadge
                                                name={metric.slot.brand.name}
                                                logoUrl={metric.slot.brand.logoUrl}
                                                size="xs"
                                            />
                                            <p className="line-clamp-2 text-xs font-semibold text-foreground">
                                                {metric.slot.name}
                                            </p>
                                        </div>

                                        {metric.slot.variants.length > 1 && (
                                            <select
                                                value={metric.slot.activeVariant?.slug ?? ''}
                                                onChange={(event) =>
                                                    onSwitchVariant(metric.slot.productId, event.target.value)
                                                }
                                                className="h-7 w-full rounded-none border border-input bg-background px-1 font-mono text-[10px]"
                                            >
                                                {metric.slot.variants.map((variant) => (
                                                    <option key={variant.id} value={variant.slug}>
                                                        {variant.label}
                                                    </option>
                                                ))}
                                            </select>
                                        )}

                                        <div className="mt-auto border-t border-border pt-2 font-mono tabular-nums">
                                            <div className="flex items-baseline justify-between gap-1">
                                                <span className="text-lg font-bold text-primary">
                                                    {formatScore(metric.displayScore)}
                                                </span>
                                                {isValuePreset && (
                                                    <span className="text-[8px] font-semibold text-primary uppercase">
                                                        {t.compare.valueBadge}
                                                    </span>
                                                )}
                                            </div>
                                            {scoreDelta?.text && (
                                                <p
                                                    className={cn(
                                                        'text-[9px] font-semibold',
                                                        scoreDelta.sentiment === 'better' &&
                                                            'text-[#007A59] dark:text-[#34D399]',
                                                        scoreDelta.sentiment === 'worse' && 'text-destructive',
                                                    )}
                                                >
                                                    {scoreDelta.text}
                                                </p>
                                            )}
                                            <p className="mt-1 text-[11px] font-semibold text-foreground">
                                                {metric.priceFormatted}
                                            </p>
                                            {priceDelta && (
                                                <p
                                                    className={cn(
                                                        'text-[9px] font-semibold',
                                                        priceDelta.sentiment === 'better' &&
                                                            'text-[#007A59] dark:text-[#34D399]',
                                                        priceDelta.sentiment === 'worse' && 'text-destructive',
                                                    )}
                                                >
                                                    {priceDelta.text}
                                                </p>
                                            )}
                                        </div>
                                    </div>
                                );
                            })}
                        </div>

                        {filteredGroups.length === 0 ? (
                            <div className="border border-border bg-card p-6 text-center font-mono text-xs text-muted-foreground">
                                {t.compare.noMatchingSpecs}
                            </div>
                        ) : (
                            filteredGroups.map(({ group, rows }) => {
                                const isExpanded = expandedGroups[group.id] !== false;
                                return (
                                    <div key={group.id} className="border border-border bg-card">
                                        <button
                                            type="button"
                                            onClick={() => onToggleGroup(group.id)}
                                            aria-expanded={isExpanded}
                                            className="flex w-full cursor-pointer items-center justify-between border-b border-border bg-muted px-3 py-2.5 text-start"
                                        >
                                            <span className="font-mono text-[10px] font-semibold tracking-[0.12em] uppercase">
                                                {group.name}
                                            </span>
                                            <ChevronDownIcon
                                                className={cn(
                                                    'size-3.5 transition-transform',
                                                    !isExpanded && '-rotate-90 rtl:rotate-90',
                                                )}
                                            />
                                        </button>

                                        {isExpanded && (
                                            <div className="divide-y divide-border">
                                                {rows.map(({ def, analysis }) => (
                                                    <div key={def.id} className="flex flex-col gap-2 p-3">
                                                        <span className="text-[11px] font-semibold text-foreground">
                                                            {def.label}
                                                        </span>
                                                        <div className="grid grid-cols-2 gap-3">
                                                            {twoUpPair.map((metric) => {
                                                                const cell = analysis.perSlot[metric.slot.productId];
                                                                const isBase =
                                                                    metric.slot.productId ===
                                                                    baselineMetric?.slot.productId;
                                                                return (
                                                                    <SpecSparkbar
                                                                        key={metric.slot.productId}
                                                                        slotIndex={metric.slotIndex}
                                                                        formattedValue={cell?.formatted ?? '—'}
                                                                        numericValue={cell?.numeric ?? null}
                                                                        minValue={analysis.minValue}
                                                                        maxValue={analysis.maxValue}
                                                                        isWinner={analysis.winnerIds.has(
                                                                            metric.slot.productId,
                                                                        )}
                                                                        isBaseline={isBase}
                                                                        isOverridden={cell?.isOverridden ?? false}
                                                                        deltaText={cell?.deltaText ?? null}
                                                                        deltaSentiment={cell?.deltaSentiment ?? null}
                                                                        deltaMode={deltaMode}
                                                                        showAutoWinner={autoWinner}
                                                                        winnerLabel={t.compare.winnerBadge}
                                                                        overrideLabel={t.product.overrideBadge}
                                                                        sameLabel={t.compare.sameAsBaseline}
                                                                        dir={dir}
                                                                        compact
                                                                    />
                                                                );
                                                            })}
                                                        </div>
                                                    </div>
                                                ))}
                                            </div>
                                        )}
                                    </div>
                                );
                            })
                        )}
                    </motion.div>
                ) : (
                    <motion.div
                        key="ranking"
                        initial={{ opacity: 0, y: 6 }}
                        animate={{ opacity: 1, y: 0 }}
                        exit={{ opacity: 0, y: -6 }}
                        transition={{ duration: 0.2, ease: EASE_MECHANICAL }}
                        className="flex flex-col gap-3"
                    >
                        <div className="border border-border bg-card">
                            <div className="flex items-center justify-between border-b border-border bg-muted px-3 py-2">
                                <span className="font-mono text-[10px] font-semibold tracking-[0.12em] uppercase">
                                    {t.compare.scoreRow}
                                    {isValuePreset ? ` · ${t.compare.valueBadge}` : ''}
                                </span>
                                <span className="font-mono text-[10px] text-muted-foreground">0–100</span>
                            </div>
                            <div className="divide-y divide-border">
                                {sortedByScore.map((metric, idx) => {
                                    const isBase = metric.slot.productId === baselineMetric?.slot.productId;
                                    const scoreDelta =
                                        deltaMode && !isBase && baselineMetric
                                            ? formatSignedScoreDelta(metric.displayScore, baselineMetric.displayScore)
                                            : null;
                                    return (
                                        <div key={metric.slot.productId} className="flex flex-col gap-1.5 p-3">
                                            <div className="flex items-center justify-between gap-2">
                                                <div className="flex min-w-0 items-center gap-2">
                                                    <span className="w-4 font-mono text-[10px] text-muted-foreground tabular-nums">
                                                        {idx + 1}.
                                                    </span>
                                                    <SlotBadge index={metric.slotIndex} size="xs" />
                                                    <span className="truncate text-xs font-medium text-foreground">
                                                        {metric.slot.name}
                                                    </span>
                                                </div>
                                                <span className="shrink-0 font-mono text-[10px] text-muted-foreground tabular-nums">
                                                    {metric.priceFormatted}
                                                </span>
                                            </div>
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
                                        </div>
                                    );
                                })}
                            </div>
                        </div>

                        <div className="border border-border bg-card">
                            <div className="border-b border-border bg-muted px-3 py-2 font-mono text-[10px] font-semibold tracking-[0.12em] uppercase">
                                {t.compare.priceRow} ({currency})
                            </div>
                            <div className="divide-y divide-border">
                                {[...metrics]
                                    .sort((a, b) => (a.priceMinor ?? Infinity) - (b.priceMinor ?? Infinity))
                                    .map((metric, idx) => {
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
                                            <div key={metric.slot.productId} className="flex flex-col gap-1.5 p-3">
                                                <div className="flex items-center gap-2">
                                                    <span className="w-4 font-mono text-[10px] text-muted-foreground tabular-nums">
                                                        {idx + 1}.
                                                    </span>
                                                    <SlotBadge index={metric.slotIndex} size="xs" />
                                                    <span className="truncate text-xs font-medium text-foreground">
                                                        {metric.slot.name}
                                                    </span>
                                                </div>
                                                <SpecSparkbar
                                                    slotIndex={metric.slotIndex}
                                                    formattedValue={metric.priceFormatted}
                                                    numericValue={metric.priceMinor}
                                                    minValue={minPrice}
                                                    maxValue={maxPrice}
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
                                            </div>
                                        );
                                    })}
                            </div>
                        </div>

                        {filteredGroups.map(({ group, rows }) => {
                            const isExpanded = expandedGroups[group.id] !== false;
                            return (
                                <div key={group.id} className="border border-border bg-card">
                                    <button
                                        type="button"
                                        onClick={() => onToggleGroup(group.id)}
                                        aria-expanded={isExpanded}
                                        className="flex w-full cursor-pointer items-center justify-between border-b border-border bg-muted px-3 py-2.5 text-start"
                                    >
                                        <span className="font-mono text-[10px] font-semibold tracking-[0.12em] uppercase">
                                            {group.name}
                                        </span>
                                        <ChevronDownIcon
                                            className={cn(
                                                'size-3.5 transition-transform',
                                                !isExpanded && '-rotate-90 rtl:rotate-90',
                                            )}
                                        />
                                    </button>

                                    {isExpanded && (
                                        <div className="divide-y divide-border">
                                            {rows.map(({ def, analysis }) => {
                                                const ranked = sortSlotsForRanking(metrics, analysis, def);
                                                return (
                                                    <div key={def.id} className="flex flex-col gap-2 p-3">
                                                        <span className="text-[11px] font-semibold text-foreground">
                                                            {def.label}
                                                        </span>
                                                        <div className="flex flex-col gap-2">
                                                            {ranked.map((metric, idx) => {
                                                                const cell = analysis.perSlot[metric.slot.productId];
                                                                const isBase =
                                                                    metric.slot.productId ===
                                                                    baselineMetric?.slot.productId;
                                                                return (
                                                                    <div
                                                                        key={metric.slot.productId}
                                                                        className="flex flex-col gap-1 border-b border-border/50 pb-2 last:border-b-0 last:pb-0"
                                                                    >
                                                                        <div className="flex items-center gap-2">
                                                                            <span className="w-4 font-mono text-[10px] text-muted-foreground tabular-nums">
                                                                                {idx + 1}.
                                                                            </span>
                                                                            <SlotBadge
                                                                                index={metric.slotIndex}
                                                                                size="xs"
                                                                            />
                                                                            <span className="truncate text-[11px] text-foreground">
                                                                                {metric.slot.name}
                                                                            </span>
                                                                        </div>
                                                                        <SpecSparkbar
                                                                            slotIndex={metric.slotIndex}
                                                                            formattedValue={cell?.formatted ?? '—'}
                                                                            numericValue={cell?.numeric ?? null}
                                                                            minValue={analysis.minValue}
                                                                            maxValue={analysis.maxValue}
                                                                            isWinner={analysis.winnerIds.has(
                                                                                metric.slot.productId,
                                                                            )}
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
                                                                            compact
                                                                        />
                                                                    </div>
                                                                );
                                                            })}
                                                        </div>
                                                    </div>
                                                );
                                            })}
                                        </div>
                                    )}
                                </div>
                            );
                        })}
                    </motion.div>
                )}
            </AnimatePresence>
        </div>
    );
}

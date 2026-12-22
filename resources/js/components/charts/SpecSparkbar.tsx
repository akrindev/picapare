import { CheckIcon } from 'lucide-react';
import { getSlotColor } from '@/components/charts/palette';
import { cn } from '@/lib/utils';

export type DeltaSentiment = 'better' | 'worse' | 'neutral' | null;

export interface SpecSparkbarProps {
    slotIndex: number;
    formattedValue: string;
    numericValue: number | null;
    minValue: number | null;
    maxValue: number | null;
    isWinner: boolean;
    isBaseline: boolean;
    isOverridden?: boolean;
    deltaText: string | null;
    deltaSentiment: DeltaSentiment;
    deltaMode: boolean;
    showAutoWinner: boolean;
    winnerLabel: string;
    overrideLabel?: string;
    sameLabel?: string;
    dir?: 'ltr' | 'rtl';
    compact?: boolean;
}

function computeBarRatio(numericValue: number | null, minValue: number | null, maxValue: number | null): number | null {
    if (numericValue === null || !Number.isFinite(numericValue) || maxValue === null || minValue === null) {
        return null;
    }
    if (!Number.isFinite(minValue) || !Number.isFinite(maxValue)) return null;
    if (maxValue === minValue) return numericValue === 0 ? 0 : 1;

    if (minValue >= 0 && maxValue > 0) {
        if (numericValue <= 0) return 0;
        return Math.max(0.06, Math.min(1, numericValue / maxValue));
    }
    const span = maxValue - minValue;
    if (span <= 0) return null;
    return Math.max(0.06, Math.min(1, (numericValue - minValue) / span));
}

export function SpecSparkbar({
    slotIndex,
    formattedValue,
    numericValue,
    minValue,
    maxValue,
    isWinner,
    isBaseline,
    isOverridden = false,
    deltaText,
    deltaSentiment,
    deltaMode,
    showAutoWinner,
    winnerLabel,
    overrideLabel = 'VAR',
    sameLabel,
    dir = 'ltr',
    compact = false,
}: SpecSparkbarProps) {
    const isEmpty = formattedValue === '—';
    const ratio = computeBarRatio(numericValue, minValue, maxValue);
    const barColor = getSlotColor(slotIndex);
    const barWidth = ratio !== null ? Math.round(ratio * 1000) / 10 : 0;
    const barX = dir === 'rtl' ? 100 - barWidth : 0;
    const showWinnerChip = showAutoWinner && isWinner && !isEmpty;
    const showDelta = deltaMode && !isBaseline && !isEmpty && deltaText !== null;

    return (
        <div
            className={cn(
                'flex flex-col gap-1 text-start',
                showWinnerChip && 'border-s-2 border-primary ps-2',
                compact && 'gap-0.5',
            )}
        >
            <div className="flex flex-wrap items-baseline justify-between gap-x-2 gap-y-0.5">
                <span
                    className={cn(
                        'font-mono text-xs tabular-nums',
                        isEmpty ? 'text-muted-foreground' : 'text-foreground',
                        showWinnerChip ? 'font-bold text-foreground' : 'font-medium',
                    )}
                >
                    {formattedValue}
                </span>

                <div className="flex shrink-0 items-center gap-1">
                    {isOverridden && (
                        <span className="rounded-none border border-primary/40 bg-primary/10 px-1 py-px font-mono text-[8px] font-semibold tracking-wider text-primary uppercase">
                            {overrideLabel}
                        </span>
                    )}
                    {showWinnerChip && (
                        <span className="inline-flex items-center gap-0.5 rounded-none border border-primary bg-primary px-1 py-px font-mono text-[8px] font-semibold tracking-wider text-primary-foreground uppercase">
                            <CheckIcon className="size-2.5" aria-hidden="true" />
                            <span>{winnerLabel}</span>
                        </span>
                    )}
                </div>
            </div>

            {ratio !== null && !isEmpty && (
                <svg
                    viewBox="0 0 100 6"
                    preserveAspectRatio="none"
                    aria-hidden="true"
                    className={cn('w-full rounded-none bg-muted', compact ? 'h-1.5' : 'h-2')}
                >
                    <rect
                        x={barX}
                        y={0}
                        width={barWidth}
                        height={6}
                        fill={barColor}
                        fillOpacity={showWinnerChip ? 1 : 0.72}
                    />
                </svg>
            )}

            {showDelta && (
                <span
                    className={cn(
                        'w-fit rounded-none font-mono text-[10px] leading-tight font-semibold tabular-nums',
                        deltaSentiment === 'better' && 'text-[#007A59] dark:text-[#34D399]',
                        deltaSentiment === 'worse' && 'text-destructive',
                        (deltaSentiment === 'neutral' || deltaSentiment === null) && 'text-muted-foreground',
                    )}
                >
                    {deltaText === '=' && sameLabel ? `= ${sameLabel}` : deltaText}
                </span>
            )}
        </div>
    );
}

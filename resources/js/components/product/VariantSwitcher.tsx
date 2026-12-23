import { router } from '@inertiajs/react';
import { Loader2Icon } from 'lucide-react';
import { useState } from 'react';
import { formatPrice, formatScore } from '@/lib/currency';
import { getMessages, localePath } from '@/lib/i18n';
import { cn } from '@/lib/utils';
import type { Currency, ExchangeRateMap, Locale, VariantDetail } from '@/types/picapare';

export interface VariantSwitcherProps {
    locale: Locale;
    productSlug: string;
    variants: VariantDetail[];
    activeVariant: VariantDetail | null;
    currency: Currency;
    exchangeRates: ExchangeRateMap;
}

export function VariantSwitcher({
    locale,
    productSlug,
    variants,
    activeVariant,
    currency,
    exchangeRates,
}: VariantSwitcherProps) {
    const t = getMessages(locale);
    const [pendingSlug, setPendingSlug] = useState<string | null>(null);

    if (variants.length === 0) return null;

    const handleSelect = (variant: VariantDetail) => {
        if (activeVariant?.slug === variant.slug || pendingSlug !== null) return;
        setPendingSlug(variant.slug);
        router.get(
            localePath(locale, `p/${productSlug}`),
            { variant: variant.slug },
            {
                preserveScroll: true,
                preserveState: true,
                onFinish: () => setPendingSlug(null),
            },
        );
    };

    return (
        <div className="flex flex-col gap-2.5 text-start">
            <div className="flex items-center justify-between gap-2">
                <span className="font-mono text-[10px] font-medium tracking-[0.14em] text-muted-foreground uppercase">
                    {t.product.selectVariant}
                </span>
                <span className="font-mono text-[10px] text-muted-foreground tabular-nums">
                    {variants.length} {t.common.variants}
                </span>
            </div>

            <div className="grid grid-cols-1 gap-2 sm:grid-cols-2">
                {variants.map((variant) => {
                    const isActive = activeVariant?.slug === variant.slug;
                    const isPending = pendingSlug === variant.slug;
                    const overrideCount = Object.keys(variant.specOverrides ?? {}).length;

                    return (
                        <button
                            key={variant.id}
                            type="button"
                            onClick={() => handleSelect(variant)}
                            aria-pressed={isActive}
                            disabled={pendingSlug !== null && !isPending}
                            className={cn(
                                'flex cursor-pointer flex-col gap-1.5 border p-3 text-start transition-colors disabled:cursor-wait disabled:opacity-70',
                                isActive
                                    ? 'border-primary bg-primary/5'
                                    : 'border-border bg-background hover:border-foreground',
                            )}
                        >
                            <div className="flex items-start justify-between gap-2">
                                <span className="text-xs font-semibold text-foreground">{variant.label}</span>
                                <div className="flex shrink-0 items-center gap-1">
                                    {isPending && <Loader2Icon className="size-3 animate-spin text-primary" />}
                                    {variant.isDefault && (
                                        <span className="border border-border bg-muted px-1 py-0.5 font-mono text-[9px] text-muted-foreground uppercase">
                                            {t.product.defaultBadge}
                                        </span>
                                    )}
                                </div>
                            </div>

                            <div className="flex flex-wrap items-center justify-between gap-2 pt-0.5 font-mono text-[11px] tabular-nums">
                                <span className={cn('font-semibold', isActive ? 'text-primary' : 'text-foreground')}>
                                    {formatPrice(variant, currency, exchangeRates, locale)}
                                </span>
                                <div className="flex items-center gap-2 text-[10px] text-muted-foreground">
                                    {variant.overallScore !== null && <span>{formatScore(variant.overallScore)}</span>}
                                    {overrideCount > 0 && (
                                        <span>
                                            {overrideCount} {t.product.overridesCount}
                                        </span>
                                    )}
                                </div>
                            </div>

                            {variant.price.isRegionalOverride && (
                                <span className="w-fit border border-primary/40 px-1 py-0.5 font-mono text-[9px] tracking-wider text-primary uppercase">
                                    {t.common.regionalPrice}
                                </span>
                            )}
                        </button>
                    );
                })}
            </div>
        </div>
    );
}

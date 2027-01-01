import { CURRENCY_META, LOCALE_META } from '@/lib/i18n';
import type { Currency, ExchangeRateMap, Locale, ResolvedPrice } from '@/types/picapare';

export interface RegionalPriceOverride {
    currency: Currency;
    amountMinor: number;
}

export interface PriceableVariant {
    basePriceUsdCents: number;
    price?: ResolvedPrice | null;
    regionalPrices?: RegionalPriceOverride[];
}

export interface ComputedVariantPrice {
    amountMinor: number;
    currency: Currency;
    isRegionalOverride: boolean;
}

function currencyDecimals(currency: Currency): 0 | 2 {
    return CURRENCY_META[currency]?.decimals ?? 2;
}

export function resolveVariantPrice(
    variant: PriceableVariant | null | undefined,
    currency: Currency,
    rates: ExchangeRateMap,
): ComputedVariantPrice | null {
    if (!variant) return null;

    if (variant.price && variant.price.currency === currency) {
        return {
            amountMinor: variant.price.amountMinor,
            currency,
            isRegionalOverride: variant.price.isRegionalOverride,
        };
    }

    const override = variant.regionalPrices?.find((entry) => entry.currency === currency);
    if (override) {
        return {
            amountMinor: override.amountMinor,
            currency,
            isRegionalOverride: true,
        };
    }

    if (currency === 'USD') {
        return {
            amountMinor: variant.basePriceUsdCents,
            currency: 'USD',
            isRegionalOverride: false,
        };
    }

    const rawRate = rates[currency];
    const parsedRate = rawRate !== undefined ? Number(rawRate) : Number.NaN;
    if (!Number.isFinite(parsedRate) || parsedRate <= 0) {
        return {
            amountMinor: variant.basePriceUsdCents,
            currency: 'USD',
            isRegionalOverride: false,
        };
    }

    const decimals = currencyDecimals(currency);
    const scaled =
        decimals === 0 ? (variant.basePriceUsdCents * parsedRate) / 100 : variant.basePriceUsdCents * parsedRate;

    if (!Number.isFinite(scaled)) {
        return {
            amountMinor: variant.basePriceUsdCents,
            currency: 'USD',
            isRegionalOverride: false,
        };
    }

    return {
        amountMinor: Math.round(scaled),
        currency,
        isRegionalOverride: false,
    };
}

export function formatMinorAmount(amountMinor: number, currency: Currency, locale: Locale): string {
    const decimals = currencyDecimals(currency);
    const majorAmount = decimals === 0 ? amountMinor : amountMinor / 10 ** decimals;
    const intlLocale = LOCALE_META[locale]?.intl ?? 'en-US';

    return new Intl.NumberFormat(intlLocale, {
        style: 'currency',
        currency,
        minimumFractionDigits: decimals,
        maximumFractionDigits: decimals,
    }).format(majorAmount);
}

export function formatPrice(
    variant: PriceableVariant | null | undefined,
    currency: Currency,
    rates: ExchangeRateMap,
    locale: Locale,
): string {
    const resolved = resolveVariantPrice(variant, currency, rates);
    if (!resolved || resolved.amountMinor <= 0) return '—';
    return formatMinorAmount(resolved.amountMinor, resolved.currency, locale);
}

export function formatScore(score: number | null | undefined): string {
    if (score === null || score === undefined || !Number.isFinite(score)) return '—';
    return score.toFixed(1);
}

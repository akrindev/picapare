import { router } from '@inertiajs/react';
import { Pencil, Plus, X } from 'lucide-react';
import { type FormEvent, useState } from 'react';
import {
    ADMIN_CURRENCIES,
    ConfirmDeleteButton,
    FieldError,
    formatMinorHint,
    formatUsdCents,
    JsonObjectEditor,
    localizedDisplay,
    slugify,
} from '@/components/admin/shared';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Switch } from '@/components/ui/switch';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import type { Currency, LocalizedText, SpecDataType } from '@/types/picapare';

export interface AdminSpecDefinitionOption {
    id: number;
    specGroupId: number;
    key: string;
    label: LocalizedText;
    tooltip: LocalizedText;
    dataType: SpecDataType;
    unit: string | null;
    polarity: string;
    enumRankMap: Record<string, number>;
    scoringWeight: number;
    isKeySpec: boolean;
    isChartable: boolean;
    isFilterable: boolean;
    sortOrder: number;
}

export interface AdminRegionalPrice {
    id: number;
    currency: Currency;
    amountMinor: number;
    source: string;
}

export interface AdminVariant {
    id: number;
    slug: string;
    label: string;
    sku: string | null;
    gtin: string | null;
    isDefault: boolean;
    basePriceUsdCents: number;
    specOverrides: Record<string, unknown>;
    computedScores: Record<string, unknown>;
    overallScore: number | null;
    sortOrder: number;
    regionalPrices: AdminRegionalPrice[];
}

interface EditableRegionalPrice {
    currency: Currency;
    amount_minor: string;
    source: string;
}

interface VariantFormState {
    slug: string;
    label: string;
    sku: string;
    gtin: string;
    is_default: boolean;
    base_price_usd_cents: string;
    sort_order: string;
    spec_overrides_json: string;
    regional_prices: EditableRegionalPrice[];
}

function emptyVariantForm(sortOrder: number, isDefault: boolean): VariantFormState {
    return {
        slug: '',
        label: '',
        sku: '',
        gtin: '',
        is_default: isDefault,
        base_price_usd_cents: '0',
        sort_order: String(sortOrder),
        spec_overrides_json: '{}',
        regional_prices: [],
    };
}

function variantToForm(variant: AdminVariant): VariantFormState {
    return {
        slug: variant.slug,
        label: variant.label,
        sku: variant.sku ?? '',
        gtin: variant.gtin ?? '',
        is_default: variant.isDefault,
        base_price_usd_cents: String(variant.basePriceUsdCents),
        sort_order: String(variant.sortOrder),
        spec_overrides_json: JSON.stringify(variant.specOverrides ?? {}, null, 2),
        regional_prices: variant.regionalPrices.map((price) => ({
            currency: price.currency,
            amount_minor: String(price.amountMinor),
            source: price.source,
        })),
    };
}

export function ProductVariantsSection({
    productId,
    variants,
    specDefinitions,
}: {
    productId: number;
    variants: AdminVariant[];
    specDefinitions: AdminSpecDefinitionOption[];
}) {
    const [formOpen, setFormOpen] = useState(false);
    const [editingId, setEditingId] = useState<number | null>(null);
    const [state, setState] = useState<VariantFormState>(() =>
        emptyVariantForm(variants.length, variants.length === 0),
    );
    const [overrideKey, setOverrideKey] = useState('');
    const [overrideVal, setOverrideVal] = useState('');
    const [errors, setErrors] = useState<Record<string, string>>({});
    const [processing, setProcessing] = useState(false);

    const openCreate = () => {
        setEditingId(null);
        setState(emptyVariantForm(variants.length, variants.length === 0));
        setErrors({});
        setFormOpen(true);
    };

    const openEdit = (variant: AdminVariant) => {
        setEditingId(variant.id);
        setState(variantToForm(variant));
        setErrors({});
        setFormOpen(true);
    };

    const addOverridePair = () => {
        const key = overrideKey.trim();
        if (!key) return;
        let parsedCurrent: Record<string, unknown> = {};
        try {
            const candidate = JSON.parse(state.spec_overrides_json || '{}') as unknown;
            if (candidate && typeof candidate === 'object' && !Array.isArray(candidate)) {
                parsedCurrent = candidate as Record<string, unknown>;
            }
        } catch {
            setErrors((prev) => ({ ...prev, spec_overrides: 'Fix invalid JSON before adding an override.' }));
            return;
        }
        const def = specDefinitions.find((d) => d.key === key);
        let typedValue: unknown = overrideVal;
        if (def?.dataType === 'number') {
            typedValue = Number(overrideVal);
        } else if (def?.dataType === 'integer') {
            typedValue = Math.trunc(Number(overrideVal));
        } else if (def?.dataType === 'boolean') {
            typedValue = overrideVal.trim().toLowerCase() === 'true' || overrideVal.trim() === '1';
        } else if (def?.dataType === 'multi_enum') {
            typedValue = overrideVal
                .split(',')
                .map((s) => s.trim())
                .filter(Boolean);
        }
        parsedCurrent[key] = typedValue;
        setState((prev) => ({
            ...prev,
            spec_overrides_json: JSON.stringify(parsedCurrent, null, 2),
        }));
        setOverrideKey('');
        setOverrideVal('');
        setErrors((prev) => {
            const next = { ...prev };
            delete next.spec_overrides;
            return next;
        });
    };

    const addRegionalPriceRow = () => {
        const used = new Set(state.regional_prices.map((row) => row.currency));
        const nextCurrency = ADMIN_CURRENCIES.find((c) => !used.has(c)) ?? 'USD';
        setState((prev) => ({
            ...prev,
            regional_prices: [...prev.regional_prices, { currency: nextCurrency, amount_minor: '0', source: 'manual' }],
        }));
    };

    const handleSubmit = (event: FormEvent) => {
        event.preventDefault();
        let specOverrides: Record<string, unknown> = {};
        try {
            const raw = state.spec_overrides_json.trim();
            const parsed: unknown = raw ? JSON.parse(raw) : {};
            if (!parsed || typeof parsed !== 'object' || Array.isArray(parsed)) {
                setErrors({ spec_overrides: 'spec_overrides must be a JSON object.' });
                return;
            }
            specOverrides = parsed as Record<string, unknown>;
        } catch {
            setErrors({ spec_overrides: 'Invalid JSON object in spec_overrides.' });
            return;
        }

        const regionalPrices = state.regional_prices
            .filter((row) => row.amount_minor.trim() !== '')
            .map((row) => ({
                currency: row.currency,
                amount_minor: Math.max(0, Math.trunc(Number(row.amount_minor) || 0)),
                source: row.source.trim() || 'manual',
            }));

        const payload = {
            slug: state.slug.trim(),
            label: state.label.trim(),
            sku: state.sku.trim() ? state.sku.trim() : null,
            gtin: state.gtin.trim() ? state.gtin.trim() : null,
            is_default: state.is_default,
            base_price_usd_cents: Math.max(0, Math.trunc(Number(state.base_price_usd_cents) || 0)),
            sort_order: Math.trunc(Number(state.sort_order) || 0),
            spec_overrides: specOverrides,
            regional_prices: regionalPrices,
        };

        setProcessing(true);
        setErrors({});
        const options = {
            preserveScroll: true,
            onError: (errs: Record<string, string>) => setErrors(errs),
            onSuccess: () => {
                setFormOpen(false);
                setEditingId(null);
            },
            onFinish: () => setProcessing(false),
        };

        if (editingId !== null) {
            router.put(`/admin/products/${productId}/variants/${editingId}`, payload as never, options);
        } else {
            router.post(`/admin/products/${productId}/variants`, payload as never, options);
        }
    };

    return (
        <div className="space-y-4">
            <div className="flex flex-wrap items-center justify-between gap-2">
                <div>
                    <h2 className="font-mono text-xs font-semibold tracking-wider uppercase">
                        Variants & Regional Pricing ({variants.length})
                    </h2>
                    <p className="text-xs text-muted-foreground">
                        Override category specs per SKU and attach explicit regional prices in IDR, EUR, USD, JPY, SAR,
                        or AED.
                    </p>
                </div>
                <Button type="button" size="sm" onClick={openCreate} className="font-mono">
                    <Plus className="size-3.5" />
                    <span>Add Variant</span>
                </Button>
            </div>

            {formOpen && (
                <form onSubmit={handleSubmit} className="space-y-4 border border-border bg-card p-4">
                    <div className="flex items-center justify-between border-b border-border pb-3">
                        <span className="font-mono text-xs font-semibold tracking-wider uppercase">
                            {editingId !== null ? 'Edit Variant' : 'New Variant'}
                        </span>
                        <Button
                            type="button"
                            variant="ghost"
                            size="icon-xs"
                            onClick={() => {
                                setFormOpen(false);
                                setEditingId(null);
                            }}
                            aria-label="Close variant form"
                        >
                            <X className="size-4" />
                        </Button>
                    </div>

                    <div className="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-4">
                        <div className="space-y-1">
                            <Label htmlFor="var-label" className="font-mono text-[11px] uppercase">
                                Label
                            </Label>
                            <Input
                                id="var-label"
                                required
                                value={state.label}
                                placeholder="256GB / 12GB"
                                onChange={(event) => {
                                    const label = event.target.value;
                                    setState((prev) => ({
                                        ...prev,
                                        label,
                                        slug: editingId === null && !prev.slug ? slugify(label) : prev.slug,
                                    }));
                                }}
                            />
                            <FieldError message={errors.label} />
                        </div>

                        <div className="space-y-1">
                            <Label htmlFor="var-slug" className="font-mono text-[11px] uppercase">
                                Slug
                            </Label>
                            <Input
                                id="var-slug"
                                required
                                value={state.slug}
                                placeholder="256gb-obsidian"
                                onChange={(event) => setState((prev) => ({ ...prev, slug: event.target.value }))}
                                className="font-mono"
                            />
                            <FieldError message={errors.slug} />
                        </div>

                        <div className="space-y-1">
                            <Label htmlFor="var-sku" className="font-mono text-[11px] uppercase">
                                SKU
                            </Label>
                            <Input
                                id="var-sku"
                                value={state.sku}
                                onChange={(event) => setState((prev) => ({ ...prev, sku: event.target.value }))}
                                className="font-mono"
                            />
                            <FieldError message={errors.sku} />
                        </div>

                        <div className="space-y-1">
                            <Label htmlFor="var-gtin" className="font-mono text-[11px] uppercase">
                                GTIN
                            </Label>
                            <Input
                                id="var-gtin"
                                value={state.gtin}
                                onChange={(event) => setState((prev) => ({ ...prev, gtin: event.target.value }))}
                                className="font-mono"
                            />
                            <FieldError message={errors.gtin} />
                        </div>
                    </div>

                    <div className="grid grid-cols-1 gap-4 sm:grid-cols-3">
                        <div className="space-y-1">
                            <Label htmlFor="var-price" className="font-mono text-[11px] uppercase">
                                Base Price (USD Cents)
                            </Label>
                            <Input
                                id="var-price"
                                type="number"
                                min={0}
                                step={1}
                                value={state.base_price_usd_cents}
                                onChange={(event) =>
                                    setState((prev) => ({ ...prev, base_price_usd_cents: event.target.value }))
                                }
                                className="font-mono"
                            />
                            <p className="font-mono text-[10px] text-muted-foreground">
                                Preview: {formatUsdCents(Number(state.base_price_usd_cents) || 0)}
                            </p>
                            <FieldError message={errors.base_price_usd_cents} />
                        </div>

                        <div className="space-y-1">
                            <Label htmlFor="var-sort" className="font-mono text-[11px] uppercase">
                                Sort Order
                            </Label>
                            <Input
                                id="var-sort"
                                type="number"
                                step={1}
                                value={state.sort_order}
                                onChange={(event) => setState((prev) => ({ ...prev, sort_order: event.target.value }))}
                                className="font-mono"
                            />
                        </div>

                        <div className="flex items-end pb-1.5">
                            <label className="flex cursor-pointer items-center gap-2.5">
                                <Switch
                                    checked={state.is_default}
                                    onCheckedChange={(checked) =>
                                        setState((prev) => ({ ...prev, is_default: checked }))
                                    }
                                />
                                <span className="font-mono text-xs uppercase">Default variant</span>
                            </label>
                        </div>
                    </div>

                    <div className="space-y-2 border-t border-border pt-3">
                        <div className="flex flex-wrap items-end gap-2">
                            <div className="min-w-48 flex-1 space-y-1">
                                <Label htmlFor="override-key" className="font-mono text-[10px] uppercase">
                                    Quick Add Spec Override
                                </Label>
                                <select
                                    id="override-key"
                                    value={overrideKey}
                                    onChange={(event) => setOverrideKey(event.target.value)}
                                    className="h-8 w-full rounded-none border border-input bg-background px-2 font-mono text-xs"
                                >
                                    <option value="">Select spec key...</option>
                                    {specDefinitions.map((def) => (
                                        <option key={def.key} value={def.key}>
                                            {localizedDisplay(def.label, def.key)} ({def.key} · {def.dataType})
                                        </option>
                                    ))}
                                </select>
                            </div>
                            <div className="min-w-40 flex-1 space-y-1">
                                <Label htmlFor="override-val" className="font-mono text-[10px] uppercase">
                                    Value
                                </Label>
                                <Input
                                    id="override-val"
                                    value={overrideVal}
                                    placeholder="e.g. 512 or true"
                                    onChange={(event) => setOverrideVal(event.target.value)}
                                    className="font-mono"
                                />
                            </div>
                            <Button type="button" variant="outline" size="sm" onClick={addOverridePair}>
                                Add Override
                            </Button>
                        </div>
                        <JsonObjectEditor
                            id="var-overrides"
                            label="Spec Overrides (JSON Object)"
                            value={state.spec_overrides_json}
                            onChange={(next) => setState((prev) => ({ ...prev, spec_overrides_json: next }))}
                            error={errors.spec_overrides}
                        />
                    </div>

                    <div className="space-y-2 border-t border-border pt-3">
                        <div className="flex items-center justify-between">
                            <span className="font-mono text-[11px] font-semibold tracking-wider uppercase">
                                Regional Prices
                            </span>
                            <Button type="button" variant="outline" size="xs" onClick={addRegionalPriceRow}>
                                <Plus className="size-3" />
                                <span>Add Currency Price</span>
                            </Button>
                        </div>
                        {state.regional_prices.length === 0 ? (
                            <p className="font-mono text-[11px] text-muted-foreground">
                                No manual regional price overrides. Public prices will convert from USD using cached FX
                                rates.
                            </p>
                        ) : (
                            <div className="space-y-2">
                                {state.regional_prices.map((row, index) => (
                                    <div key={`${row.currency}-${index}`} className="grid grid-cols-12 items-end gap-2">
                                        <div className="col-span-3 space-y-1">
                                            <Label className="font-mono text-[10px] uppercase">Currency</Label>
                                            <select
                                                value={row.currency}
                                                onChange={(event) => {
                                                    const currency = event.target.value as Currency;
                                                    setState((prev) => ({
                                                        ...prev,
                                                        regional_prices: prev.regional_prices.map((item, i) =>
                                                            i === index ? { ...item, currency } : item,
                                                        ),
                                                    }));
                                                }}
                                                className="h-8 w-full rounded-none border border-input bg-background px-2 font-mono text-xs"
                                            >
                                                {ADMIN_CURRENCIES.map((cur) => (
                                                    <option key={cur} value={cur}>
                                                        {cur}
                                                    </option>
                                                ))}
                                            </select>
                                        </div>
                                        <div className="col-span-4 space-y-1">
                                            <Label className="font-mono text-[10px] uppercase">
                                                Amount ({formatMinorHint(row.currency)})
                                            </Label>
                                            <Input
                                                type="number"
                                                min={0}
                                                step={1}
                                                value={row.amount_minor}
                                                onChange={(event) => {
                                                    const amount_minor = event.target.value;
                                                    setState((prev) => ({
                                                        ...prev,
                                                        regional_prices: prev.regional_prices.map((item, i) =>
                                                            i === index ? { ...item, amount_minor } : item,
                                                        ),
                                                    }));
                                                }}
                                                className="font-mono"
                                            />
                                        </div>
                                        <div className="col-span-4 space-y-1">
                                            <Label className="font-mono text-[10px] uppercase">Source</Label>
                                            <Input
                                                value={row.source}
                                                onChange={(event) => {
                                                    const source = event.target.value;
                                                    setState((prev) => ({
                                                        ...prev,
                                                        regional_prices: prev.regional_prices.map((item, i) =>
                                                            i === index ? { ...item, source } : item,
                                                        ),
                                                    }));
                                                }}
                                                className="font-mono"
                                            />
                                        </div>
                                        <div className="col-span-1">
                                            <Button
                                                type="button"
                                                variant="ghost"
                                                size="icon-sm"
                                                aria-label="Remove regional price"
                                                onClick={() =>
                                                    setState((prev) => ({
                                                        ...prev,
                                                        regional_prices: prev.regional_prices.filter(
                                                            (_, i) => i !== index,
                                                        ),
                                                    }))
                                                }
                                            >
                                                <X className="size-3.5" />
                                            </Button>
                                        </div>
                                    </div>
                                ))}
                            </div>
                        )}
                    </div>

                    <div className="flex items-center justify-end gap-2 border-t border-border pt-3">
                        <Button
                            type="button"
                            variant="outline"
                            size="sm"
                            onClick={() => {
                                setFormOpen(false);
                                setEditingId(null);
                            }}
                        >
                            Cancel
                        </Button>
                        <Button type="submit" size="sm" disabled={processing} className="font-mono">
                            {processing ? 'Saving...' : editingId !== null ? 'Update Variant' : 'Create Variant'}
                        </Button>
                    </div>
                </form>
            )}

            <div className="border border-border bg-card">
                {variants.length === 0 ? (
                    <p className="p-6 font-mono text-xs text-muted-foreground">
                        No variants yet. Add at least one SKU.
                    </p>
                ) : (
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead>Variant</TableHead>
                                <TableHead>USD Base</TableHead>
                                <TableHead>Regional</TableHead>
                                <TableHead>Overrides</TableHead>
                                <TableHead>Score</TableHead>
                                <TableHead className="text-end">Actions</TableHead>
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            {variants.map((variant) => (
                                <TableRow key={variant.id}>
                                    <TableCell className="whitespace-normal">
                                        <div className="flex flex-wrap items-center gap-1.5">
                                            <span className="font-medium text-foreground">{variant.label}</span>
                                            {variant.isDefault && (
                                                <Badge variant="default" className="font-mono text-[9px] uppercase">
                                                    Default
                                                </Badge>
                                            )}
                                        </div>
                                        <div className="font-mono text-[10px] text-muted-foreground">
                                            {variant.slug}
                                            {variant.sku ? ` · SKU ${variant.sku}` : ''}
                                        </div>
                                    </TableCell>
                                    <TableCell className="font-mono text-xs">
                                        {formatUsdCents(variant.basePriceUsdCents)}
                                    </TableCell>
                                    <TableCell className="whitespace-normal font-mono text-[11px] text-muted-foreground">
                                        {variant.regionalPrices.length === 0
                                            ? '—'
                                            : variant.regionalPrices
                                                  .map((price) => `${price.currency} ${price.amountMinor}`)
                                                  .join(', ')}
                                    </TableCell>
                                    <TableCell className="whitespace-normal font-mono text-[11px] text-muted-foreground">
                                        {Object.keys(variant.specOverrides ?? {}).length === 0
                                            ? '—'
                                            : Object.keys(variant.specOverrides).join(', ')}
                                    </TableCell>
                                    <TableCell className="font-mono text-xs">
                                        {typeof variant.overallScore === 'number'
                                            ? variant.overallScore.toFixed(1)
                                            : '—'}
                                    </TableCell>
                                    <TableCell className="text-end">
                                        <div className="inline-flex items-center gap-1">
                                            <Button
                                                type="button"
                                                variant="outline"
                                                size="xs"
                                                onClick={() => openEdit(variant)}
                                            >
                                                <Pencil className="size-3" />
                                                <span>Edit</span>
                                            </Button>
                                            <ConfirmDeleteButton
                                                url={`/admin/products/${productId}/variants/${variant.id}`}
                                            />
                                        </div>
                                    </TableCell>
                                </TableRow>
                            ))}
                        </TableBody>
                    </Table>
                )}
            </div>
        </div>
    );
}

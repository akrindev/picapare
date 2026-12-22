import { Head, Link, router } from '@inertiajs/react';
import { ArrowLeft, ArrowUpRight, Lock, Plus, X } from 'lucide-react';
import { type FormEvent, useMemo, useState } from 'react';
import { ProductBenchmarksSection, type AdminBenchmark } from '@/components/admin/ProductBenchmarksSection';
import { ProductImagesSection, type AdminProductImage } from '@/components/admin/ProductImagesSection';
import { ProductReviewsSection, type AdminProductReview } from '@/components/admin/ProductReviewsSection';
import {
    ProductVariantsSection,
    type AdminSpecDefinitionOption,
    type AdminVariant,
} from '@/components/admin/ProductVariantsSection';
import {
    ConfirmDeleteButton,
    emptyLocalizedText,
    FieldError,
    LocalizedField,
    localizedDisplay,
    slugify,
    toEditableLocalizedText,
    type AdminBaseProps,
    type EditableLocalizedText,
} from '@/components/admin/shared';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { AdminLayout } from '@/layouts/AdminLayout';
import type { LocalizedText } from '@/types/picapare';

interface SpecGroupOption {
    id: number;
    slug: string;
    name: LocalizedText;
    scoreWeight: number;
    sortOrder: number;
}

interface CategoryOption {
    id: number;
    slug: string;
    name: LocalizedText;
    nameEn: string;
    specGroups: SpecGroupOption[];
    specDefinitions: AdminSpecDefinitionOption[];
}

interface BrandOption {
    id: number;
    slug: string;
    name: string;
}

interface AdminProductRecord {
    id: number;
    categoryId: number;
    categorySlug: string;
    brandId: number;
    brandSlug: string;
    brandName: string;
    slug: string;
    canonicalKey: string;
    gtin: string | null;
    modelCode: string;
    name: string;
    summary: LocalizedText;
    releaseDate: string | null;
    status: 'draft' | 'published' | 'archived';
    baseSpecs: Record<string, unknown>;
    specProvenance: Record<string, string>;
    lockedFields: string[];
    computedScores: Record<string, unknown>;
    overallScore: number | null;
    dataCompleteness: number;
}

interface ProductFormProps extends AdminBaseProps {
    mode: 'create' | 'edit';
    product: AdminProductRecord | null;
    variants: AdminVariant[];
    images: AdminProductImage[];
    reviews: AdminProductReview[];
    benchmarks: AdminBenchmark[];
    categories: CategoryOption[];
    brands: BrandOption[];
}

const PROVENANCE_PRESETS = ['manual', 'manufacturer', 'eprel', 'structured_feed', 'benchmark'];

function specScalarToString(value: unknown): string {
    if (typeof value === 'string' || typeof value === 'number' || typeof value === 'boolean') {
        return String(value);
    }
    return '';
}

function MultiEnumEditor({
    def,
    value,
    onChange,
}: {
    def: AdminSpecDefinitionOption;
    value: string[];
    onChange: (next: string[]) => void;
}) {
    const [customValue, setCustomValue] = useState('');
    const knownOptions = Object.keys(def.enumRankMap ?? {});
    const mergedOptions = Array.from(new Set([...knownOptions, ...value]));

    const toggle = (item: string) => {
        if (value.includes(item)) {
            onChange(value.filter((entry) => entry !== item));
        } else {
            onChange([...value, item]);
        }
    };

    const addCustom = () => {
        const trimmed = customValue.trim();
        if (!trimmed) return;
        if (!value.includes(trimmed)) onChange([...value, trimmed]);
        setCustomValue('');
    };

    return (
        <div className="space-y-2">
            {mergedOptions.length > 0 && (
                <div className="flex flex-wrap gap-1.5">
                    {mergedOptions.map((opt) => {
                        const selected = value.includes(opt);
                        return (
                            <button
                                key={opt}
                                type="button"
                                onClick={() => toggle(opt)}
                                className={`border px-2 py-1 font-mono text-[11px] transition-colors ${
                                    selected
                                        ? 'border-primary bg-primary text-primary-foreground'
                                        : 'border-border bg-background text-muted-foreground hover:text-foreground'
                                }`}
                            >
                                {opt}
                            </button>
                        );
                    })}
                </div>
            )}
            <div className="flex gap-1.5">
                <Input
                    value={customValue}
                    placeholder="Add custom value..."
                    onChange={(event) => setCustomValue(event.target.value)}
                    onKeyDown={(event) => {
                        if (event.key === 'Enter') {
                            event.preventDefault();
                            addCustom();
                        }
                    }}
                    className="h-7 text-xs"
                />
                <Button type="button" variant="outline" size="xs" onClick={addCustom}>
                    <Plus className="size-3" />
                </Button>
            </div>
        </div>
    );
}

export default function AdminProductForm({
    mode,
    product,
    variants,
    images,
    reviews,
    benchmarks,
    categories,
    brands,
    locale,
}: ProductFormProps) {
    const isEdit = mode === 'edit' && product !== null;

    const [name, setName] = useState(product?.name ?? '');
    const [slug, setSlug] = useState(product?.slug ?? '');
    const [categorySlug, setCategorySlug] = useState(product?.categorySlug ?? categories[0]?.slug ?? '');
    const [brandSlug, setBrandSlug] = useState(product?.brandSlug ?? '');
    const [brandName, setBrandName] = useState(product?.brandName ?? '');
    const [canonicalKey, setCanonicalKey] = useState(product?.canonicalKey ?? '');
    const [modelCode, setModelCode] = useState(product?.modelCode ?? '');
    const [gtin, setGtin] = useState(product?.gtin ?? '');
    const [releaseDate, setReleaseDate] = useState(product?.releaseDate ?? '');
    const [status, setStatus] = useState<'draft' | 'published' | 'archived'>(product?.status ?? 'draft');
    const [summary, setSummary] = useState<EditableLocalizedText>(() =>
        product ? toEditableLocalizedText(product.summary) : emptyLocalizedText(),
    );
    const [baseSpecs, setBaseSpecs] = useState<Record<string, unknown>>(() => ({
        ...product?.baseSpecs,
    }));
    const [specProvenance, setSpecProvenance] = useState<Record<string, string>>(() => ({
        ...product?.specProvenance,
    }));
    const [errors, setErrors] = useState<Record<string, string>>({});
    const [processing, setProcessing] = useState(false);

    const selectedCategory = useMemo(
        () => categories.find((cat) => cat.slug === categorySlug) ?? categories[0] ?? null,
        [categories, categorySlug],
    );

    const groupedSpecs = useMemo(() => {
        if (!selectedCategory) return [];
        const defs = selectedCategory.specDefinitions;
        const groups = selectedCategory.specGroups.map((group) => ({
            id: group.id,
            name: localizedDisplay(group.name, group.slug),
            scoreWeight: group.scoreWeight,
            definitions: defs.filter((def) => def.specGroupId === group.id),
        }));
        const knownIds = new Set(selectedCategory.specGroups.map((g) => g.id));
        const ungrouped = defs.filter((def) => !knownIds.has(def.specGroupId));
        if (ungrouped.length > 0) {
            groups.push({ id: -1, name: 'Other Specs', scoreWeight: 0, definitions: ungrouped });
        }
        return groups.filter((group) => group.definitions.length > 0);
    }, [selectedCategory]);

    const lockedSet = useMemo(() => new Set(product?.lockedFields ?? []), [product?.lockedFields]);

    const setSpecValue = (key: string, nextValue: unknown) => {
        setBaseSpecs((prev) => ({ ...prev, [key]: nextValue }));
    };

    const setProvenanceValue = (key: string, prov: string) => {
        setSpecProvenance((prev) => {
            const next = { ...prev };
            if (!prov.trim()) {
                delete next[key];
            } else {
                next[key] = prov.trim();
            }
            return next;
        });
    };

    const handleBrandPreset = (chosenSlug: string) => {
        setBrandSlug(chosenSlug);
        const match = brands.find((b) => b.slug === chosenSlug);
        if (match) setBrandName(match.name);
    };

    const buildNormalizedSpecs = (): Record<string, unknown> => {
        if (!selectedCategory) return {};
        const result: Record<string, unknown> = {};
        for (const def of selectedCategory.specDefinitions) {
            const raw = baseSpecs[def.key];
            if (raw === undefined || raw === null || raw === '') {
                if (isEdit && Object.prototype.hasOwnProperty.call(product.baseSpecs ?? {}, def.key)) {
                    result[def.key] = null;
                }
                continue;
            }
            if (def.dataType === 'number') {
                const n = Number(raw);
                if (Number.isFinite(n)) result[def.key] = n;
            } else if (def.dataType === 'integer') {
                const n = Number(raw);
                if (Number.isFinite(n)) result[def.key] = Math.trunc(n);
            } else if (def.dataType === 'boolean') {
                result[def.key] = Boolean(raw);
            } else if (def.dataType === 'multi_enum') {
                const list = Array.isArray(raw) ? raw.filter((v): v is string => typeof v === 'string') : [];
                result[def.key] = list.length > 0 ? list : null;
            } else {
                result[def.key] = specScalarToString(raw);
            }
        }
        return result;
    };

    const handleSaveProduct = (event: FormEvent) => {
        event.preventDefault();
        setProcessing(true);
        setErrors({});

        const normalizedSpecs = buildNormalizedSpecs();
        const normalizedProvenance: Record<string, string> = {};
        for (const [k, v] of Object.entries(specProvenance)) {
            if (v && v.trim()) normalizedProvenance[k] = v.trim();
        }

        const payload = {
            category_slug: categorySlug,
            brand_slug: brandSlug.trim(),
            brand_name: brandName.trim() ? brandName.trim() : null,
            slug: slug.trim() ? slug.trim() : null,
            canonical_key: canonicalKey.trim(),
            gtin: gtin.trim() ? gtin.trim() : null,
            model_code: modelCode.trim(),
            name: name.trim(),
            summary,
            release_date: releaseDate.trim() ? releaseDate.trim() : null,
            status,
            base_specs: normalizedSpecs,
            spec_provenance: normalizedProvenance,
        };

        const options = {
            preserveScroll: true,
            onError: (errs: Record<string, string>) => setErrors(errs),
            onFinish: () => setProcessing(false),
        };

        if (isEdit) {
            router.put(`/admin/products/${product.id}`, payload as never, options);
        } else {
            router.post('/admin/products', payload as never, options);
        }
    };

    const renderSpecControl = (def: AdminSpecDefinitionOption) => {
        const value = baseSpecs[def.key];
        const enumKeys = Object.entries(def.enumRankMap ?? {})
            .sort((a, b) => b[1] - a[1])
            .map(([k]) => k);

        if (def.dataType === 'boolean') {
            const selectVal = value === true ? 'true' : value === false ? 'false' : '';
            return (
                <select
                    id={`spec-${def.key}`}
                    value={selectVal}
                    onChange={(event) => {
                        const raw = event.target.value;
                        setSpecValue(def.key, raw === '' ? null : raw === 'true');
                    }}
                    className="h-8 w-full rounded-none border border-input bg-background px-2 font-mono text-xs"
                >
                    <option value="">— Unset —</option>
                    <option value="true">Yes (true)</option>
                    <option value="false">No (false)</option>
                </select>
            );
        }

        if (def.dataType === 'enum' && enumKeys.length > 0) {
            const strVal = typeof value === 'string' ? value : '';
            const options = strVal && !enumKeys.includes(strVal) ? [strVal, ...enumKeys] : enumKeys;
            return (
                <select
                    id={`spec-${def.key}`}
                    value={strVal}
                    onChange={(event) => setSpecValue(def.key, event.target.value || null)}
                    className="h-8 w-full rounded-none border border-input bg-background px-2 font-mono text-xs"
                >
                    <option value="">— Unset —</option>
                    {options.map((opt) => (
                        <option key={opt} value={opt}>
                            {opt}
                        </option>
                    ))}
                </select>
            );
        }

        if (def.dataType === 'multi_enum') {
            const arrVal = Array.isArray(value) ? value.filter((item): item is string => typeof item === 'string') : [];
            return <MultiEnumEditor def={def} value={arrVal} onChange={(next) => setSpecValue(def.key, next)} />;
        }

        if (def.dataType === 'number' || def.dataType === 'integer') {
            return (
                <div className="flex items-center">
                    <Input
                        id={`spec-${def.key}`}
                        type="number"
                        step={def.dataType === 'integer' ? '1' : 'any'}
                        value={specScalarToString(value)}
                        onChange={(event) => {
                            const raw = event.target.value;
                            if (raw === '') {
                                setSpecValue(def.key, null);
                            } else {
                                const parsed = Number(raw);
                                setSpecValue(def.key, Number.isFinite(parsed) ? parsed : raw);
                            }
                        }}
                        className="font-mono"
                    />
                    {def.unit && (
                        <span className="flex h-8 shrink-0 items-center border border-s-0 border-input bg-muted px-2 font-mono text-[11px] text-muted-foreground">
                            {def.unit}
                        </span>
                    )}
                </div>
            );
        }

        return (
            <div className="flex items-center">
                <Input
                    id={`spec-${def.key}`}
                    value={specScalarToString(value)}
                    onChange={(event) => setSpecValue(def.key, event.target.value || null)}
                />
                {def.unit && (
                    <span className="flex h-8 shrink-0 items-center border border-s-0 border-input bg-muted px-2 font-mono text-[11px] text-muted-foreground">
                        {def.unit}
                    </span>
                )}
            </div>
        );
    };

    const pageTitle = isEdit ? `Edit: ${product.name}` : 'Create Product';

    return (
        <AdminLayout
            title={pageTitle}
            subtitle={isEdit ? `${product.canonicalKey} · ${product.categorySlug}` : 'New catalog product record'}
            actions={
                <>
                    <Button render={<Link href="/admin/products" />} variant="outline" size="sm" className="font-mono">
                        <ArrowLeft className="size-3.5 rtl-mirror" />
                        <span>Products</span>
                    </Button>
                    {isEdit && product.status === 'published' && (
                        <Button
                            render={<Link href={`/${locale}/p/${product.slug}`} />}
                            variant="outline"
                            size="sm"
                            className="font-mono"
                        >
                            <span>View Live</span>
                            <ArrowUpRight className="size-3.5" />
                        </Button>
                    )}
                    {isEdit && <ConfirmDeleteButton url={`/admin/products/${product.id}`} size="sm" />}
                </>
            }
        >
            <Head title={`${pageTitle} — PICAPARE Admin`} />

            {isEdit && (
                <div className="mb-4 grid grid-cols-2 gap-px border border-border bg-border sm:grid-cols-4">
                    <div className="bg-card p-3">
                        <div className="font-mono text-[10px] tracking-widest text-muted-foreground uppercase">
                            Overall Score
                        </div>
                        <div className="mt-1 font-mono text-xl font-semibold">
                            {typeof product.overallScore === 'number' ? product.overallScore.toFixed(1) : '—'}
                        </div>
                    </div>
                    <div className="bg-card p-3">
                        <div className="font-mono text-[10px] tracking-widest text-muted-foreground uppercase">
                            Completeness
                        </div>
                        <div className="mt-1 font-mono text-xl font-semibold">
                            {Math.round(Math.max(0, Math.min(100, product.dataCompleteness || 0)))}%
                        </div>
                    </div>
                    <div className="bg-card p-3">
                        <div className="font-mono text-[10px] tracking-widest text-muted-foreground uppercase">
                            Media / Variants
                        </div>
                        <div className="mt-1 font-mono text-xl font-semibold">
                            {images.length} / {variants.length}
                        </div>
                    </div>
                    <div className="bg-card p-3">
                        <div className="font-mono text-[10px] tracking-widest text-muted-foreground uppercase">
                            Reviews / Bench
                        </div>
                        <div className="mt-1 font-mono text-xl font-semibold">
                            {reviews.length} / {benchmarks.length}
                        </div>
                    </div>
                </div>
            )}

            <Tabs defaultValue="core" className="space-y-4">
                <TabsList className="h-auto w-full flex-wrap justify-start gap-px border border-border bg-border p-0">
                    <TabsTrigger
                        value="core"
                        className="flex-none bg-card px-4 py-2.5 font-mono text-xs tracking-wider uppercase data-active:bg-foreground data-active:text-background"
                    >
                        Core & Specs
                    </TabsTrigger>
                    <TabsTrigger
                        value="variants"
                        disabled={!isEdit}
                        className="flex-none bg-card px-4 py-2.5 font-mono text-xs tracking-wider uppercase data-active:bg-foreground data-active:text-background"
                    >
                        Variants ({variants.length})
                    </TabsTrigger>
                    <TabsTrigger
                        value="images"
                        disabled={!isEdit}
                        className="flex-none bg-card px-4 py-2.5 font-mono text-xs tracking-wider uppercase data-active:bg-foreground data-active:text-background"
                    >
                        Images ({images.length})
                    </TabsTrigger>
                    <TabsTrigger
                        value="reviews"
                        disabled={!isEdit}
                        className="flex-none bg-card px-4 py-2.5 font-mono text-xs tracking-wider uppercase data-active:bg-foreground data-active:text-background"
                    >
                        Reviews ({reviews.length})
                    </TabsTrigger>
                    <TabsTrigger
                        value="benchmarks"
                        disabled={!isEdit}
                        className="flex-none bg-card px-4 py-2.5 font-mono text-xs tracking-wider uppercase data-active:bg-foreground data-active:text-background"
                    >
                        Benchmarks ({benchmarks.length})
                    </TabsTrigger>
                </TabsList>

                {!isEdit && (
                    <p className="border border-border border-s-2 border-s-primary bg-card px-4 py-2.5 font-mono text-xs text-muted-foreground">
                        Save the product first to manage variants, upload/mirror S3 images, search reviews, and record
                        benchmarks.
                    </p>
                )}

                <TabsContent value="core">
                    <form onSubmit={handleSaveProduct} className="space-y-6">
                        <section className="space-y-4 border border-border bg-card p-5">
                            <div className="flex flex-wrap items-center justify-between gap-2 border-b border-border pb-3">
                                <h2 className="font-mono text-xs font-semibold tracking-wider uppercase">
                                    Core Product Record
                                </h2>
                                {isEdit && product.lockedFields.length > 0 && (
                                    <div className="flex flex-wrap items-center gap-1">
                                        <span className="inline-flex items-center gap-1 font-mono text-[10px] text-muted-foreground uppercase">
                                            <Lock className="size-3" />
                                            Locked:
                                        </span>
                                        {product.lockedFields.slice(0, 6).map((field) => (
                                            <Badge key={field} variant="outline" className="font-mono text-[9px]">
                                                {field}
                                            </Badge>
                                        ))}
                                        {product.lockedFields.length > 6 && (
                                            <Badge variant="outline" className="font-mono text-[9px]">
                                                +{product.lockedFields.length - 6}
                                            </Badge>
                                        )}
                                    </div>
                                )}
                            </div>

                            <div className="grid grid-cols-1 gap-4 md:grid-cols-2 lg:grid-cols-3">
                                <div className="space-y-1">
                                    <Label htmlFor="prod-name" className="font-mono text-[11px] uppercase">
                                        Name *
                                    </Label>
                                    <Input
                                        id="prod-name"
                                        required
                                        value={name}
                                        onChange={(event) => {
                                            const next = event.target.value;
                                            setName(next);
                                            if (!isEdit && !slug) setSlug(slugify(next));
                                        }}
                                        placeholder="Galaxy S25 Ultra"
                                    />
                                    <FieldError message={errors.name} />
                                </div>

                                <div className="space-y-1">
                                    <Label htmlFor="prod-slug" className="font-mono text-[11px] uppercase">
                                        Slug
                                    </Label>
                                    <Input
                                        id="prod-slug"
                                        value={slug}
                                        onChange={(event) => setSlug(event.target.value)}
                                        placeholder="galaxy-s25-ultra"
                                        className="font-mono"
                                    />
                                    <FieldError message={errors.slug} />
                                </div>

                                <div className="space-y-1">
                                    <Label htmlFor="prod-category" className="font-mono text-[11px] uppercase">
                                        Category *
                                    </Label>
                                    <select
                                        id="prod-category"
                                        required
                                        value={categorySlug}
                                        onChange={(event) => setCategorySlug(event.target.value)}
                                        className="h-8 w-full rounded-none border border-input bg-background px-2 font-mono text-xs"
                                    >
                                        {categories.map((cat) => (
                                            <option key={cat.slug} value={cat.slug}>
                                                {cat.nameEn} ({cat.slug})
                                            </option>
                                        ))}
                                    </select>
                                    <FieldError message={errors.category_slug} />
                                </div>

                                <div className="space-y-1">
                                    <Label htmlFor="prod-brand-select" className="font-mono text-[11px] uppercase">
                                        Existing Brand Preset
                                    </Label>
                                    <select
                                        id="prod-brand-select"
                                        value={brands.some((b) => b.slug === brandSlug) ? brandSlug : ''}
                                        onChange={(event) => {
                                            if (event.target.value) handleBrandPreset(event.target.value);
                                        }}
                                        className="h-8 w-full rounded-none border border-input bg-background px-2 font-mono text-xs"
                                    >
                                        <option value="">Choose or enter brand below...</option>
                                        {brands.map((brand) => (
                                            <option key={brand.slug} value={brand.slug}>
                                                {brand.name} ({brand.slug})
                                            </option>
                                        ))}
                                    </select>
                                </div>

                                <div className="space-y-1">
                                    <Label htmlFor="prod-brand-slug" className="font-mono text-[11px] uppercase">
                                        Brand Slug *
                                    </Label>
                                    <Input
                                        id="prod-brand-slug"
                                        required
                                        value={brandSlug}
                                        onChange={(event) => setBrandSlug(event.target.value)}
                                        placeholder="samsung"
                                        className="font-mono"
                                    />
                                    <FieldError message={errors.brand_slug} />
                                </div>

                                <div className="space-y-1">
                                    <Label htmlFor="prod-brand-name" className="font-mono text-[11px] uppercase">
                                        Brand Display Name
                                    </Label>
                                    <Input
                                        id="prod-brand-name"
                                        value={brandName}
                                        onChange={(event) => setBrandName(event.target.value)}
                                        placeholder="Samsung"
                                    />
                                    <FieldError message={errors.brand_name} />
                                </div>

                                <div className="space-y-1">
                                    <Label htmlFor="prod-canonical" className="font-mono text-[11px] uppercase">
                                        Canonical Key *
                                    </Label>
                                    <Input
                                        id="prod-canonical"
                                        required
                                        disabled={isEdit}
                                        value={canonicalKey}
                                        onChange={(event) => setCanonicalKey(event.target.value)}
                                        placeholder="samsung:sm-s938b"
                                        className="font-mono"
                                    />
                                    {isEdit && (
                                        <p className="text-[10px] text-muted-foreground">
                                            Canonical key is immutable after creation.
                                        </p>
                                    )}
                                    <FieldError message={errors.canonical_key} />
                                </div>

                                <div className="space-y-1">
                                    <Label htmlFor="prod-model" className="font-mono text-[11px] uppercase">
                                        Model Code *
                                    </Label>
                                    <Input
                                        id="prod-model"
                                        required
                                        value={modelCode}
                                        onChange={(event) => setModelCode(event.target.value)}
                                        placeholder="SM-S938B"
                                        className="font-mono"
                                    />
                                    <FieldError message={errors.model_code} />
                                </div>

                                <div className="space-y-1">
                                    <Label htmlFor="prod-gtin" className="font-mono text-[11px] uppercase">
                                        GTIN (EAN/UPC)
                                    </Label>
                                    <div className="flex gap-1">
                                        <Input
                                            id="prod-gtin"
                                            value={gtin}
                                            onChange={(event) => setGtin(event.target.value)}
                                            placeholder="0887276899001"
                                            className="font-mono"
                                        />
                                        {gtin && (
                                            <Button
                                                type="button"
                                                variant="outline"
                                                size="icon"
                                                onClick={() => setGtin('')}
                                                aria-label="Clear GTIN"
                                            >
                                                <X className="size-3.5" />
                                            </Button>
                                        )}
                                    </div>
                                    <FieldError message={errors.gtin} />
                                </div>

                                <div className="space-y-1">
                                    <Label htmlFor="prod-release" className="font-mono text-[11px] uppercase">
                                        Release Date
                                    </Label>
                                    <div className="flex gap-1">
                                        <Input
                                            id="prod-release"
                                            type="date"
                                            value={releaseDate}
                                            onChange={(event) => setReleaseDate(event.target.value)}
                                            className="font-mono"
                                        />
                                        {releaseDate && (
                                            <Button
                                                type="button"
                                                variant="outline"
                                                size="icon"
                                                onClick={() => setReleaseDate('')}
                                                aria-label="Clear release date"
                                            >
                                                <X className="size-3.5" />
                                            </Button>
                                        )}
                                    </div>
                                    <FieldError message={errors.release_date} />
                                </div>

                                <div className="space-y-1">
                                    <Label htmlFor="prod-status" className="font-mono text-[11px] uppercase">
                                        Status
                                    </Label>
                                    <select
                                        id="prod-status"
                                        value={status}
                                        onChange={(event) =>
                                            setStatus(event.target.value as 'draft' | 'published' | 'archived')
                                        }
                                        className="h-8 w-full rounded-none border border-input bg-background px-2 font-mono text-xs uppercase"
                                    >
                                        <option value="draft">Draft</option>
                                        <option value="published">Published</option>
                                        <option value="archived">Archived</option>
                                    </select>
                                    {status === 'published' && images.length === 0 && (
                                        <p className="font-mono text-[10px] text-destructive">
                                            Warning: publishing requires at least one uploaded or mirrored image.
                                        </p>
                                    )}
                                    <FieldError message={errors.status} />
                                </div>
                            </div>

                            <LocalizedField
                                idPrefix="prod-summary"
                                label="Summary"
                                value={summary}
                                onChange={setSummary}
                                multiline
                                placeholder="Concise technical overview"
                            />
                        </section>

                        <section className="space-y-4 border border-border bg-card p-5">
                            <div className="border-b border-border pb-3">
                                <h2 className="font-mono text-xs font-semibold tracking-wider uppercase">
                                    Dynamic Specs — {selectedCategory?.nameEn ?? 'Select category'}
                                </h2>
                                <p className="text-xs text-muted-foreground">
                                    Generated from category spec definitions. Empty fields clear values; edited specs
                                    lock against automated ingestion overwrites.
                                </p>
                                <FieldError message={errors.base_specs} />
                            </div>

                            {groupedSpecs.length === 0 ? (
                                <p className="py-4 font-mono text-xs text-muted-foreground">
                                    No spec definitions configured for this category.
                                </p>
                            ) : (
                                <div className="space-y-6">
                                    {groupedSpecs.map((group) => (
                                        <div key={group.id} className="space-y-3">
                                            <div className="flex items-center justify-between border-b border-border/70 pb-1.5">
                                                <h3 className="font-mono text-[11px] font-semibold tracking-widest text-foreground uppercase">
                                                    {group.name}
                                                </h3>
                                                {group.scoreWeight > 0 && (
                                                    <span className="font-mono text-[10px] text-muted-foreground">
                                                        weight: {group.scoreWeight}
                                                    </span>
                                                )}
                                            </div>
                                            <div className="grid grid-cols-1 gap-4 lg:grid-cols-2">
                                                {group.definitions.map((def) => {
                                                    const isLocked = lockedSet.has(`specs.${def.key}`);
                                                    const prov = specProvenance[def.key] ?? '';
                                                    const tooltip = localizedDisplay(def.tooltip);
                                                    return (
                                                        <div
                                                            key={def.key}
                                                            className="space-y-2 border border-border bg-background p-3"
                                                        >
                                                            <div className="flex flex-wrap items-center justify-between gap-1.5">
                                                                <Label
                                                                    htmlFor={`spec-${def.key}`}
                                                                    className="text-xs font-medium text-foreground"
                                                                >
                                                                    {localizedDisplay(def.label, def.key)}
                                                                </Label>
                                                                <div className="flex flex-wrap items-center gap-1">
                                                                    <Badge
                                                                        variant="outline"
                                                                        className="font-mono text-[9px] uppercase"
                                                                    >
                                                                        {def.dataType}
                                                                    </Badge>
                                                                    {def.isKeySpec && (
                                                                        <Badge
                                                                            variant="secondary"
                                                                            className="font-mono text-[9px] uppercase"
                                                                        >
                                                                            Key
                                                                        </Badge>
                                                                    )}
                                                                    {isLocked && (
                                                                        <Badge
                                                                            variant="default"
                                                                            className="font-mono text-[9px] uppercase"
                                                                        >
                                                                            <Lock className="size-2.5" />
                                                                            Locked
                                                                        </Badge>
                                                                    )}
                                                                </div>
                                                            </div>
                                                            {tooltip && (
                                                                <p className="text-[11px] text-muted-foreground">
                                                                    {tooltip}
                                                                </p>
                                                            )}
                                                            {renderSpecControl(def)}
                                                            <div className="flex items-center gap-2 pt-0.5">
                                                                <span className="font-mono text-[10px] text-muted-foreground uppercase">
                                                                    Source:
                                                                </span>
                                                                <select
                                                                    aria-label={`Provenance for ${def.key}`}
                                                                    value={
                                                                        PROVENANCE_PRESETS.includes(prov) || prov === ''
                                                                            ? prov
                                                                            : 'custom'
                                                                    }
                                                                    onChange={(event) => {
                                                                        const val = event.target.value;
                                                                        if (val !== 'custom') {
                                                                            setProvenanceValue(def.key, val);
                                                                        }
                                                                    }}
                                                                    className="h-6 rounded-none border border-input bg-card px-1.5 font-mono text-[10px]"
                                                                >
                                                                    <option value="">None</option>
                                                                    {PROVENANCE_PRESETS.map((preset) => (
                                                                        <option key={preset} value={preset}>
                                                                            {preset}
                                                                        </option>
                                                                    ))}
                                                                    {prov && !PROVENANCE_PRESETS.includes(prov) && (
                                                                        <option value="custom">{prov}</option>
                                                                    )}
                                                                </select>
                                                                <span className="ms-auto font-mono text-[10px] text-muted-foreground">
                                                                    {def.key}
                                                                </span>
                                                            </div>
                                                        </div>
                                                    );
                                                })}
                                            </div>
                                        </div>
                                    ))}
                                </div>
                            )}
                        </section>

                        <div className="flex flex-wrap items-center justify-end gap-2 border border-border bg-card p-4">
                            <Button
                                render={<Link href="/admin/products" />}
                                variant="outline"
                                size="sm"
                                className="font-mono"
                            >
                                Cancel
                            </Button>
                            <Button type="submit" size="sm" disabled={processing} className="font-mono">
                                {processing ? 'Saving...' : isEdit ? 'Save Product & Specs' : 'Create Product'}
                            </Button>
                        </div>
                    </form>
                </TabsContent>

                {isEdit && (
                    <>
                        <TabsContent value="variants">
                            <ProductVariantsSection
                                productId={product.id}
                                variants={variants}
                                specDefinitions={selectedCategory?.specDefinitions ?? []}
                            />
                        </TabsContent>
                        <TabsContent value="images">
                            <ProductImagesSection
                                productId={product.id}
                                productName={product.name}
                                categorySlug={product.categorySlug}
                                images={images}
                                variants={variants}
                            />
                        </TabsContent>
                        <TabsContent value="reviews">
                            <ProductReviewsSection
                                productId={product.id}
                                productName={product.name}
                                reviews={reviews}
                            />
                        </TabsContent>
                        <TabsContent value="benchmarks">
                            <ProductBenchmarksSection
                                productId={product.id}
                                benchmarks={benchmarks}
                                variants={variants}
                            />
                        </TabsContent>
                    </>
                )}
            </Tabs>
        </AdminLayout>
    );
}

import { router, usePage } from '@inertiajs/react';
import { ArrowLeft, ArrowRight, Globe, Pencil, Star, Upload, X } from 'lucide-react';
import { type FormEvent, useRef, useState } from 'react';
import {
    ConfirmDeleteButton,
    emptyLocalizedText,
    FieldError,
    LocalizedField,
    toEditableLocalizedText,
    type EditableLocalizedText,
} from '@/components/admin/shared';
import type { AdminVariant } from '@/components/admin/ProductVariantsSection';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { ProductImage } from '@/components/ui/product-image';
import { Switch } from '@/components/ui/switch';
import type { LocalizedText } from '@/types/picapare';

export interface AdminProductImage {
    id: number;
    variantId: number | null;
    storageDisk: string;
    pathOrUrl: string;
    url: string | null;
    sourceUrl: string | null;
    contentHash: string | null;
    altText: LocalizedText;
    isPrimary: boolean;
    sortOrder: number;
}

export function ProductImagesSection({
    productId,
    productName,
    categorySlug,
    images,
    variants,
}: {
    productId: number;
    productName: string;
    categorySlug: string;
    images: AdminProductImage[];
    variants: AdminVariant[];
}) {
    const pageErrors = (usePage().props.errors ?? {}) as Record<string, string | undefined>;
    const fileInputRef = useRef<HTMLInputElement>(null);

    const [uploadMode, setUploadMode] = useState<'file' | 'url'>('file');
    const [selectedFile, setSelectedFile] = useState<File | null>(null);
    const [sourceUrl, setSourceUrl] = useState('');
    const [variantId, setVariantId] = useState('');
    const [altText, setAltText] = useState<EditableLocalizedText>(() => emptyLocalizedText());
    const [isPrimary, setIsPrimary] = useState(images.length === 0);
    const [sortOrder, setSortOrder] = useState(String(images.length));
    const [errors, setErrors] = useState<Record<string, string>>({});
    const [processing, setProcessing] = useState(false);

    const [editingId, setEditingId] = useState<number | null>(null);
    const [editAlt, setEditAlt] = useState<EditableLocalizedText>(() => emptyLocalizedText());
    const [editSort, setEditSort] = useState('0');
    const [editBusy, setEditBusy] = useState(false);

    const mergedError = (key: string) => errors[key] ?? pageErrors[key];

    const handleUpload = (event: FormEvent) => {
        event.preventDefault();
        setErrors({});

        if (uploadMode === 'file' && !selectedFile) {
            setErrors({ file: 'Select an image file to upload.' });
            return;
        }
        if (uploadMode === 'url' && !sourceUrl.trim()) {
            setErrors({ source_url: 'Enter an https:// image URL to mirror.' });
            return;
        }

        const payload: Record<string, unknown> = {
            alt_text: altText,
            is_primary: isPrimary,
            sort_order: Math.trunc(Number(sortOrder) || 0),
        };
        if (variantId) {
            payload.variant_id = Number(variantId);
        }
        if (uploadMode === 'file' && selectedFile) {
            payload.file = selectedFile;
        } else {
            payload.source_url = sourceUrl.trim();
        }

        setProcessing(true);
        router.post(`/admin/products/${productId}/images`, payload as never, {
            preserveScroll: true,
            forceFormData: uploadMode === 'file',
            onError: (errs) => setErrors(errs),
            onSuccess: () => {
                setSelectedFile(null);
                setSourceUrl('');
                setVariantId('');
                setAltText(emptyLocalizedText());
                setIsPrimary(false);
                setSortOrder(String(images.length + 1));
                if (fileInputRef.current) fileInputRef.current.value = '';
            },
            onFinish: () => setProcessing(false),
        });
    };

    const handleReorder = (index: number, delta: -1 | 1) => {
        const target = index + delta;
        if (target < 0 || target >= images.length) return;
        const nextIds = images.map((img) => img.id);
        const [moved] = nextIds.splice(index, 1);
        nextIds.splice(target, 0, moved);
        setErrors({});
        router.put(
            `/admin/products/${productId}/images`,
            { image_ids: nextIds },
            {
                preserveScroll: true,
                onError: (errs) => setErrors(errs),
            },
        );
    };

    const handleSetPrimary = (imageId: number) => {
        setErrors({});
        router.put(
            `/admin/products/${productId}/images`,
            { primary_image_id: imageId },
            {
                preserveScroll: true,
                onError: (errs) => setErrors(errs),
            },
        );
    };

    const startEdit = (img: AdminProductImage) => {
        setEditingId(img.id);
        setEditAlt(toEditableLocalizedText(img.altText));
        setEditSort(String(img.sortOrder));
        setErrors({});
    };

    const handleUpdateItem = (event: FormEvent) => {
        event.preventDefault();
        if (editingId === null) return;
        setEditBusy(true);
        setErrors({});
        router.put(
            `/admin/products/${productId}/images/${editingId}`,
            {
                alt_text: editAlt,
                sort_order: Math.trunc(Number(editSort) || 0),
            },
            {
                preserveScroll: true,
                onError: (errs) => setErrors(errs),
                onSuccess: () => setEditingId(null),
                onFinish: () => setEditBusy(false),
            },
        );
    };

    const variantLabel = (id: number | null) => {
        if (id === null) return null;
        return variants.find((v) => v.id === id)?.label ?? `Variant #${id}`;
    };

    return (
        <div className="space-y-4">
            <div>
                <h2 className="font-mono text-xs font-semibold tracking-wider uppercase">
                    Product Images & S3 WebP Mirror ({images.length})
                </h2>
                <p className="text-xs text-muted-foreground">
                    Upload local images or mirror external HTTPS URLs; server compresses assets to WebP on S3. Published
                    products must keep at least one image.
                </p>
            </div>

            {mergedError('images') && (
                <div
                    role="alert"
                    className="border border-destructive/40 bg-destructive/10 px-4 py-3 font-mono text-xs text-destructive"
                >
                    {mergedError('images')}
                </div>
            )}

            <form onSubmit={handleUpload} className="space-y-4 border border-border bg-card p-4">
                <div className="flex flex-wrap items-center justify-between gap-2 border-b border-border pb-3">
                    <span className="font-mono text-xs font-semibold tracking-wider uppercase">Add Image</span>
                    <div className="flex border border-border">
                        <button
                            type="button"
                            onClick={() => {
                                setUploadMode('file');
                                setErrors({});
                            }}
                            className={`flex items-center gap-1.5 px-3 py-1 font-mono text-[11px] uppercase transition-colors ${
                                uploadMode === 'file'
                                    ? 'bg-foreground text-background'
                                    : 'bg-background text-muted-foreground hover:text-foreground'
                            }`}
                        >
                            <Upload className="size-3" />
                            <span>File Upload</span>
                        </button>
                        <button
                            type="button"
                            onClick={() => {
                                setUploadMode('url');
                                setErrors({});
                            }}
                            className={`flex items-center gap-1.5 px-3 py-1 font-mono text-[11px] uppercase transition-colors ${
                                uploadMode === 'url'
                                    ? 'bg-foreground text-background'
                                    : 'bg-background text-muted-foreground hover:text-foreground'
                            }`}
                        >
                            <Globe className="size-3" />
                            <span>Mirror HTTPS URL</span>
                        </button>
                    </div>
                </div>

                {uploadMode === 'file' ? (
                    <div className="space-y-1">
                        <Label htmlFor="img-file" className="font-mono text-[11px] uppercase">
                            Image File (max 5 MB)
                        </Label>
                        <Input
                            ref={fileInputRef}
                            id="img-file"
                            type="file"
                            accept="image/*"
                            onChange={(event) => setSelectedFile(event.target.files?.[0] ?? null)}
                        />
                        <FieldError message={mergedError('file')} />
                    </div>
                ) : (
                    <div className="space-y-1">
                        <Label htmlFor="img-source-url" className="font-mono text-[11px] uppercase">
                            Source URL (https:// only)
                        </Label>
                        <Input
                            id="img-source-url"
                            type="url"
                            placeholder="https://example.com/product-hero.png"
                            value={sourceUrl}
                            onChange={(event) => setSourceUrl(event.target.value)}
                            className="font-mono"
                        />
                        <p className="text-[11px] text-muted-foreground">
                            Fetched outside DB transaction, SSRF-checked, compressed & mirrored to WebP on S3.
                        </p>
                        <FieldError message={mergedError('source_url')} />
                    </div>
                )}

                <div className="grid grid-cols-1 gap-4 sm:grid-cols-3">
                    <div className="space-y-1">
                        <Label htmlFor="img-variant" className="font-mono text-[11px] uppercase">
                            Variant Scope
                        </Label>
                        <select
                            id="img-variant"
                            value={variantId}
                            onChange={(event) => setVariantId(event.target.value)}
                            className="h-8 w-full rounded-none border border-input bg-background px-2 font-mono text-xs"
                        >
                            <option value="">All variants (product-wide)</option>
                            {variants.map((variant) => (
                                <option key={variant.id} value={variant.id}>
                                    {variant.label} ({variant.slug})
                                </option>
                            ))}
                        </select>
                    </div>

                    <div className="space-y-1">
                        <Label htmlFor="img-sort" className="font-mono text-[11px] uppercase">
                            Sort Order
                        </Label>
                        <Input
                            id="img-sort"
                            type="number"
                            step={1}
                            value={sortOrder}
                            onChange={(event) => setSortOrder(event.target.value)}
                            className="font-mono"
                        />
                    </div>

                    <div className="flex items-end pb-1.5">
                        <label className="flex cursor-pointer items-center gap-2.5">
                            <Switch checked={isPrimary} onCheckedChange={setIsPrimary} />
                            <span className="font-mono text-xs uppercase">Set as primary</span>
                        </label>
                    </div>
                </div>

                <LocalizedField
                    idPrefix="img-alt"
                    label="Alt Text"
                    value={altText}
                    onChange={setAltText}
                    placeholder={`${productName} studio view`}
                />

                <div className="flex justify-end">
                    <Button type="submit" size="sm" disabled={processing} className="font-mono">
                        {processing
                            ? uploadMode === 'url'
                                ? 'Mirroring to WebP...'
                                : 'Uploading...'
                            : uploadMode === 'url'
                              ? 'Mirror & Add Image'
                              : 'Upload Image'}
                    </Button>
                </div>
            </form>

            {images.length === 0 ? (
                <div className="flex flex-col items-center justify-center gap-3 border border-border bg-card p-8 text-center">
                    <ProductImage
                        src={null}
                        alt={productName}
                        categorySlug={categorySlug}
                        className="h-28 w-36 border border-border"
                    />
                    <p className="font-mono text-xs text-muted-foreground">
                        No images uploaded. Showing deterministic category wireframe fallback.
                    </p>
                </div>
            ) : (
                <div className="grid grid-cols-1 gap-4 md:grid-cols-2 xl:grid-cols-3">
                    {images.map((img, index) => {
                        const scopedVariant = variantLabel(img.variantId);
                        const isEditing = editingId === img.id;
                        return (
                            <div key={img.id} className="flex flex-col border border-border bg-card">
                                <div className="relative border-b border-border bg-muted/40 p-3">
                                    <ProductImage
                                        src={img.url}
                                        alt={img.altText?.en || productName}
                                        categorySlug={categorySlug}
                                        className="aspect-[4/3] w-full border border-border"
                                    />
                                    <div className="mt-2 flex flex-wrap items-center gap-1.5">
                                        {img.isPrimary && (
                                            <Badge variant="default" className="font-mono text-[9px] uppercase">
                                                Primary
                                            </Badge>
                                        )}
                                        <Badge variant="outline" className="font-mono text-[9px] uppercase">
                                            {img.storageDisk}
                                        </Badge>
                                        <Badge variant="secondary" className="font-mono text-[9px]">
                                            #{img.sortOrder}
                                        </Badge>
                                        {scopedVariant && (
                                            <Badge variant="outline" className="font-mono text-[9px]">
                                                {scopedVariant}
                                            </Badge>
                                        )}
                                    </div>
                                </div>

                                <div className="flex-1 space-y-2 p-3 text-xs">
                                    <div
                                        className="truncate font-mono text-[10px] text-muted-foreground"
                                        title={img.pathOrUrl}
                                    >
                                        {img.pathOrUrl}
                                    </div>
                                    {img.sourceUrl && (
                                        <div
                                            className="truncate font-mono text-[10px] text-muted-foreground"
                                            title={img.sourceUrl}
                                        >
                                            src: {img.sourceUrl}
                                        </div>
                                    )}
                                    {img.contentHash && (
                                        <div className="font-mono text-[10px] text-muted-foreground">
                                            sha256: {img.contentHash.slice(0, 12)}…
                                        </div>
                                    )}
                                    {img.altText?.en && <p className="text-xs text-foreground">{img.altText.en}</p>}

                                    {isEditing && (
                                        <form
                                            onSubmit={handleUpdateItem}
                                            className="space-y-3 border-t border-border pt-3"
                                        >
                                            <LocalizedField
                                                idPrefix={`edit-img-alt-${img.id}`}
                                                label="Alt Text"
                                                value={editAlt}
                                                onChange={setEditAlt}
                                            />
                                            <div className="space-y-1">
                                                <Label className="font-mono text-[10px] uppercase">Sort Order</Label>
                                                <Input
                                                    type="number"
                                                    step={1}
                                                    value={editSort}
                                                    onChange={(event) => setEditSort(event.target.value)}
                                                    className="font-mono"
                                                />
                                            </div>
                                            <div className="flex justify-end gap-1.5">
                                                <Button
                                                    type="button"
                                                    variant="outline"
                                                    size="xs"
                                                    onClick={() => setEditingId(null)}
                                                >
                                                    <X className="size-3" />
                                                    <span>Cancel</span>
                                                </Button>
                                                <Button type="submit" size="xs" disabled={editBusy}>
                                                    {editBusy ? 'Saving...' : 'Save'}
                                                </Button>
                                            </div>
                                        </form>
                                    )}
                                </div>

                                <div className="flex flex-wrap items-center justify-between gap-1 border-t border-border bg-muted/20 p-2">
                                    <div className="flex items-center gap-1">
                                        <Button
                                            type="button"
                                            variant="outline"
                                            size="icon-xs"
                                            disabled={index === 0}
                                            onClick={() => handleReorder(index, -1)}
                                            aria-label="Move image earlier"
                                        >
                                            <ArrowLeft className="size-3 rtl-mirror" />
                                        </Button>
                                        <Button
                                            type="button"
                                            variant="outline"
                                            size="icon-xs"
                                            disabled={index === images.length - 1}
                                            onClick={() => handleReorder(index, 1)}
                                            aria-label="Move image later"
                                        >
                                            <ArrowRight className="size-3 rtl-mirror" />
                                        </Button>
                                        {!img.isPrimary && (
                                            <Button
                                                type="button"
                                                variant="outline"
                                                size="xs"
                                                onClick={() => handleSetPrimary(img.id)}
                                            >
                                                <Star className="size-3" />
                                                <span>Primary</span>
                                            </Button>
                                        )}
                                    </div>
                                    <div className="flex items-center gap-1">
                                        <Button
                                            type="button"
                                            variant="ghost"
                                            size="icon-xs"
                                            onClick={() => startEdit(img)}
                                            aria-label="Edit image alt text"
                                        >
                                            <Pencil className="size-3" />
                                        </Button>
                                        <ConfirmDeleteButton
                                            url={`/admin/products/${productId}/images/${img.id}`}
                                            label=""
                                        />
                                    </div>
                                </div>
                            </div>
                        );
                    })}
                </div>
            )}
        </div>
    );
}

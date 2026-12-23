import { Head, Link, router } from '@inertiajs/react';
import { ArrowUpRight, Pencil, Plus, X } from 'lucide-react';
import { type FormEvent, useMemo, useState } from 'react';
import {
    ConfirmDeleteButton,
    emptyLocalizedText,
    FieldError,
    LocalizedField,
    toEditableLocalizedText,
    type AdminBaseProps,
    type EditableLocalizedText,
} from '@/components/admin/shared';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Switch } from '@/components/ui/switch';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { AdminLayout } from '@/layouts/AdminLayout';
import type { LocalizedText } from '@/types/picapare';

interface ComparisonItemRow {
    productId: number;
    productSlug: string | null;
    productName: string | null;
    variantId: number | null;
    variantSlug: string | null;
    variantLabel: string | null;
}

interface ComparisonRow {
    id: number;
    categoryId: number;
    categorySlug: string;
    categoryName: string;
    shortSlug: string;
    title: LocalizedText | null;
    titleEn: string;
    isFeatured: boolean;
    viewsCount: number;
    items: ComparisonItemRow[];
}

interface CategoryOption {
    id: number;
    slug: string;
    nameEn: string;
}

interface ProductOption {
    id: number;
    categoryId: number;
    slug: string;
    name: string;
    status: string;
    variants: Array<{ id: number; slug: string; label: string }>;
}

interface ComparisonsIndexProps extends AdminBaseProps {
    comparisons: ComparisonRow[];
    categories: CategoryOption[];
    products: ProductOption[];
}

interface EditableItemSlot {
    product_id: string;
    variant_id: string;
}

export default function AdminComparisonsIndex({ comparisons, categories, products, locale }: ComparisonsIndexProps) {
    const [formOpen, setFormOpen] = useState(false);
    const [editingId, setEditingId] = useState<number | null>(null);
    const [categorySlug, setCategorySlug] = useState(categories[0]?.slug ?? '');
    const [shortSlug, setShortSlug] = useState('');
    const [title, setTitle] = useState<EditableLocalizedText>(() => emptyLocalizedText());
    const [isFeatured, setIsFeatured] = useState(true);
    const [items, setItems] = useState<EditableItemSlot[]>([
        { product_id: '', variant_id: '' },
        { product_id: '', variant_id: '' },
    ]);
    const [errors, setErrors] = useState<Record<string, string>>({});
    const [processing, setProcessing] = useState(false);

    const selectedCategory = useMemo(
        () => categories.find((cat) => cat.slug === categorySlug) ?? null,
        [categories, categorySlug],
    );

    const categoryProducts = useMemo(() => {
        if (!selectedCategory) return [];
        return products.filter((prod) => prod.categoryId === selectedCategory.id);
    }, [products, selectedCategory]);

    const openCreate = () => {
        setEditingId(null);
        setCategorySlug(categories[0]?.slug ?? '');
        setShortSlug('');
        setTitle(emptyLocalizedText());
        setIsFeatured(true);
        setItems([
            { product_id: '', variant_id: '' },
            { product_id: '', variant_id: '' },
        ]);
        setErrors({});
        setFormOpen(true);
    };

    const openEdit = (comp: ComparisonRow) => {
        setEditingId(comp.id);
        setCategorySlug(comp.categorySlug);
        setShortSlug(comp.shortSlug);
        setTitle(toEditableLocalizedText(comp.title));
        setIsFeatured(comp.isFeatured);
        const mapped = comp.items.map((item) => ({
            product_id: String(item.productId),
            variant_id: item.variantId ? String(item.variantId) : '',
        }));
        setItems(mapped.length >= 2 ? mapped : [...mapped, { product_id: '', variant_id: '' }]);
        setErrors({});
        setFormOpen(true);
    };

    const handleCategoryChange = (nextSlug: string) => {
        setCategorySlug(nextSlug);
        setItems([
            { product_id: '', variant_id: '' },
            { product_id: '', variant_id: '' },
        ]);
    };

    const handleSubmit = (event: FormEvent) => {
        event.preventDefault();
        const resolvedItems = items
            .filter((row) => row.product_id.trim() !== '')
            .map((row) => ({
                product_id: Number(row.product_id),
                variant_id: row.variant_id ? Number(row.variant_id) : null,
            }));

        if (resolvedItems.length < 2 || resolvedItems.length > 10) {
            setErrors({ items: 'Select between 2 and 10 products for a comparison.' });
            return;
        }

        const payload = {
            category_slug: categorySlug,
            short_slug: shortSlug.trim() ? shortSlug.trim() : null,
            title,
            is_featured: isFeatured,
            items: resolvedItems,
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
            router.put(`/admin/comparisons/${editingId}`, payload, options);
        } else {
            router.post('/admin/comparisons', payload, options);
        }
    };

    return (
        <AdminLayout
            title="Featured Comparisons"
            subtitle="Curate 2–10 item head-to-head comparisons displayed on Home and Category hubs"
            actions={
                <Button type="button" size="sm" onClick={openCreate} className="font-mono">
                    <Plus className="size-3.5" />
                    <span>New Comparison</span>
                </Button>
            }
        >
            <Head title="Featured Comparisons — PICAPARE Admin" />

            <div className="space-y-6">
                {formOpen && (
                    <form onSubmit={handleSubmit} className="space-y-4 border border-border bg-card p-5">
                        <div className="flex items-center justify-between border-b border-border pb-3">
                            <span className="font-mono text-xs font-semibold tracking-wider uppercase">
                                {editingId !== null ? 'Edit Comparison' : 'Create Comparison'}
                            </span>
                            <Button
                                type="button"
                                variant="ghost"
                                size="icon-xs"
                                onClick={() => {
                                    setFormOpen(false);
                                    setEditingId(null);
                                }}
                                aria-label="Close comparison form"
                            >
                                <X className="size-4" />
                            </Button>
                        </div>

                        <div className="grid grid-cols-1 gap-4 sm:grid-cols-3">
                            <div className="space-y-1">
                                <Label htmlFor="comp-category" className="font-mono text-[11px] uppercase">
                                    Category *
                                </Label>
                                <select
                                    id="comp-category"
                                    required
                                    value={categorySlug}
                                    onChange={(event) => handleCategoryChange(event.target.value)}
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
                                <Label htmlFor="comp-short-slug" className="font-mono text-[11px] uppercase">
                                    Short Slug (optional)
                                </Label>
                                <Input
                                    id="comp-short-slug"
                                    value={shortSlug}
                                    placeholder="flagships-2026"
                                    onChange={(event) => setShortSlug(event.target.value)}
                                    className="font-mono"
                                />
                                <FieldError message={errors.short_slug} />
                            </div>

                            <div className="flex items-end pb-1.5">
                                <label className="flex cursor-pointer items-center gap-2.5">
                                    <Switch checked={isFeatured} onCheckedChange={setIsFeatured} />
                                    <span className="font-mono text-xs uppercase">Featured on site</span>
                                </label>
                            </div>
                        </div>

                        <LocalizedField
                            idPrefix="comp-title"
                            label="Title"
                            value={title}
                            onChange={setTitle}
                            placeholder="2026 Flagship Showdown"
                            error={errors.title}
                        />

                        <div className="space-y-2 border-t border-border pt-3">
                            <div className="flex items-center justify-between">
                                <span className="font-mono text-[11px] font-semibold tracking-wider uppercase">
                                    Comparison Items ({items.length} / 10, min 2)
                                </span>
                                <Button
                                    type="button"
                                    variant="outline"
                                    size="xs"
                                    disabled={items.length >= 10}
                                    onClick={() => setItems((prev) => [...prev, { product_id: '', variant_id: '' }])}
                                >
                                    <Plus className="size-3" />
                                    <span>Add Slot</span>
                                </Button>
                            </div>

                            <div className="space-y-2">
                                {items.map((slot, index) => {
                                    const selectedProduct = categoryProducts.find(
                                        (p) => String(p.id) === slot.product_id,
                                    );
                                    return (
                                        <div key={index} className="grid grid-cols-12 items-center gap-2">
                                            <span className="col-span-1 font-mono text-[11px] text-muted-foreground">
                                                #{index + 1}
                                            </span>
                                            <div className="col-span-6">
                                                <select
                                                    value={slot.product_id}
                                                    onChange={(event) => {
                                                        const nextProdId = event.target.value;
                                                        setItems((prev) =>
                                                            prev.map((row, i) =>
                                                                i === index
                                                                    ? { product_id: nextProdId, variant_id: '' }
                                                                    : row,
                                                            ),
                                                        );
                                                    }}
                                                    aria-label={`Product slot ${index + 1}`}
                                                    className="h-8 w-full rounded-none border border-input bg-background px-2 font-mono text-xs"
                                                >
                                                    <option value="">Select product...</option>
                                                    {categoryProducts.map((prod) => (
                                                        <option key={prod.id} value={prod.id}>
                                                            {prod.name} ({prod.status})
                                                        </option>
                                                    ))}
                                                </select>
                                            </div>
                                            <div className="col-span-4">
                                                <select
                                                    value={slot.variant_id}
                                                    disabled={!selectedProduct || selectedProduct.variants.length === 0}
                                                    onChange={(event) => {
                                                        const nextVarId = event.target.value;
                                                        setItems((prev) =>
                                                            prev.map((row, i) =>
                                                                i === index ? { ...row, variant_id: nextVarId } : row,
                                                            ),
                                                        );
                                                    }}
                                                    aria-label={`Variant slot ${index + 1}`}
                                                    className="h-8 w-full rounded-none border border-input bg-background px-2 font-mono text-xs disabled:opacity-50"
                                                >
                                                    <option value="">Default variant</option>
                                                    {selectedProduct?.variants.map((variant) => (
                                                        <option key={variant.id} value={variant.id}>
                                                            {variant.label}
                                                        </option>
                                                    ))}
                                                </select>
                                            </div>
                                            <div className="col-span-1 text-end">
                                                <Button
                                                    type="button"
                                                    variant="ghost"
                                                    size="icon-xs"
                                                    disabled={items.length <= 2}
                                                    onClick={() =>
                                                        setItems((prev) => prev.filter((_, i) => i !== index))
                                                    }
                                                    aria-label="Remove slot"
                                                >
                                                    <X className="size-3.5" />
                                                </Button>
                                            </div>
                                        </div>
                                    );
                                })}
                            </div>
                            <FieldError message={errors.items} />
                        </div>

                        <div className="flex justify-end gap-2 border-t border-border pt-3">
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
                                {processing
                                    ? 'Saving...'
                                    : editingId !== null
                                      ? 'Update Comparison'
                                      : 'Save Comparison'}
                            </Button>
                        </div>
                    </form>
                )}

                <div className="border border-border bg-card">
                    {comparisons.length === 0 ? (
                        <p className="p-8 text-center font-mono text-xs text-muted-foreground">
                            No saved or featured comparisons yet.
                        </p>
                    ) : (
                        <Table>
                            <TableHeader>
                                <TableRow>
                                    <TableHead>Comparison</TableHead>
                                    <TableHead>Category</TableHead>
                                    <TableHead>Items</TableHead>
                                    <TableHead>Status</TableHead>
                                    <TableHead>Views</TableHead>
                                    <TableHead className="text-end">Actions</TableHead>
                                </TableRow>
                            </TableHeader>
                            <TableBody>
                                {comparisons.map((comp) => (
                                    <TableRow key={comp.id}>
                                        <TableCell className="whitespace-normal">
                                            <div className="font-medium text-foreground">
                                                {comp.titleEn || comp.shortSlug}
                                            </div>
                                            <div className="font-mono text-[10px] text-muted-foreground">
                                                {comp.shortSlug}
                                            </div>
                                        </TableCell>
                                        <TableCell className="font-mono text-xs text-muted-foreground">
                                            {comp.categoryName || comp.categorySlug}
                                        </TableCell>
                                        <TableCell className="whitespace-normal">
                                            <div className="flex flex-wrap gap-1">
                                                {comp.items.map((item, idx) => (
                                                    <Badge
                                                        key={`${item.productId}-${item.variantId ?? 'def'}-${idx}`}
                                                        variant="outline"
                                                        className="font-mono text-[9px]"
                                                    >
                                                        {item.productName ?? `#${item.productId}`}
                                                        {item.variantLabel ? ` (${item.variantLabel})` : ''}
                                                    </Badge>
                                                ))}
                                            </div>
                                        </TableCell>
                                        <TableCell>
                                            <Badge
                                                variant={comp.isFeatured ? 'default' : 'secondary'}
                                                className="font-mono text-[10px] uppercase"
                                            >
                                                {comp.isFeatured ? 'Featured' : 'Shared'}
                                            </Badge>
                                        </TableCell>
                                        <TableCell className="font-mono text-xs">{comp.viewsCount}</TableCell>
                                        <TableCell className="text-end">
                                            <div className="inline-flex items-center gap-1">
                                                <Button
                                                    render={<Link href={`/${locale}/compare/s/${comp.shortSlug}`} />}
                                                    variant="ghost"
                                                    size="icon-xs"
                                                    aria-label="View comparison"
                                                >
                                                    <ArrowUpRight className="size-3.5" />
                                                </Button>
                                                <Button
                                                    type="button"
                                                    variant="outline"
                                                    size="xs"
                                                    onClick={() => openEdit(comp)}
                                                >
                                                    <Pencil className="size-3" />
                                                    <span>Edit</span>
                                                </Button>
                                                <ConfirmDeleteButton url={`/admin/comparisons/${comp.id}`} />
                                            </div>
                                        </TableCell>
                                    </TableRow>
                                ))}
                            </TableBody>
                        </Table>
                    )}
                </div>
            </div>
        </AdminLayout>
    );
}

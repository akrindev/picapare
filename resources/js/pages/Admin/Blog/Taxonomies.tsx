import { Head, Link, router, usePage } from '@inertiajs/react';
import { ArrowLeft, Pencil, Plus, X } from 'lucide-react';
import { type FormEvent, useState } from 'react';
import {
    ConfirmDeleteButton,
    emptyLocalizedText,
    FieldError,
    LocalizedField,
    slugify,
    toEditableLocalizedText,
    type EditableLocalizedText,
} from '@/components/admin/shared';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { AdminLayout } from '@/layouts/AdminLayout';
import type { LocalizedText, SharedProps } from '@/types/picapare';

interface BlogCategoryRow {
    id: number;
    slug: string;
    name: LocalizedText;
    nameEn: string;
    description: LocalizedText;
    sortOrder: number;
    postCount: number;
}

interface BlogTagRow {
    id: number;
    slug: string;
    name: LocalizedText;
    nameEn: string;
}

interface TaxonomiesProps extends SharedProps {
    blogCategories: BlogCategoryRow[];
    blogTags: BlogTagRow[];
}

export default function AdminBlogTaxonomies({ blogCategories, blogTags }: TaxonomiesProps) {
    const pageErrors = (usePage().props.errors ?? {}) as Record<string, string | undefined>;

    const [catEditingId, setCatEditingId] = useState<number | null>(null);
    const [catSlug, setCatSlug] = useState('');
    const [catName, setCatName] = useState<EditableLocalizedText>(() => emptyLocalizedText());
    const [catDescription, setCatDescription] = useState<EditableLocalizedText>(() => emptyLocalizedText());
    const [catSortOrder, setCatSortOrder] = useState('0');
    const [catErrors, setCatErrors] = useState<Record<string, string>>({});
    const [catBusy, setCatBusy] = useState(false);

    const [tagEditingId, setTagEditingId] = useState<number | null>(null);
    const [tagSlug, setTagSlug] = useState('');
    const [tagName, setTagName] = useState<EditableLocalizedText>(() => emptyLocalizedText());
    const [tagErrors, setTagErrors] = useState<Record<string, string>>({});
    const [tagBusy, setTagBusy] = useState(false);

    const resetCategoryForm = () => {
        setCatEditingId(null);
        setCatSlug('');
        setCatName(emptyLocalizedText());
        setCatDescription(emptyLocalizedText());
        setCatSortOrder('0');
        setCatErrors({});
    };

    const startEditCategory = (cat: BlogCategoryRow) => {
        setCatEditingId(cat.id);
        setCatSlug(cat.slug);
        setCatName(toEditableLocalizedText(cat.name));
        setCatDescription(toEditableLocalizedText(cat.description));
        setCatSortOrder(String(cat.sortOrder));
        setCatErrors({});
    };

    const handleCategorySubmit = (event: FormEvent) => {
        event.preventDefault();
        setCatBusy(true);
        setCatErrors({});
        const options = {
            preserveScroll: true,
            onError: (errs: Record<string, string>) => setCatErrors(errs),
            onSuccess: () => resetCategoryForm(),
            onFinish: () => setCatBusy(false),
        };
        if (catEditingId !== null) {
            router.put(
                `/admin/blog/taxonomies/category/${catEditingId}`,
                {
                    slug: catSlug.trim(),
                    name: catName,
                    description: catDescription,
                    sort_order: Math.trunc(Number(catSortOrder) || 0),
                },
                options,
            );
        } else {
            router.post(
                '/admin/blog/taxonomies',
                {
                    taxonomy: 'category',
                    slug: catSlug.trim(),
                    name: catName,
                    description: catDescription,
                    sort_order: Math.trunc(Number(catSortOrder) || 0),
                },
                options,
            );
        }
    };

    const resetTagForm = () => {
        setTagEditingId(null);
        setTagSlug('');
        setTagName(emptyLocalizedText());
        setTagErrors({});
    };

    const startEditTag = (tag: BlogTagRow) => {
        setTagEditingId(tag.id);
        setTagSlug(tag.slug);
        setTagName(toEditableLocalizedText(tag.name));
        setTagErrors({});
    };

    const handleTagSubmit = (event: FormEvent) => {
        event.preventDefault();
        setTagBusy(true);
        setTagErrors({});
        const options = {
            preserveScroll: true,
            onError: (errs: Record<string, string>) => setTagErrors(errs),
            onSuccess: () => resetTagForm(),
            onFinish: () => setTagBusy(false),
        };
        if (tagEditingId !== null) {
            router.put(`/admin/blog/taxonomies/tag/${tagEditingId}`, { slug: tagSlug.trim(), name: tagName }, options);
        } else {
            router.post('/admin/blog/taxonomies', { taxonomy: 'tag', slug: tagSlug.trim(), name: tagName }, options);
        }
    };

    return (
        <AdminLayout
            title="Blog Taxonomies"
            subtitle="Manage localized blog categories and tags"
            actions={
                <Button render={<Link href="/admin/blog" />} variant="outline" size="sm" className="font-mono">
                    <ArrowLeft className="size-3.5 rtl-mirror" />
                    <span>Back to Blog</span>
                </Button>
            }
        >
            <Head title="Blog Taxonomies — PICAPARE Admin" />

            {pageErrors.category && (
                <div
                    role="alert"
                    className="mb-4 border border-destructive/40 bg-destructive/10 px-4 py-3 font-mono text-xs text-destructive"
                >
                    {pageErrors.category}
                </div>
            )}

            <div className="grid grid-cols-1 gap-6 xl:grid-cols-2">
                <section className="space-y-4">
                    <form onSubmit={handleCategorySubmit} className="space-y-4 border border-border bg-card p-4">
                        <div className="flex items-center justify-between border-b border-border pb-2.5">
                            <h2 className="font-mono text-xs font-semibold tracking-wider uppercase">
                                {catEditingId !== null ? 'Edit Category' : 'Add Blog Category'}
                            </h2>
                            {catEditingId !== null && (
                                <Button type="button" variant="ghost" size="icon-xs" onClick={resetCategoryForm}>
                                    <X className="size-4" />
                                </Button>
                            )}
                        </div>

                        <div className="grid grid-cols-1 gap-3 sm:grid-cols-3">
                            <div className="space-y-1 sm:col-span-2">
                                <Label htmlFor="tax-cat-slug" className="font-mono text-[11px] uppercase">
                                    Slug *
                                </Label>
                                <Input
                                    id="tax-cat-slug"
                                    required
                                    value={catSlug}
                                    placeholder="buying-guides"
                                    onChange={(event) => setCatSlug(event.target.value)}
                                    className="font-mono"
                                />
                                <FieldError message={catErrors.slug} />
                            </div>
                            <div className="space-y-1">
                                <Label htmlFor="tax-cat-sort" className="font-mono text-[11px] uppercase">
                                    Sort
                                </Label>
                                <Input
                                    id="tax-cat-sort"
                                    type="number"
                                    step={1}
                                    value={catSortOrder}
                                    onChange={(event) => setCatSortOrder(event.target.value)}
                                    className="font-mono"
                                />
                            </div>
                        </div>

                        <LocalizedField
                            idPrefix="tax-cat-name"
                            label="Name"
                            value={catName}
                            onChange={(next) => {
                                setCatName(next);
                                if (catEditingId === null && !catSlug && next.en) {
                                    setCatSlug(slugify(next.en));
                                }
                            }}
                            error={catErrors.name}
                        />
                        <LocalizedField
                            idPrefix="tax-cat-desc"
                            label="Description"
                            value={catDescription}
                            onChange={setCatDescription}
                            multiline
                        />

                        <div className="flex justify-end gap-2">
                            {catEditingId !== null && (
                                <Button type="button" variant="outline" size="sm" onClick={resetCategoryForm}>
                                    Cancel
                                </Button>
                            )}
                            <Button type="submit" size="sm" disabled={catBusy} className="font-mono">
                                <Plus className="size-3.5" />
                                <span>
                                    {catBusy ? 'Saving...' : catEditingId !== null ? 'Update' : 'Save Category'}
                                </span>
                            </Button>
                        </div>
                    </form>

                    <div className="border border-border bg-card">
                        {blogCategories.length === 0 ? (
                            <p className="p-6 font-mono text-xs text-muted-foreground">No blog categories yet.</p>
                        ) : (
                            <Table>
                                <TableHeader>
                                    <TableRow>
                                        <TableHead>Category</TableHead>
                                        <TableHead>Posts</TableHead>
                                        <TableHead>Sort</TableHead>
                                        <TableHead className="text-end">Actions</TableHead>
                                    </TableRow>
                                </TableHeader>
                                <TableBody>
                                    {blogCategories.map((cat) => (
                                        <TableRow key={cat.id}>
                                            <TableCell className="whitespace-normal">
                                                <div className="font-medium">{cat.nameEn || cat.slug}</div>
                                                <div className="font-mono text-[10px] text-muted-foreground">
                                                    {cat.slug}
                                                </div>
                                            </TableCell>
                                            <TableCell className="font-mono text-xs">{cat.postCount}</TableCell>
                                            <TableCell className="font-mono text-xs">{cat.sortOrder}</TableCell>
                                            <TableCell className="text-end">
                                                <div className="inline-flex items-center gap-1">
                                                    <Button
                                                        type="button"
                                                        variant="outline"
                                                        size="xs"
                                                        onClick={() => startEditCategory(cat)}
                                                    >
                                                        <Pencil className="size-3" />
                                                        <span>Edit</span>
                                                    </Button>
                                                    <ConfirmDeleteButton
                                                        url={`/admin/blog/taxonomies/category/${cat.id}`}
                                                    />
                                                </div>
                                            </TableCell>
                                        </TableRow>
                                    ))}
                                </TableBody>
                            </Table>
                        )}
                    </div>
                </section>

                <section className="space-y-4">
                    <form onSubmit={handleTagSubmit} className="space-y-4 border border-border bg-card p-4">
                        <div className="flex items-center justify-between border-b border-border pb-2.5">
                            <h2 className="font-mono text-xs font-semibold tracking-wider uppercase">
                                {tagEditingId !== null ? 'Edit Tag' : 'Add Blog Tag'}
                            </h2>
                            {tagEditingId !== null && (
                                <Button type="button" variant="ghost" size="icon-xs" onClick={resetTagForm}>
                                    <X className="size-4" />
                                </Button>
                            )}
                        </div>

                        <div className="space-y-1">
                            <Label htmlFor="tax-tag-slug" className="font-mono text-[11px] uppercase">
                                Slug *
                            </Label>
                            <Input
                                id="tax-tag-slug"
                                required
                                value={tagSlug}
                                placeholder="flagships"
                                onChange={(event) => setTagSlug(event.target.value)}
                                className="font-mono"
                            />
                            <FieldError message={tagErrors.slug} />
                        </div>

                        <LocalizedField
                            idPrefix="tax-tag-name"
                            label="Name"
                            value={tagName}
                            onChange={(next) => {
                                setTagName(next);
                                if (tagEditingId === null && !tagSlug && next.en) {
                                    setTagSlug(slugify(next.en));
                                }
                            }}
                            error={tagErrors.name}
                        />

                        <div className="flex justify-end gap-2">
                            {tagEditingId !== null && (
                                <Button type="button" variant="outline" size="sm" onClick={resetTagForm}>
                                    Cancel
                                </Button>
                            )}
                            <Button type="submit" size="sm" disabled={tagBusy} className="font-mono">
                                <Plus className="size-3.5" />
                                <span>{tagBusy ? 'Saving...' : tagEditingId !== null ? 'Update' : 'Save Tag'}</span>
                            </Button>
                        </div>
                    </form>

                    <div className="border border-border bg-card">
                        {blogTags.length === 0 ? (
                            <p className="p-6 font-mono text-xs text-muted-foreground">No blog tags yet.</p>
                        ) : (
                            <Table>
                                <TableHeader>
                                    <TableRow>
                                        <TableHead>Tag</TableHead>
                                        <TableHead>Slug</TableHead>
                                        <TableHead className="text-end">Actions</TableHead>
                                    </TableRow>
                                </TableHeader>
                                <TableBody>
                                    {blogTags.map((tag) => (
                                        <TableRow key={tag.id}>
                                            <TableCell className="font-medium">{tag.nameEn || tag.slug}</TableCell>
                                            <TableCell className="font-mono text-xs text-muted-foreground">
                                                {tag.slug}
                                            </TableCell>
                                            <TableCell className="text-end">
                                                <div className="inline-flex items-center gap-1">
                                                    <Button
                                                        type="button"
                                                        variant="outline"
                                                        size="xs"
                                                        onClick={() => startEditTag(tag)}
                                                    >
                                                        <Pencil className="size-3" />
                                                        <span>Edit</span>
                                                    </Button>
                                                    <ConfirmDeleteButton url={`/admin/blog/taxonomies/tag/${tag.id}`} />
                                                </div>
                                            </TableCell>
                                        </TableRow>
                                    ))}
                                </TableBody>
                            </Table>
                        )}
                    </div>
                </section>
            </div>
        </AdminLayout>
    );
}

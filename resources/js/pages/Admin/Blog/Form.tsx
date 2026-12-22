import { Head, Link, router } from '@inertiajs/react';
import { ArrowLeft, ArrowUpRight, Eye, Globe, PenLine, Search, Upload, X } from 'lucide-react';
import { type FormEvent, useMemo, useRef, useState } from 'react';
import {
    ADMIN_LOCALES,
    ConfirmDeleteButton,
    emptyLocalizedText,
    FieldError,
    fromDateTimeLocal,
    slugify,
    toDateTimeLocal,
    toEditableLocalizedText,
    type EditableLocalizedText,
} from '@/components/admin/shared';
import { MarkdownBody } from '@/components/blog/MarkdownBody';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { ProductImage } from '@/components/ui/product-image';
import { Textarea } from '@/components/ui/textarea';
import { AdminLayout } from '@/layouts/AdminLayout';
import { cn } from '@/lib/utils';
import type { Locale, LocalizedText, SharedProps } from '@/types/picapare';

interface AdminBlogPostRecord {
    id: number;
    slug: string;
    blogCategorySlug: string;
    title: LocalizedText;
    excerpt: LocalizedText;
    bodyMarkdown: LocalizedText;
    coverImageUrl: string | null;
    coverPreviewUrl: string | null;
    status: 'draft' | 'published' | 'archived';
    publishedAt: string | null;
    readingTimeMin: number;
    relatedCategorySlug: string | null;
    relatedProductIds: number[];
    relatedComparisonSlug: string | null;
    tagSlugs: string[];
}

interface BlogCategoryOption {
    id: number;
    slug: string;
    name: LocalizedText;
    nameEn: string;
}

interface BlogTagOption {
    id: number;
    slug: string;
    name: LocalizedText;
    nameEn: string;
}

interface CatalogCategoryOption {
    id: number;
    slug: string;
    nameEn: string;
}

interface ProductOption {
    id: number;
    slug: string;
    name: string;
    status: string;
}

interface ComparisonOption {
    id: number;
    shortSlug: string;
    titleEn: string;
    isFeatured: boolean;
}

interface BlogFormProps extends SharedProps {
    mode: 'create' | 'edit';
    post: AdminBlogPostRecord | null;
    blogCategories: BlogCategoryOption[];
    blogTags: BlogTagOption[];
    catalogCategories: CatalogCategoryOption[];
    products: ProductOption[];
    comparisons: ComparisonOption[];
}

export default function AdminBlogForm({
    mode,
    post,
    blogCategories,
    blogTags,
    catalogCategories,
    products,
    comparisons,
    locale,
}: BlogFormProps) {
    const isEdit = mode === 'edit' && post !== null;
    const coverFileRef = useRef<HTMLInputElement>(null);

    const [activeLocale, setActiveLocale] = useState<Locale>('en');
    const [showPreview, setShowPreview] = useState(false);

    const [slug, setSlug] = useState(post?.slug ?? '');
    const [blogCategorySlug, setBlogCategorySlug] = useState(post?.blogCategorySlug ?? blogCategories[0]?.slug ?? '');
    const [title, setTitle] = useState<EditableLocalizedText>(() =>
        post ? toEditableLocalizedText(post.title) : emptyLocalizedText(),
    );
    const [excerpt, setExcerpt] = useState<EditableLocalizedText>(() =>
        post ? toEditableLocalizedText(post.excerpt) : emptyLocalizedText(),
    );
    const [bodyMarkdown, setBodyMarkdown] = useState<EditableLocalizedText>(() =>
        post ? toEditableLocalizedText(post.bodyMarkdown) : emptyLocalizedText(),
    );
    const [status, setStatus] = useState<'draft' | 'published' | 'archived'>(post?.status ?? 'draft');
    const [publishedAt, setPublishedAt] = useState(() => toDateTimeLocal(post?.publishedAt));
    const [readingTimeMin, setReadingTimeMin] = useState(post?.readingTimeMin ? String(post.readingTimeMin) : '');

    const [coverImageUrl, setCoverImageUrl] = useState(post?.coverImageUrl ?? '');
    const [coverSourceUrl, setCoverSourceUrl] = useState('');
    const [coverFile, setCoverFile] = useState<File | null>(null);
    const [coverUploading, setCoverUploading] = useState(false);

    const [tagSlugs, setTagSlugs] = useState<string[]>(() => post?.tagSlugs ?? []);
    const [relatedCategorySlug, setRelatedCategorySlug] = useState(post?.relatedCategorySlug ?? '');
    const [relatedComparisonSlug, setRelatedComparisonSlug] = useState(post?.relatedComparisonSlug ?? '');
    const [relatedProductIds, setRelatedProductIds] = useState<number[]>(() =>
        Array.isArray(post?.relatedProductIds) ? post.relatedProductIds : [],
    );
    const [productSearch, setProductSearch] = useState('');

    const [errors, setErrors] = useState<Record<string, string>>({});
    const [processing, setProcessing] = useState(false);

    const filteredProducts = useMemo(() => {
        const needle = productSearch.trim().toLowerCase();
        if (!needle) return products;
        return products.filter(
            (prod) => prod.name.toLowerCase().includes(needle) || prod.slug.toLowerCase().includes(needle),
        );
    }, [products, productSearch]);

    const toggleTag = (tagSlug: string) => {
        setTagSlugs((prev) => (prev.includes(tagSlug) ? prev.filter((item) => item !== tagSlug) : [...prev, tagSlug]));
    };

    const toggleRelatedProduct = (productId: number) => {
        setRelatedProductIds((prev) =>
            prev.includes(productId) ? prev.filter((id) => id !== productId) : [...prev, productId],
        );
    };

    const handleUploadCoverOnly = () => {
        if (!isEdit || !coverFile) {
            setErrors({ cover_file: 'Choose an image file to upload.' });
            return;
        }
        setCoverUploading(true);
        setErrors({});
        router.put(`/admin/blog/${post.id}`, { cover_file: coverFile } as never, {
            preserveScroll: true,
            forceFormData: true,
            onError: (errs) => setErrors(errs),
            onSuccess: () => {
                setCoverFile(null);
                setCoverSourceUrl('');
                if (coverFileRef.current) coverFileRef.current.value = '';
            },
            onFinish: () => setCoverUploading(false),
        });
    };

    const handleSubmit = (event: FormEvent) => {
        event.preventDefault();
        setErrors({});

        if (isEdit && coverFile) {
            setErrors({
                cover_file:
                    'Click "Upload Now" to upload the selected cover file (or clear the file input) before saving post changes.',
            });
            return;
        }

        setProcessing(true);

        const parsedReadTime = readingTimeMin.trim() ? Math.max(1, Math.trunc(Number(readingTimeMin))) : null;

        if (!isEdit && coverFile) {
            const formPayload: Record<string, unknown> = {
                slug: slug.trim(),
                blog_category_slug: blogCategorySlug,
                title,
                excerpt,
                body_markdown: bodyMarkdown,
                cover_file: coverFile,
                status,
                published_at: fromDateTimeLocal(publishedAt),
                related_category_slug: relatedCategorySlug || null,
                related_comparison_slug: relatedComparisonSlug || null,
                related_product_ids: relatedProductIds,
                tag_slugs: tagSlugs,
            };
            if (parsedReadTime !== null) formPayload.reading_time_min = parsedReadTime;
            router.post('/admin/blog', formPayload as never, {
                preserveScroll: true,
                forceFormData: true,
                onError: (errs) => setErrors(errs),
                onFinish: () => setProcessing(false),
            });
            return;
        }

        const payload: Record<string, unknown> = {
            blog_category_slug: blogCategorySlug,
            title,
            excerpt,
            body_markdown: bodyMarkdown,
            cover_image_url: coverImageUrl.trim() ? coverImageUrl.trim() : null,
            status,
            published_at: fromDateTimeLocal(publishedAt),
            reading_time_min: parsedReadTime,
            related_category_slug: relatedCategorySlug ? relatedCategorySlug : null,
            related_comparison_slug: relatedComparisonSlug ? relatedComparisonSlug : null,
            related_product_ids: relatedProductIds,
            tag_slugs: tagSlugs,
        };
        if (coverSourceUrl.trim()) {
            payload.cover_source_url = coverSourceUrl.trim();
        }

        const options = {
            preserveScroll: true,
            onError: (errs: Record<string, string>) => setErrors(errs),
            onSuccess: () => {
                setCoverSourceUrl('');
            },
            onFinish: () => setProcessing(false),
        };

        if (isEdit) {
            router.put(`/admin/blog/${post.id}`, payload as never, options);
        } else {
            payload.slug = slug.trim();
            router.post('/admin/blog', payload as never, options);
        }
    };

    const trimmedCoverUrl = coverImageUrl.trim();
    const previewSrc = trimmedCoverUrl
        ? trimmedCoverUrl.startsWith('http')
            ? trimmedCoverUrl
            : (post?.coverPreviewUrl ?? null)
        : null;
    const pageTitle = isEdit ? `Edit Post: ${post.slug}` : 'Create Blog Post';

    return (
        <AdminLayout
            title={pageTitle}
            subtitle="Localized Markdown editor (en / id / ja / ar) with cover mirroring and catalog relations"
            actions={
                <>
                    <Button render={<Link href="/admin/blog" />} variant="outline" size="sm" className="font-mono">
                        <ArrowLeft className="size-3.5 rtl-mirror" />
                        <span>All Posts</span>
                    </Button>
                    {isEdit && post.status === 'published' && (
                        <Button
                            render={<Link href={`/${locale}/blog/${post.slug}`} />}
                            variant="outline"
                            size="sm"
                            className="font-mono"
                        >
                            <span>View Live</span>
                            <ArrowUpRight className="size-3.5" />
                        </Button>
                    )}
                    {isEdit && <ConfirmDeleteButton url={`/admin/blog/${post.id}`} size="sm" />}
                </>
            }
        >
            <Head title={`${pageTitle} — PICAPARE Admin`} />

            <form onSubmit={handleSubmit} className="grid grid-cols-1 gap-6 xl:grid-cols-12">
                <div className="space-y-6 xl:col-span-8">
                    <section className="border border-border bg-card">
                        <div className="flex flex-wrap items-center justify-between gap-2 border-b border-border bg-muted/30 px-4 py-3">
                            <div className="flex items-center gap-1 border border-border bg-background">
                                {ADMIN_LOCALES.map((loc) => {
                                    const filled = title[loc].trim().length > 0 || bodyMarkdown[loc].trim().length > 0;
                                    return (
                                        <button
                                            key={loc}
                                            type="button"
                                            onClick={() => setActiveLocale(loc)}
                                            className={cn(
                                                'px-3 py-1.5 font-mono text-xs tracking-wider uppercase transition-colors',
                                                activeLocale === loc
                                                    ? 'bg-foreground text-background'
                                                    : 'text-muted-foreground hover:bg-muted hover:text-foreground',
                                            )}
                                        >
                                            {loc}
                                            {filled && activeLocale !== loc ? '*' : ''}
                                        </button>
                                    );
                                })}
                            </div>
                            <Button
                                type="button"
                                variant="outline"
                                size="xs"
                                onClick={() => setShowPreview((prev) => !prev)}
                                className="font-mono"
                            >
                                {showPreview ? <PenLine className="size-3" /> : <Eye className="size-3" />}
                                <span>{showPreview ? 'Write' : 'Preview Markdown'}</span>
                            </Button>
                        </div>

                        <div className="space-y-4 p-5" dir={activeLocale === 'ar' ? 'rtl' : 'ltr'}>
                            <div className="space-y-1">
                                <Label htmlFor="blog-title" className="font-mono text-[11px] uppercase">
                                    Title ({activeLocale.toUpperCase()})
                                </Label>
                                <Input
                                    id="blog-title"
                                    value={title[activeLocale]}
                                    placeholder={`Post title (${activeLocale.toUpperCase()})`}
                                    onChange={(event) => {
                                        const val = event.target.value;
                                        setTitle((prev) => ({ ...prev, [activeLocale]: val }));
                                        if (!isEdit && activeLocale === 'en' && !slug) {
                                            setSlug(slugify(val));
                                        }
                                    }}
                                    className="h-9 text-sm"
                                />
                                <FieldError message={errors.title} />
                            </div>

                            <div className="space-y-1">
                                <Label htmlFor="blog-excerpt" className="font-mono text-[11px] uppercase">
                                    Excerpt ({activeLocale.toUpperCase()})
                                </Label>
                                <Textarea
                                    id="blog-excerpt"
                                    rows={2}
                                    value={excerpt[activeLocale]}
                                    placeholder={`Short summary (${activeLocale.toUpperCase()})`}
                                    onChange={(event) =>
                                        setExcerpt((prev) => ({ ...prev, [activeLocale]: event.target.value }))
                                    }
                                />
                                <FieldError message={errors.excerpt} />
                            </div>

                            <div className="space-y-1">
                                <Label htmlFor="blog-body" className="font-mono text-[11px] uppercase">
                                    Body Markdown ({activeLocale.toUpperCase()})
                                </Label>
                                {showPreview ? (
                                    <div className="min-h-72 border border-border bg-background p-4">
                                        {bodyMarkdown[activeLocale].trim() ? (
                                            <MarkdownBody markdown={bodyMarkdown[activeLocale]} />
                                        ) : (
                                            <p className="font-mono text-xs text-muted-foreground">
                                                Nothing to preview for {activeLocale.toUpperCase()}.
                                            </p>
                                        )}
                                    </div>
                                ) : (
                                    <Textarea
                                        id="blog-body"
                                        rows={16}
                                        value={bodyMarkdown[activeLocale]}
                                        placeholder={`# Heading\n\nWrite Markdown content in ${activeLocale.toUpperCase()}...`}
                                        onChange={(event) =>
                                            setBodyMarkdown((prev) => ({
                                                ...prev,
                                                [activeLocale]: event.target.value,
                                            }))
                                        }
                                        className="min-h-72 font-mono text-xs"
                                    />
                                )}
                                <FieldError message={errors.body_markdown} />
                            </div>
                        </div>
                    </section>

                    <section className="space-y-4 border border-border bg-card p-5">
                        <h2 className="border-b border-border pb-2 font-mono text-xs font-semibold tracking-wider uppercase">
                            Cover Image (S3 WebP Mirror)
                        </h2>

                        <div className="grid grid-cols-1 gap-4 sm:grid-cols-12">
                            <div className="sm:col-span-5">
                                <ProductImage
                                    src={previewSrc}
                                    alt={title.en || slug || 'Cover preview'}
                                    categorySlug="article"
                                    className="aspect-[16/9] w-full border border-border"
                                />
                            </div>
                            <div className="space-y-3 sm:col-span-7">
                                <div className="space-y-1">
                                    <Label htmlFor="blog-cover-url" className="font-mono text-[10px] uppercase">
                                        Current Cover Path / URL
                                    </Label>
                                    <div className="flex gap-1">
                                        <Input
                                            id="blog-cover-url"
                                            value={coverImageUrl}
                                            placeholder="Clear to remove cover image"
                                            onChange={(event) => setCoverImageUrl(event.target.value)}
                                            className="font-mono"
                                        />
                                        {coverImageUrl && (
                                            <Button
                                                type="button"
                                                variant="outline"
                                                size="icon"
                                                onClick={() => setCoverImageUrl('')}
                                                aria-label="Clear cover image URL"
                                            >
                                                <X className="size-3.5" />
                                            </Button>
                                        )}
                                    </div>
                                    <FieldError message={errors.cover_image_url} />
                                </div>

                                <div className="space-y-1">
                                    <Label htmlFor="blog-cover-source" className="font-mono text-[10px] uppercase">
                                        <span className="inline-flex items-center gap-1">
                                            <Globe className="size-3" />
                                            Mirror from HTTPS URL (applied on Save)
                                        </span>
                                    </Label>
                                    <Input
                                        id="blog-cover-source"
                                        type="url"
                                        value={coverSourceUrl}
                                        placeholder="https://example.com/cover.png"
                                        onChange={(event) => {
                                            setCoverSourceUrl(event.target.value);
                                            if (event.target.value) setCoverFile(null);
                                        }}
                                        className="font-mono"
                                    />
                                    <FieldError message={errors.cover_source_url} />
                                </div>

                                <div className="space-y-1">
                                    <Label htmlFor="blog-cover-file" className="font-mono text-[10px] uppercase">
                                        <span className="inline-flex items-center gap-1">
                                            <Upload className="size-3" />
                                            Upload Cover File (max 5 MB)
                                        </span>
                                    </Label>
                                    <div className="flex flex-wrap gap-2">
                                        <Input
                                            ref={coverFileRef}
                                            id="blog-cover-file"
                                            type="file"
                                            accept="image/*"
                                            onChange={(event) => {
                                                const picked = event.target.files?.[0] ?? null;
                                                setCoverFile(picked);
                                                if (picked) setCoverSourceUrl('');
                                            }}
                                            className="flex-1"
                                        />
                                        {isEdit && (
                                            <Button
                                                type="button"
                                                variant="outline"
                                                size="sm"
                                                disabled={!coverFile || coverUploading}
                                                onClick={handleUploadCoverOnly}
                                                className="font-mono"
                                            >
                                                {coverUploading ? 'Uploading...' : 'Upload Now'}
                                            </Button>
                                        )}
                                    </div>
                                    <FieldError message={errors.cover_file} />
                                </div>
                            </div>
                        </div>
                    </section>
                </div>

                <aside className="space-y-6 xl:col-span-4">
                    <section className="space-y-4 border border-border bg-card p-4">
                        <h2 className="border-b border-border pb-2 font-mono text-xs font-semibold tracking-wider uppercase">
                            Publishing
                        </h2>

                        <div className="space-y-1">
                            <Label htmlFor="blog-slug" className="font-mono text-[11px] uppercase">
                                Slug *
                            </Label>
                            <Input
                                id="blog-slug"
                                required
                                disabled={isEdit}
                                value={slug}
                                onChange={(event) => setSlug(event.target.value)}
                                placeholder="best-flagships-2026"
                                className="font-mono"
                            />
                            <FieldError message={errors.slug} />
                        </div>

                        <div className="space-y-1">
                            <Label htmlFor="blog-category" className="font-mono text-[11px] uppercase">
                                Blog Category *
                            </Label>
                            <select
                                id="blog-category"
                                required
                                value={blogCategorySlug}
                                onChange={(event) => setBlogCategorySlug(event.target.value)}
                                className="h-8 w-full rounded-none border border-input bg-background px-2 font-mono text-xs"
                            >
                                {blogCategories.length === 0 && <option value="">Create a category first</option>}
                                {blogCategories.map((cat) => (
                                    <option key={cat.slug} value={cat.slug}>
                                        {cat.nameEn} ({cat.slug})
                                    </option>
                                ))}
                            </select>
                            <FieldError message={errors.blog_category_slug} />
                        </div>

                        <div className="space-y-1">
                            <Label htmlFor="blog-status" className="font-mono text-[11px] uppercase">
                                Status
                            </Label>
                            <select
                                id="blog-status"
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
                            <FieldError message={errors.status} />
                        </div>

                        <div className="space-y-1">
                            <Label htmlFor="blog-published" className="font-mono text-[11px] uppercase">
                                Published At (UTC)
                            </Label>
                            <Input
                                id="blog-published"
                                type="datetime-local"
                                value={publishedAt}
                                onChange={(event) => setPublishedAt(event.target.value)}
                                className="font-mono"
                            />
                            <FieldError message={errors.published_at} />
                        </div>

                        <div className="space-y-1">
                            <Label htmlFor="blog-readtime" className="font-mono text-[11px] uppercase">
                                Reading Time (min)
                            </Label>
                            <Input
                                id="blog-readtime"
                                type="number"
                                min={1}
                                step={1}
                                value={readingTimeMin}
                                placeholder="Auto-estimated if blank"
                                onChange={(event) => setReadingTimeMin(event.target.value)}
                                className="font-mono"
                            />
                            <FieldError message={errors.reading_time_min} />
                        </div>

                        <Button
                            type="submit"
                            disabled={processing || blogCategories.length === 0}
                            className="w-full font-mono uppercase"
                        >
                            {processing ? 'Saving...' : isEdit ? 'Save Post' : 'Create Post'}
                        </Button>
                    </section>

                    <section className="space-y-3 border border-border bg-card p-4">
                        <div className="flex items-center justify-between border-b border-border pb-2">
                            <h2 className="font-mono text-xs font-semibold tracking-wider uppercase">
                                Tags ({tagSlugs.length})
                            </h2>
                            {tagSlugs.length > 0 && (
                                <Button
                                    type="button"
                                    variant="ghost"
                                    size="xs"
                                    onClick={() => setTagSlugs([])}
                                    className="font-mono text-[10px]"
                                >
                                    Clear all
                                </Button>
                            )}
                        </div>
                        {blogTags.length === 0 ? (
                            <p className="font-mono text-[11px] text-muted-foreground">
                                No tags yet.{' '}
                                <Link href="/admin/blog/taxonomies" className="underline">
                                    Manage taxonomies
                                </Link>
                            </p>
                        ) : (
                            <div className="flex flex-wrap gap-1.5">
                                {blogTags.map((tag) => {
                                    const active = tagSlugs.includes(tag.slug);
                                    return (
                                        <button
                                            key={tag.slug}
                                            type="button"
                                            onClick={() => toggleTag(tag.slug)}
                                            className={`border px-2 py-1 font-mono text-[11px] transition-colors ${
                                                active
                                                    ? 'border-primary bg-primary text-primary-foreground'
                                                    : 'border-border bg-background text-muted-foreground hover:text-foreground'
                                            }`}
                                        >
                                            {tag.nameEn || tag.slug}
                                        </button>
                                    );
                                })}
                            </div>
                        )}
                        <FieldError message={errors.tag_slugs} />
                    </section>

                    <section className="space-y-4 border border-border bg-card p-4">
                        <h2 className="border-b border-border pb-2 font-mono text-xs font-semibold tracking-wider uppercase">
                            Catalog Relations
                        </h2>

                        <div className="space-y-1">
                            <Label htmlFor="blog-rel-cat" className="font-mono text-[11px] uppercase">
                                Related Category
                            </Label>
                            <select
                                id="blog-rel-cat"
                                value={relatedCategorySlug}
                                onChange={(event) => setRelatedCategorySlug(event.target.value)}
                                className="h-8 w-full rounded-none border border-input bg-background px-2 font-mono text-xs"
                            >
                                <option value="">None</option>
                                {catalogCategories.map((cat) => (
                                    <option key={cat.slug} value={cat.slug}>
                                        {cat.nameEn} ({cat.slug})
                                    </option>
                                ))}
                            </select>
                            <FieldError message={errors.related_category_slug} />
                        </div>

                        <div className="space-y-1">
                            <Label htmlFor="blog-rel-comp" className="font-mono text-[11px] uppercase">
                                Related Comparison
                            </Label>
                            <select
                                id="blog-rel-comp"
                                value={relatedComparisonSlug}
                                onChange={(event) => setRelatedComparisonSlug(event.target.value)}
                                className="h-8 w-full rounded-none border border-input bg-background px-2 font-mono text-xs"
                            >
                                <option value="">None</option>
                                {comparisons.map((comp) => (
                                    <option key={comp.shortSlug} value={comp.shortSlug}>
                                        {comp.titleEn || comp.shortSlug} ({comp.shortSlug})
                                    </option>
                                ))}
                            </select>
                            <FieldError message={errors.related_comparison_slug} />
                        </div>

                        <div className="space-y-2">
                            <div className="flex items-center justify-between">
                                <Label className="font-mono text-[11px] uppercase">
                                    Related Products ({relatedProductIds.length})
                                </Label>
                                {relatedProductIds.length > 0 && (
                                    <button
                                        type="button"
                                        onClick={() => setRelatedProductIds([])}
                                        className="font-mono text-[10px] text-muted-foreground underline hover:text-foreground"
                                    >
                                        Clear
                                    </button>
                                )}
                            </div>
                            <div className="relative">
                                <Search className="pointer-events-none absolute top-1/2 start-2 size-3 -translate-y-1/2 text-muted-foreground" />
                                <Input
                                    value={productSearch}
                                    onChange={(event) => setProductSearch(event.target.value)}
                                    placeholder="Filter products..."
                                    className="h-7 ps-7 text-xs"
                                />
                            </div>
                            <div className="max-h-48 space-y-1 overflow-y-auto border border-border bg-background p-2">
                                {filteredProducts.length === 0 ? (
                                    <p className="font-mono text-[10px] text-muted-foreground">No matching products.</p>
                                ) : (
                                    filteredProducts.map((prod) => {
                                        const checked = relatedProductIds.includes(prod.id);
                                        return (
                                            <label
                                                key={prod.id}
                                                className="flex cursor-pointer items-center justify-between gap-2 px-1.5 py-1 text-xs hover:bg-muted/60"
                                            >
                                                <span className="flex min-w-0 items-center gap-2">
                                                    <input
                                                        type="checkbox"
                                                        checked={checked}
                                                        onChange={() => toggleRelatedProduct(prod.id)}
                                                        className="size-3.5 shrink-0 accent-primary"
                                                    />
                                                    <span className="truncate">{prod.name}</span>
                                                </span>
                                                <Badge
                                                    variant="outline"
                                                    className="shrink-0 font-mono text-[9px] uppercase"
                                                >
                                                    {prod.status}
                                                </Badge>
                                            </label>
                                        );
                                    })
                                )}
                            </div>
                            <FieldError message={errors.related_product_ids} />
                        </div>
                    </section>
                </aside>
            </form>
        </AdminLayout>
    );
}

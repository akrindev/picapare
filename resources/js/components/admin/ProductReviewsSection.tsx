import { router } from '@inertiajs/react';
import { ExternalLink, Pencil, Plus, Search, X } from 'lucide-react';
import { type FormEvent, useState } from 'react';
import {
    ADMIN_LOCALES,
    ConfirmDeleteButton,
    emptyLocalizedText,
    FieldError,
    LocalizedField,
    toEditableLocalizedText,
    type EditableLocalizedText,
} from '@/components/admin/shared';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { ProductImage } from '@/components/ui/product-image';
import type { LocalizedText, ReviewPlatform } from '@/types/picapare';

export interface AdminProductReview {
    id: number;
    platform: ReviewPlatform;
    url: string;
    canonicalUrl: string;
    embedId: string | null;
    title: string;
    creatorName: string | null;
    thumbnailUrl: string | null;
    locale: string | null;
    verdictSummary: LocalizedText;
    sortOrder: number;
}

interface ReviewSearchResult {
    platform: ReviewPlatform;
    url: string;
    canonicalUrl: string;
    embedId: string | null;
    title: string;
    creatorName: string | null;
    thumbnailUrl: string | null;
}

interface ReviewSearchResponse {
    provider: string;
    query: string;
    cached: boolean;
    ttlHours: number;
    results: ReviewSearchResult[];
}

const PLATFORMS: ReviewPlatform[] = ['youtube', 'tiktok', 'instagram', 'article', 'other'];

export function ProductReviewsSection({
    productId,
    productName,
    reviews,
}: {
    productId: number;
    productName: string;
    reviews: AdminProductReview[];
}) {
    const [searchQuery, setSearchQuery] = useState(`${productName} review`);
    const [searchPlatform, setSearchPlatform] = useState<string>('');
    const [searchLocale, setSearchLocale] = useState<string>('');
    const [searching, setSearching] = useState(false);
    const [searchError, setSearchError] = useState<string | null>(null);
    const [searchData, setSearchData] = useState<ReviewSearchResponse | null>(null);
    const [attachingUrl, setAttachingUrl] = useState<string | null>(null);

    const [formOpen, setFormOpen] = useState(false);
    const [editingId, setEditingId] = useState<number | null>(null);
    const [url, setUrl] = useState('');
    const [title, setTitle] = useState('');
    const [creatorName, setCreatorName] = useState('');
    const [thumbnailUrl, setThumbnailUrl] = useState('');
    const [reviewLocale, setReviewLocale] = useState('');
    const [verdictSummary, setVerdictSummary] = useState<EditableLocalizedText>(() => emptyLocalizedText());
    const [sortOrder, setSortOrder] = useState(String(reviews.length));
    const [errors, setErrors] = useState<Record<string, string>>({});
    const [processing, setProcessing] = useState(false);

    const attachedCanonicalUrls = new Set(reviews.map((rev) => rev.canonicalUrl));

    const handleSearch = async (event: FormEvent) => {
        event.preventDefault();
        setSearching(true);
        setSearchError(null);

        const params = new URLSearchParams();
        if (searchQuery.trim()) params.set('q', searchQuery.trim());
        if (searchPlatform) params.set('platform', searchPlatform);
        if (searchLocale) params.set('locale', searchLocale);
        params.set('limit', '10');

        try {
            const response = await fetch(`/admin/products/${productId}/reviews/search?${params.toString()}`, {
                headers: { Accept: 'application/json' },
                credentials: 'same-origin',
            });
            const body = (await response.json().catch(() => null)) as
                | ReviewSearchResponse
                | { message?: string }
                | null;

            if (!response.ok) {
                const msg =
                    body && 'message' in body && typeof body.message === 'string'
                        ? body.message
                        : `Review search failed (HTTP ${response.status}).`;
                setSearchError(msg);
                setSearchData(null);
                return;
            }

            if (body && 'results' in body) {
                setSearchData(body);
            } else {
                setSearchError('Unexpected response format from review search.');
            }
        } catch {
            setSearchError('Network error while searching for reviews.');
        } finally {
            setSearching(false);
        }
    };

    const handleQuickAttach = (result: ReviewSearchResult) => {
        setAttachingUrl(result.canonicalUrl);
        setErrors({});
        router.post(
            `/admin/products/${productId}/reviews`,
            {
                url: result.url,
                title: result.title,
                creator_name: result.creatorName ?? null,
                thumbnail_url: result.thumbnailUrl ?? null,
                locale: searchLocale || null,
                verdict_summary: {},
                sort_order: reviews.length,
            },
            {
                preserveScroll: true,
                onError: (errs) => setErrors(errs),
                onFinish: () => setAttachingUrl(null),
            },
        );
    };

    const openCreate = () => {
        setEditingId(null);
        setUrl('');
        setTitle('');
        setCreatorName('');
        setThumbnailUrl('');
        setReviewLocale('');
        setVerdictSummary(emptyLocalizedText());
        setSortOrder(String(reviews.length));
        setErrors({});
        setFormOpen(true);
    };

    const openEdit = (rev: AdminProductReview) => {
        setEditingId(rev.id);
        setUrl(rev.url);
        setTitle(rev.title);
        setCreatorName(rev.creatorName ?? '');
        setThumbnailUrl(rev.thumbnailUrl ?? '');
        setReviewLocale(rev.locale ?? '');
        setVerdictSummary(toEditableLocalizedText(rev.verdictSummary));
        setSortOrder(String(rev.sortOrder));
        setErrors({});
        setFormOpen(true);
    };

    const handleSubmit = (event: FormEvent) => {
        event.preventDefault();
        setProcessing(true);
        setErrors({});

        const payload = {
            url: url.trim(),
            title: title.trim(),
            creator_name: creatorName.trim() ? creatorName.trim() : null,
            thumbnail_url: thumbnailUrl.trim() ? thumbnailUrl.trim() : null,
            locale: reviewLocale.trim() ? reviewLocale.trim() : null,
            verdict_summary: verdictSummary,
            sort_order: Math.trunc(Number(sortOrder) || 0),
        };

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
            router.put(`/admin/products/${productId}/reviews/${editingId}`, payload, options);
        } else {
            router.post(`/admin/products/${productId}/reviews`, payload, options);
        }
    };

    return (
        <div className="space-y-6">
            <section className="space-y-4 border border-border bg-card p-4">
                <div className="flex flex-wrap items-center justify-between gap-2 border-b border-border pb-3">
                    <div>
                        <h2 className="font-mono text-xs font-semibold tracking-wider uppercase">
                            3rd-Party Review Search
                        </h2>
                        <p className="text-xs text-muted-foreground">
                            Search YouTube, TikTok, Instagram, and articles via configured provider with 24h server
                            cache.
                        </p>
                    </div>
                    {searchData && (
                        <div className="flex items-center gap-2">
                            <Badge
                                variant={searchData.cached ? 'secondary' : 'default'}
                                className="font-mono text-[10px] tracking-widest uppercase"
                            >
                                {searchData.cached ? `CACHED (${searchData.ttlHours}H)` : 'LIVE'}
                            </Badge>
                            <Badge variant="outline" className="font-mono text-[10px] uppercase">
                                {searchData.provider}
                            </Badge>
                        </div>
                    )}
                </div>

                <form onSubmit={(event) => void handleSearch(event)} className="grid grid-cols-1 gap-3 md:grid-cols-12">
                    <div className="space-y-1 md:col-span-5">
                        <Label htmlFor="review-search-q" className="font-mono text-[10px] uppercase">
                            Query
                        </Label>
                        <Input
                            id="review-search-q"
                            value={searchQuery}
                            onChange={(event) => setSearchQuery(event.target.value)}
                            placeholder={`${productName} review`}
                        />
                    </div>
                    <div className="space-y-1 md:col-span-3">
                        <Label htmlFor="review-search-platform" className="font-mono text-[10px] uppercase">
                            Platform
                        </Label>
                        <select
                            id="review-search-platform"
                            value={searchPlatform}
                            onChange={(event) => setSearchPlatform(event.target.value)}
                            className="h-8 w-full rounded-none border border-input bg-background px-2 font-mono text-xs uppercase"
                        >
                            <option value="">All platforms</option>
                            {PLATFORMS.map((platform) => (
                                <option key={platform} value={platform}>
                                    {platform}
                                </option>
                            ))}
                        </select>
                    </div>
                    <div className="space-y-1 md:col-span-2">
                        <Label htmlFor="review-search-locale" className="font-mono text-[10px] uppercase">
                            Locale
                        </Label>
                        <select
                            id="review-search-locale"
                            value={searchLocale}
                            onChange={(event) => setSearchLocale(event.target.value)}
                            className="h-8 w-full rounded-none border border-input bg-background px-2 font-mono text-xs uppercase"
                        >
                            <option value="">Any</option>
                            {ADMIN_LOCALES.map((loc) => (
                                <option key={loc} value={loc}>
                                    {loc}
                                </option>
                            ))}
                        </select>
                    </div>
                    <div className="flex items-end md:col-span-2">
                        <Button type="submit" disabled={searching} className="w-full font-mono">
                            <Search className="size-3.5" />
                            <span>{searching ? 'Searching...' : 'Search'}</span>
                        </Button>
                    </div>
                </form>

                {searchError && (
                    <div
                        role="alert"
                        className="border border-destructive/40 bg-destructive/10 px-4 py-3 font-mono text-xs text-destructive"
                    >
                        {searchError}
                    </div>
                )}

                {!formOpen && Object.keys(errors).length > 0 && (
                    <div
                        role="alert"
                        className="space-y-1 border border-destructive/40 bg-destructive/10 px-4 py-2 font-mono text-xs text-destructive"
                    >
                        {Object.entries(errors).map(([field, message]) => (
                            <p key={field}>
                                {field}: {message}
                            </p>
                        ))}
                    </div>
                )}

                {searchData && (
                    <div className="space-y-2 border-t border-border pt-3">
                        <p className="font-mono text-[10px] tracking-wider text-muted-foreground uppercase">
                            {searchData.results.length} result{searchData.results.length === 1 ? '' : 's'} for &ldquo;
                            {searchData.query}&rdquo;
                        </p>
                        {searchData.results.length === 0 ? (
                            <p className="py-3 font-mono text-xs text-muted-foreground">
                                No matching reviews found. Try broadening the query or platform filter.
                            </p>
                        ) : (
                            <div className="grid grid-cols-1 gap-2 lg:grid-cols-2">
                                {searchData.results.map((result) => {
                                    const alreadyAttached = attachedCanonicalUrls.has(result.canonicalUrl);
                                    const isAttaching = attachingUrl === result.canonicalUrl;
                                    return (
                                        <div
                                            key={result.canonicalUrl}
                                            className="flex items-start gap-3 border border-border bg-background p-3"
                                        >
                                            <ProductImage
                                                src={result.thumbnailUrl}
                                                alt={result.title}
                                                categorySlug="review"
                                                className="h-16 w-24 shrink-0 border border-border"
                                            />
                                            <div className="min-w-0 flex-1 space-y-1">
                                                <div className="flex flex-wrap items-center gap-1.5">
                                                    <Badge variant="outline" className="font-mono text-[9px] uppercase">
                                                        {result.platform}
                                                    </Badge>
                                                    {result.creatorName && (
                                                        <span className="truncate font-mono text-[10px] text-muted-foreground">
                                                            {result.creatorName}
                                                        </span>
                                                    )}
                                                </div>
                                                <p className="line-clamp-2 text-xs font-medium text-foreground">
                                                    {result.title}
                                                </p>
                                                <div className="flex flex-wrap items-center gap-2 pt-1">
                                                    <Button
                                                        type="button"
                                                        size="xs"
                                                        variant={alreadyAttached ? 'secondary' : 'default'}
                                                        disabled={alreadyAttached || isAttaching}
                                                        onClick={() => handleQuickAttach(result)}
                                                        className="font-mono"
                                                    >
                                                        {alreadyAttached ? (
                                                            'Attached'
                                                        ) : (
                                                            <>
                                                                <Plus className="size-3" />
                                                                <span>
                                                                    {isAttaching ? 'Attaching...' : 'Attach Review'}
                                                                </span>
                                                            </>
                                                        )}
                                                    </Button>
                                                    <a
                                                        href={result.url}
                                                        target="_blank"
                                                        rel="noopener noreferrer"
                                                        className="inline-flex items-center gap-1 font-mono text-[10px] text-muted-foreground hover:text-foreground"
                                                    >
                                                        <ExternalLink className="size-3" />
                                                        <span>Open</span>
                                                    </a>
                                                </div>
                                            </div>
                                        </div>
                                    );
                                })}
                            </div>
                        )}
                    </div>
                )}
            </section>

            <section className="space-y-4">
                <div className="flex flex-wrap items-center justify-between gap-2">
                    <h2 className="font-mono text-xs font-semibold tracking-wider uppercase">
                        Attached Reviews ({reviews.length})
                    </h2>
                    <Button type="button" variant="outline" size="sm" onClick={openCreate} className="font-mono">
                        <Plus className="size-3.5" />
                        <span>Add Manually</span>
                    </Button>
                </div>

                {formOpen && (
                    <form onSubmit={handleSubmit} className="space-y-4 border border-border bg-card p-4">
                        <div className="flex items-center justify-between border-b border-border pb-3">
                            <span className="font-mono text-xs font-semibold tracking-wider uppercase">
                                {editingId !== null ? 'Edit Review' : 'Attach Review Manually'}
                            </span>
                            <Button
                                type="button"
                                variant="ghost"
                                size="icon-xs"
                                onClick={() => {
                                    setFormOpen(false);
                                    setEditingId(null);
                                }}
                                aria-label="Close review form"
                            >
                                <X className="size-4" />
                            </Button>
                        </div>

                        <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
                            <div className="space-y-1">
                                <Label htmlFor="rev-url" className="font-mono text-[11px] uppercase">
                                    URL (http/https)
                                </Label>
                                <Input
                                    id="rev-url"
                                    type="url"
                                    required
                                    value={url}
                                    placeholder="https://www.youtube.com/watch?v=..."
                                    onChange={(event) => setUrl(event.target.value)}
                                    className="font-mono"
                                />
                                <FieldError message={errors.url} />
                            </div>
                            <div className="space-y-1">
                                <Label htmlFor="rev-title" className="font-mono text-[11px] uppercase">
                                    Title
                                </Label>
                                <Input
                                    id="rev-title"
                                    required
                                    value={title}
                                    onChange={(event) => setTitle(event.target.value)}
                                />
                                <FieldError message={errors.title} />
                            </div>
                        </div>

                        <div className="grid grid-cols-1 gap-4 sm:grid-cols-4">
                            <div className="space-y-1 sm:col-span-1">
                                <Label htmlFor="rev-creator" className="font-mono text-[11px] uppercase">
                                    Creator
                                </Label>
                                <Input
                                    id="rev-creator"
                                    value={creatorName}
                                    onChange={(event) => setCreatorName(event.target.value)}
                                />
                                <FieldError message={errors.creator_name} />
                            </div>
                            <div className="space-y-1 sm:col-span-1">
                                <Label htmlFor="rev-locale" className="font-mono text-[11px] uppercase">
                                    Locale
                                </Label>
                                <Input
                                    id="rev-locale"
                                    value={reviewLocale}
                                    placeholder="en / id / ja / ar"
                                    onChange={(event) => setReviewLocale(event.target.value)}
                                    className="font-mono"
                                />
                                <FieldError message={errors.locale} />
                            </div>
                            <div className="space-y-1 sm:col-span-1">
                                <Label htmlFor="rev-thumb" className="font-mono text-[11px] uppercase">
                                    Thumbnail URL
                                </Label>
                                <Input
                                    id="rev-thumb"
                                    type="url"
                                    value={thumbnailUrl}
                                    onChange={(event) => setThumbnailUrl(event.target.value)}
                                    className="font-mono"
                                />
                                <FieldError message={errors.thumbnail_url} />
                            </div>
                            <div className="space-y-1 sm:col-span-1">
                                <Label htmlFor="rev-sort" className="font-mono text-[11px] uppercase">
                                    Sort Order
                                </Label>
                                <Input
                                    id="rev-sort"
                                    type="number"
                                    step={1}
                                    value={sortOrder}
                                    onChange={(event) => setSortOrder(event.target.value)}
                                    className="font-mono"
                                />
                            </div>
                        </div>

                        <LocalizedField
                            idPrefix="rev-verdict"
                            label="Verdict Summary"
                            value={verdictSummary}
                            onChange={setVerdictSummary}
                            multiline
                        />

                        <div className="flex justify-end gap-2">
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
                                {processing ? 'Saving...' : editingId !== null ? 'Update Review' : 'Save Review'}
                            </Button>
                        </div>
                    </form>
                )}

                {reviews.length === 0 ? (
                    <div className="border border-border bg-card p-6 font-mono text-xs text-muted-foreground">
                        No reviews attached yet. Search above or add one manually.
                    </div>
                ) : (
                    <div className="space-y-2">
                        {reviews.map((rev) => (
                            <div
                                key={rev.id}
                                className="flex flex-col gap-3 border border-border bg-card p-3 sm:flex-row sm:items-start"
                            >
                                <ProductImage
                                    src={rev.thumbnailUrl}
                                    alt={rev.title}
                                    categorySlug="review"
                                    className="h-20 w-32 shrink-0 border border-border"
                                />
                                <div className="min-w-0 flex-1 space-y-1">
                                    <div className="flex flex-wrap items-center gap-1.5">
                                        <Badge variant="outline" className="font-mono text-[9px] uppercase">
                                            {rev.platform}
                                        </Badge>
                                        {rev.locale && (
                                            <Badge variant="secondary" className="font-mono text-[9px] uppercase">
                                                {rev.locale}
                                            </Badge>
                                        )}
                                        <span className="font-mono text-[10px] text-muted-foreground">
                                            #{rev.sortOrder}
                                        </span>
                                        {rev.creatorName && (
                                            <span className="font-mono text-[10px] text-muted-foreground">
                                                {rev.creatorName}
                                            </span>
                                        )}
                                    </div>
                                    <h3 className="text-sm font-medium text-foreground">{rev.title}</h3>
                                    <a
                                        href={rev.canonicalUrl}
                                        target="_blank"
                                        rel="noopener noreferrer"
                                        className="inline-flex max-w-full items-center gap-1 truncate font-mono text-[10px] text-muted-foreground hover:text-foreground"
                                    >
                                        <ExternalLink className="size-3 shrink-0" />
                                        <span className="truncate">{rev.canonicalUrl}</span>
                                    </a>
                                    {rev.verdictSummary?.en && (
                                        <p className="text-xs text-muted-foreground">{rev.verdictSummary.en}</p>
                                    )}
                                </div>
                                <div className="flex shrink-0 items-center gap-1">
                                    <Button type="button" variant="outline" size="xs" onClick={() => openEdit(rev)}>
                                        <Pencil className="size-3" />
                                        <span>Edit</span>
                                    </Button>
                                    <ConfirmDeleteButton url={`/admin/products/${productId}/reviews/${rev.id}`} />
                                </div>
                            </div>
                        ))}
                    </div>
                )}
            </section>
        </div>
    );
}

import { Head, Link, router } from '@inertiajs/react';
import { Pencil, Plus, Search, Tags } from 'lucide-react';
import { type FormEvent, useState } from 'react';
import {
    ConfirmDeleteButton,
    formatTimestamp,
    PaginationBar,
    StatusBadge,
    type AdminPagination,
} from '@/components/admin/shared';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { ProductImage } from '@/components/ui/product-image';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { AdminLayout } from '@/layouts/AdminLayout';
import type { SharedProps } from '@/types/picapare';

interface BlogPostRow {
    id: number;
    slug: string;
    title: string;
    status: string;
    coverImageUrl: string | null;
    coverPreviewUrl: string | null;
    readingTimeMin: number;
    publishedAt: string | null;
    updatedAt: string;
    authorName: string;
    category: { id: number; slug: string; name: string };
    tags: Array<{ id: number; slug: string; name: string }>;
}

interface BlogIndexProps extends SharedProps {
    posts: BlogPostRow[];
    pagination: AdminPagination;
    filters: {
        status: string | null;
        q: string;
        page: number;
    };
}

export default function AdminBlogIndex({ posts, pagination, filters }: BlogIndexProps) {
    const [q, setQ] = useState(filters.q ?? '');
    const [status, setStatus] = useState(filters.status ?? '');

    const applyFilters = (nextPage = 1, nextStatus?: string) => {
        const params: Record<string, string | number> = {};
        if (q.trim()) params.q = q.trim();
        const resolvedStatus = nextStatus ?? status;
        if (resolvedStatus) params.status = resolvedStatus;
        if (nextPage > 1) params.page = nextPage;
        router.get('/admin/blog', params, { preserveState: true, replace: true });
    };

    const handleSubmit = (event: FormEvent) => {
        event.preventDefault();
        applyFilters(1);
    };

    return (
        <AdminLayout
            title="Blog Posts"
            subtitle="Localized Markdown editorial guides, buying comparisons, and cover media"
            actions={
                <>
                    <Button
                        render={<Link href="/admin/blog/taxonomies" />}
                        variant="outline"
                        size="sm"
                        className="font-mono"
                    >
                        <Tags className="size-3.5" />
                        <span>Taxonomies</span>
                    </Button>
                    <Button render={<Link href="/admin/blog/create" />} size="sm" className="font-mono">
                        <Plus className="size-3.5" />
                        <span>New Post</span>
                    </Button>
                </>
            }
        >
            <Head title="Admin Blog — PICAPARE" />

            <div className="space-y-4">
                <form
                    onSubmit={handleSubmit}
                    className="grid grid-cols-1 gap-3 border border-border bg-card p-4 md:grid-cols-12"
                >
                    <div className="relative md:col-span-7">
                        <Search className="pointer-events-none absolute top-1/2 start-2.5 size-3.5 -translate-y-1/2 text-muted-foreground" />
                        <Input
                            value={q}
                            onChange={(event) => setQ(event.target.value)}
                            placeholder="Filter by slug..."
                            className="ps-8 font-mono"
                        />
                    </div>
                    <div className="md:col-span-3">
                        <select
                            value={status}
                            onChange={(event) => {
                                const next = event.target.value;
                                setStatus(next);
                                applyFilters(1, next);
                            }}
                            aria-label="Filter by status"
                            className="h-8 w-full rounded-none border border-input bg-background px-2 font-mono text-xs uppercase"
                        >
                            <option value="">All statuses</option>
                            <option value="draft">Draft</option>
                            <option value="published">Published</option>
                            <option value="archived">Archived</option>
                        </select>
                    </div>
                    <div className="flex gap-2 md:col-span-2">
                        <Button type="submit" size="sm" className="flex-1 font-mono">
                            Filter
                        </Button>
                        <Button
                            type="button"
                            variant="outline"
                            size="sm"
                            onClick={() => {
                                setQ('');
                                setStatus('');
                                router.get('/admin/blog', {}, { preserveState: true, replace: true });
                            }}
                            className="font-mono"
                        >
                            Reset
                        </Button>
                    </div>
                </form>

                <div>
                    <div className="border border-border bg-card">
                        {posts.length === 0 ? (
                            <p className="p-8 text-center font-mono text-xs text-muted-foreground">
                                No blog posts found.
                            </p>
                        ) : (
                            <Table>
                                <TableHeader>
                                    <TableRow>
                                        <TableHead>Post</TableHead>
                                        <TableHead>Category</TableHead>
                                        <TableHead>Tags</TableHead>
                                        <TableHead>Status</TableHead>
                                        <TableHead>Read Time</TableHead>
                                        <TableHead>Published</TableHead>
                                        <TableHead className="text-end">Actions</TableHead>
                                    </TableRow>
                                </TableHeader>
                                <TableBody>
                                    {posts.map((post) => (
                                        <TableRow key={post.id}>
                                            <TableCell className="whitespace-normal">
                                                <div className="flex items-center gap-3">
                                                    <ProductImage
                                                        src={post.coverPreviewUrl}
                                                        alt={post.title}
                                                        categorySlug="article"
                                                        className="h-11 w-16 shrink-0 border border-border"
                                                    />
                                                    <div className="min-w-0">
                                                        <Link
                                                            href={`/admin/blog/${post.id}/edit`}
                                                            className="font-medium text-foreground hover:text-primary"
                                                        >
                                                            {post.title || post.slug}
                                                        </Link>
                                                        <div className="font-mono text-[10px] text-muted-foreground">
                                                            {post.slug} · {post.authorName}
                                                        </div>
                                                    </div>
                                                </div>
                                            </TableCell>
                                            <TableCell className="font-mono text-xs text-muted-foreground">
                                                {post.category.name}
                                            </TableCell>
                                            <TableCell className="whitespace-normal">
                                                <div className="flex flex-wrap gap-1">
                                                    {post.tags.length === 0 ? (
                                                        <span className="font-mono text-[10px] text-muted-foreground">
                                                            —
                                                        </span>
                                                    ) : (
                                                        post.tags.map((tag) => (
                                                            <Badge
                                                                key={tag.id}
                                                                variant="outline"
                                                                className="font-mono text-[9px]"
                                                            >
                                                                {tag.name}
                                                            </Badge>
                                                        ))
                                                    )}
                                                </div>
                                            </TableCell>
                                            <TableCell>
                                                <StatusBadge status={post.status} />
                                            </TableCell>
                                            <TableCell className="font-mono text-xs">{post.readingTimeMin}m</TableCell>
                                            <TableCell className="font-mono text-[11px] text-muted-foreground">
                                                {formatTimestamp(post.publishedAt ?? post.updatedAt)}
                                            </TableCell>
                                            <TableCell className="text-end">
                                                <div className="inline-flex items-center gap-1">
                                                    <Button
                                                        render={<Link href={`/admin/blog/${post.id}/edit`} />}
                                                        variant="outline"
                                                        size="xs"
                                                    >
                                                        <Pencil className="size-3" />
                                                        <span>Edit</span>
                                                    </Button>
                                                    <ConfirmDeleteButton url={`/admin/blog/${post.id}`} />
                                                </div>
                                            </TableCell>
                                        </TableRow>
                                    ))}
                                </TableBody>
                            </Table>
                        )}
                    </div>
                    <PaginationBar pagination={pagination} onPageChange={(nextPage) => applyFilters(nextPage)} />
                </div>
            </div>
        </AdminLayout>
    );
}

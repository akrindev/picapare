import { Head, Link, router } from '@inertiajs/react';
import { Pencil, Plus, Search } from 'lucide-react';
import { type FormEvent, useState } from 'react';
import {
    ConfirmDeleteButton,
    formatTimestamp,
    PaginationBar,
    StatusBadge,
    type AdminBaseProps,
    type AdminPagination,
} from '@/components/admin/shared';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { ProductImage } from '@/components/ui/product-image';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { AdminLayout } from '@/layouts/AdminLayout';

interface ProductRow {
    id: number;
    slug: string;
    name: string;
    modelCode: string;
    canonicalKey: string;
    status: string;
    dataCompleteness: number;
    overallScore: number | null;
    category: { id: number; slug: string; name: string };
    brand: { id: number; slug: string; name: string };
    variantCount: number;
    imageCount: number;
    primaryImageUrl: string | null;
    lockedFields: string[];
    updatedAt: string;
}

interface CategoryFilterOption {
    id: number;
    slug: string;
    name: string;
}

interface ProductsIndexProps extends AdminBaseProps {
    products: ProductRow[];
    pagination: AdminPagination;
    filters: {
        category: string | null;
        status: string | null;
        q: string;
        page: number;
    };
    categories: CategoryFilterOption[];
}

export default function AdminProductsIndex({ products, pagination, filters, categories }: ProductsIndexProps) {
    const [q, setQ] = useState(filters.q ?? '');
    const [category, setCategory] = useState(filters.category ?? '');
    const [status, setStatus] = useState(filters.status ?? '');

    const applyFilters = (nextPage = 1, nextOverrides?: { q?: string; category?: string; status?: string }) => {
        const nextQ = nextOverrides?.q ?? q;
        const nextCategory = nextOverrides?.category ?? category;
        const nextStatus = nextOverrides?.status ?? status;
        const params: Record<string, string | number> = {};
        if (nextQ.trim()) params.q = nextQ.trim();
        if (nextCategory) params.category = nextCategory;
        if (nextStatus) params.status = nextStatus;
        if (nextPage > 1) params.page = nextPage;
        router.get('/admin/products', params, { preserveState: true, replace: true });
    };

    const handleSubmit = (event: FormEvent) => {
        event.preventDefault();
        applyFilters(1);
    };

    const handleReset = () => {
        setQ('');
        setCategory('');
        setStatus('');
        router.get('/admin/products', {}, { preserveState: true, replace: true });
    };

    return (
        <AdminLayout
            title="Products"
            subtitle="Manage catalog entries, specs, variants, S3 media, reviews, and benchmarks"
            actions={
                <Button render={<Link href="/admin/products/create" />} size="sm" className="font-mono">
                    <Plus className="size-3.5" />
                    <span>New Product</span>
                </Button>
            }
        >
            <Head title="Admin Products — PICAPARE" />

            <div className="space-y-4">
                <form
                    onSubmit={handleSubmit}
                    className="grid grid-cols-1 gap-3 border border-border bg-card p-4 md:grid-cols-12"
                >
                    <div className="relative md:col-span-5">
                        <Search className="pointer-events-none absolute top-1/2 start-2.5 size-3.5 -translate-y-1/2 text-muted-foreground" />
                        <Input
                            value={q}
                            onChange={(event) => setQ(event.target.value)}
                            placeholder="Search name, slug, model code, canonical key..."
                            className="ps-8"
                            aria-label="Search products"
                        />
                    </div>
                    <div className="md:col-span-3">
                        <select
                            value={category}
                            onChange={(event) => {
                                const next = event.target.value;
                                setCategory(next);
                                applyFilters(1, { category: next });
                            }}
                            aria-label="Filter by category"
                            className="h-8 w-full rounded-none border border-input bg-background px-2 font-mono text-xs"
                        >
                            <option value="">All categories</option>
                            {categories.map((cat) => (
                                <option key={cat.slug} value={cat.slug}>
                                    {cat.name}
                                </option>
                            ))}
                        </select>
                    </div>
                    <div className="md:col-span-2">
                        <select
                            value={status}
                            onChange={(event) => {
                                const next = event.target.value;
                                setStatus(next);
                                applyFilters(1, { status: next });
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
                    <div className="flex items-center gap-2 md:col-span-2">
                        <Button type="submit" size="sm" className="flex-1 font-mono">
                            Filter
                        </Button>
                        <Button type="button" variant="outline" size="sm" onClick={handleReset} className="font-mono">
                            Reset
                        </Button>
                    </div>
                </form>

                <div>
                    <div className="border border-border bg-card">
                        {products.length === 0 ? (
                            <div className="p-8 text-center font-mono text-xs text-muted-foreground">
                                No products match the active filters.
                            </div>
                        ) : (
                            <Table>
                                <TableHeader>
                                    <TableRow>
                                        <TableHead>Product</TableHead>
                                        <TableHead>Category</TableHead>
                                        <TableHead>Status</TableHead>
                                        <TableHead>Completeness</TableHead>
                                        <TableHead>Score</TableHead>
                                        <TableHead>Variants</TableHead>
                                        <TableHead>Images</TableHead>
                                        <TableHead>Updated</TableHead>
                                        <TableHead className="text-end">Actions</TableHead>
                                    </TableRow>
                                </TableHeader>
                                <TableBody>
                                    {products.map((product) => {
                                        const completeness = Math.round(
                                            Math.max(0, Math.min(100, product.dataCompleteness || 0)),
                                        );
                                        return (
                                            <TableRow key={product.id}>
                                                <TableCell className="whitespace-normal">
                                                    <div className="flex items-center gap-3">
                                                        <ProductImage
                                                            src={product.primaryImageUrl}
                                                            alt={product.name}
                                                            categorySlug={product.category.slug}
                                                            className="size-12 shrink-0 border border-border"
                                                        />
                                                        <div className="min-w-0">
                                                            <Link
                                                                href={`/admin/products/${product.id}/edit`}
                                                                className="font-medium text-foreground hover:text-primary"
                                                            >
                                                                {product.brand.name} {product.name}
                                                            </Link>
                                                            <div className="font-mono text-[10px] text-muted-foreground">
                                                                {product.modelCode} · {product.canonicalKey}
                                                            </div>
                                                        </div>
                                                    </div>
                                                </TableCell>
                                                <TableCell className="font-mono text-xs text-muted-foreground">
                                                    {product.category.name}
                                                </TableCell>
                                                <TableCell>
                                                    <StatusBadge status={product.status} />
                                                </TableCell>
                                                <TableCell>
                                                    <div className="w-24 space-y-1">
                                                        <div className="font-mono text-[10px] text-foreground">
                                                            {completeness}%
                                                        </div>
                                                        <div className="h-1.5 w-full bg-muted">
                                                            <div
                                                                className="h-full bg-primary"
                                                                style={{ width: `${completeness}%` }}
                                                            />
                                                        </div>
                                                    </div>
                                                </TableCell>
                                                <TableCell className="font-mono text-xs font-semibold">
                                                    {typeof product.overallScore === 'number'
                                                        ? product.overallScore.toFixed(1)
                                                        : '—'}
                                                </TableCell>
                                                <TableCell className="font-mono text-xs">
                                                    {product.variantCount}
                                                </TableCell>
                                                <TableCell
                                                    className={
                                                        product.imageCount === 0
                                                            ? 'font-mono text-xs font-semibold text-destructive'
                                                            : 'font-mono text-xs'
                                                    }
                                                >
                                                    {product.imageCount}
                                                </TableCell>
                                                <TableCell className="font-mono text-[11px] text-muted-foreground">
                                                    {formatTimestamp(product.updatedAt)}
                                                </TableCell>
                                                <TableCell className="text-end">
                                                    <div className="inline-flex items-center gap-1">
                                                        <Button
                                                            render={
                                                                <Link href={`/admin/products/${product.id}/edit`} />
                                                            }
                                                            variant="outline"
                                                            size="xs"
                                                        >
                                                            <Pencil className="size-3" />
                                                            <span>Edit</span>
                                                        </Button>
                                                        <ConfirmDeleteButton url={`/admin/products/${product.id}`} />
                                                    </div>
                                                </TableCell>
                                            </TableRow>
                                        );
                                    })}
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

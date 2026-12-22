import { Head, Link } from '@inertiajs/react';
import { Activity, AlertTriangle, ArrowUpRight, KeyRound, Plus } from 'lucide-react';
import { formatTimestamp, StatusBadge, type AdminBaseProps } from '@/components/admin/shared';
import { Button } from '@/components/ui/button';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { AdminLayout } from '@/layouts/AdminLayout';

interface DashboardStats {
    totalProducts: number;
    publishedProducts: number;
    draftProducts: number;
    archivedProducts: number;
    draftWithoutImages: number;
    totalVariants: number;
    totalBlogPosts: number;
    publishedBlogPosts: number;
    featuredComparisons: number;
    activeMcpTokens: number;
}

interface MissingImageDraft {
    id: number;
    slug: string;
    name: string;
    categorySlug: string;
    categoryName: string;
    status: string;
}

interface SyncRunRow {
    id: number;
    connector: string;
    status: string;
    startedAt: string;
    finishedAt: string | null;
    itemsProcessed: number;
    itemsCreated: number;
    itemsUpdated: number;
    itemsSkipped: number;
    errorSummary: string | null;
}

interface ExchangeRateRow {
    baseCurrency: string;
    targetCurrency: string;
    rate: string;
    source: string;
    fetchedAt: string;
}

interface ActiveTokenRow {
    id: number;
    name: string;
    abilities: string[];
    lastUsedAt: string | null;
    expiresAt: string | null;
    createdAt: string;
}

interface DashboardProps extends AdminBaseProps {
    stats: DashboardStats;
    draftsWithoutImages: MissingImageDraft[];
    recentSyncRuns: SyncRunRow[];
    exchangeRates: ExchangeRateRow[];
    lastFxSync: string | null;
    activeTokens: ActiveTokenRow[];
}

export default function AdminDashboard({
    stats,
    draftsWithoutImages,
    recentSyncRuns,
    exchangeRates,
    lastFxSync,
    activeTokens,
}: DashboardProps) {
    const kpis = [
        {
            label: 'Products',
            value: stats.totalProducts,
            detail: `${stats.publishedProducts} pub · ${stats.draftProducts} draft · ${stats.archivedProducts} arch`,
            href: '/admin/products',
        },
        {
            label: 'Drafts Missing Images',
            value: stats.draftWithoutImages,
            detail: 'Require ≥1 image to publish',
            href: '/admin/products?status=draft',
            alert: stats.draftWithoutImages > 0,
        },
        {
            label: 'Variants',
            value: stats.totalVariants,
            detail: `${stats.featuredComparisons} featured comparisons`,
            href: '/admin/comparisons',
        },
        {
            label: 'Blog Posts',
            value: stats.totalBlogPosts,
            detail: `${stats.publishedBlogPosts} published`,
            href: '/admin/blog',
        },
        {
            label: 'Active MCP Tokens',
            value: stats.activeMcpTokens,
            detail: 'Bearer /mcp access',
            href: '/admin/mcp-tokens',
        },
        {
            label: 'Last FX Sync',
            value: lastFxSync ? lastFxSync.slice(0, 10) : 'Never',
            detail: lastFxSync ? formatTimestamp(lastFxSync) : 'Run exchange_rates sync',
            href: '/admin/sync',
            monoSmall: true,
        },
    ];

    return (
        <AdminLayout
            title="Dashboard"
            subtitle="Catalog health, ingestion runs, FX cache, and MCP access overview"
            actions={
                <>
                    <Button render={<Link href="/admin/products/create" />} size="sm" className="font-mono">
                        <Plus className="size-3.5" />
                        <span>New Product</span>
                    </Button>
                    <Button
                        render={<Link href="/admin/blog/create" />}
                        variant="outline"
                        size="sm"
                        className="font-mono"
                    >
                        <Plus className="size-3.5" />
                        <span>New Post</span>
                    </Button>
                </>
            }
        >
            <Head title="Admin Dashboard — PICAPARE" />

            <div className="space-y-6">
                <section className="grid grid-cols-1 gap-px border border-border bg-border sm:grid-cols-2 xl:grid-cols-3">
                    {kpis.map((kpi) => (
                        <Link
                            key={kpi.label}
                            href={kpi.href}
                            className="group flex flex-col justify-between bg-card p-5 transition-colors hover:bg-muted/40"
                        >
                            <div className="flex items-start justify-between gap-2">
                                <span className="font-mono text-[10px] tracking-[0.14em] text-muted-foreground uppercase">
                                    {kpi.label}
                                </span>
                                {kpi.alert ? (
                                    <AlertTriangle className="size-3.5 text-primary" />
                                ) : (
                                    <ArrowUpRight className="size-3.5 text-muted-foreground transition-colors group-hover:text-foreground" />
                                )}
                            </div>
                            <p
                                className={
                                    kpi.monoSmall
                                        ? 'mt-3 font-mono text-2xl font-semibold tracking-tight text-foreground'
                                        : 'mt-3 font-mono text-3xl font-semibold tracking-tight text-foreground'
                                }
                            >
                                {kpi.value}
                            </p>
                            <p className="mt-1 font-mono text-[11px] text-muted-foreground">{kpi.detail}</p>
                        </Link>
                    ))}
                </section>

                <div className="grid grid-cols-1 gap-6 xl:grid-cols-2">
                    <section className="border border-border bg-card">
                        <div className="flex items-center justify-between border-b border-border px-4 py-3">
                            <div className="flex items-center gap-2 font-mono text-xs font-semibold tracking-wider uppercase">
                                <AlertTriangle className="size-3.5 text-primary" />
                                <span>Drafts Missing Images</span>
                            </div>
                            <Link
                                href="/admin/products?status=draft"
                                className="font-mono text-[11px] text-muted-foreground hover:text-foreground"
                            >
                                View all
                            </Link>
                        </div>
                        {draftsWithoutImages.length === 0 ? (
                            <p className="p-6 font-mono text-xs text-muted-foreground">
                                Every draft product has at least one image attached.
                            </p>
                        ) : (
                            <Table>
                                <TableHeader>
                                    <TableRow>
                                        <TableHead>Product</TableHead>
                                        <TableHead>Category</TableHead>
                                        <TableHead>Status</TableHead>
                                        <TableHead className="text-end">Action</TableHead>
                                    </TableRow>
                                </TableHeader>
                                <TableBody>
                                    {draftsWithoutImages.map((draft) => (
                                        <TableRow key={draft.id}>
                                            <TableCell className="whitespace-normal">
                                                <div className="font-medium text-foreground">{draft.name}</div>
                                                <div className="font-mono text-[10px] text-muted-foreground">
                                                    {draft.slug}
                                                </div>
                                            </TableCell>
                                            <TableCell className="font-mono text-xs text-muted-foreground">
                                                {draft.categoryName}
                                            </TableCell>
                                            <TableCell>
                                                <StatusBadge status={draft.status} />
                                            </TableCell>
                                            <TableCell className="text-end">
                                                <Button
                                                    render={<Link href={`/admin/products/${draft.id}/edit`} />}
                                                    variant="outline"
                                                    size="xs"
                                                >
                                                    Upload Image
                                                </Button>
                                            </TableCell>
                                        </TableRow>
                                    ))}
                                </TableBody>
                            </Table>
                        )}
                    </section>

                    <section className="border border-border bg-card">
                        <div className="flex items-center justify-between border-b border-border px-4 py-3">
                            <div className="flex items-center gap-2 font-mono text-xs font-semibold tracking-wider uppercase">
                                <Activity className="size-3.5 text-primary" />
                                <span>Recent Sync Runs</span>
                            </div>
                            <Link
                                href="/admin/sync"
                                className="font-mono text-[11px] text-muted-foreground hover:text-foreground"
                            >
                                Manage sync
                            </Link>
                        </div>
                        {recentSyncRuns.length === 0 ? (
                            <p className="p-6 font-mono text-xs text-muted-foreground">No sync runs recorded yet.</p>
                        ) : (
                            <Table>
                                <TableHeader>
                                    <TableRow>
                                        <TableHead>Connector</TableHead>
                                        <TableHead>Status</TableHead>
                                        <TableHead>Counts</TableHead>
                                        <TableHead>Started</TableHead>
                                    </TableRow>
                                </TableHeader>
                                <TableBody>
                                    {recentSyncRuns.map((run) => (
                                        <TableRow key={run.id}>
                                            <TableCell className="font-mono text-xs">{run.connector}</TableCell>
                                            <TableCell>
                                                <StatusBadge status={run.status} />
                                            </TableCell>
                                            <TableCell className="font-mono text-[11px] text-muted-foreground">
                                                +{run.itemsCreated} / ~{run.itemsUpdated} / ={run.itemsSkipped}
                                            </TableCell>
                                            <TableCell className="font-mono text-[11px] text-muted-foreground">
                                                {formatTimestamp(run.startedAt)}
                                            </TableCell>
                                        </TableRow>
                                    ))}
                                </TableBody>
                            </Table>
                        )}
                    </section>
                </div>

                <div className="grid grid-cols-1 gap-6 xl:grid-cols-2">
                    <section className="border border-border bg-card">
                        <div className="flex items-center justify-between border-b border-border px-4 py-3">
                            <span className="font-mono text-xs font-semibold tracking-wider uppercase">
                                Cached FX Rates (USD Base)
                            </span>
                            <Link
                                href="/admin/sync"
                                className="font-mono text-[11px] text-muted-foreground hover:text-foreground"
                            >
                                Refresh FX
                            </Link>
                        </div>
                        {exchangeRates.length === 0 ? (
                            <p className="p-6 font-mono text-xs text-muted-foreground">No exchange rates cached yet.</p>
                        ) : (
                            <div className="grid grid-cols-2 gap-px bg-border sm:grid-cols-3">
                                {exchangeRates.map((row) => (
                                    <div key={row.targetCurrency} className="bg-card p-3">
                                        <div className="font-mono text-[10px] tracking-widest text-muted-foreground uppercase">
                                            {row.baseCurrency} → {row.targetCurrency}
                                        </div>
                                        <div className="mt-1 font-mono text-sm font-semibold text-foreground">
                                            {row.rate}
                                        </div>
                                        <div className="mt-0.5 font-mono text-[10px] text-muted-foreground">
                                            {row.source}
                                        </div>
                                    </div>
                                ))}
                            </div>
                        )}
                    </section>

                    <section className="border border-border bg-card">
                        <div className="flex items-center justify-between border-b border-border px-4 py-3">
                            <div className="flex items-center gap-2 font-mono text-xs font-semibold tracking-wider uppercase">
                                <KeyRound className="size-3.5 text-primary" />
                                <span>Active MCP Tokens</span>
                            </div>
                            <Link
                                href="/admin/mcp-tokens"
                                className="font-mono text-[11px] text-muted-foreground hover:text-foreground"
                            >
                                Manage tokens
                            </Link>
                        </div>
                        {activeTokens.length === 0 ? (
                            <p className="p-6 font-mono text-xs text-muted-foreground">No active MCP Bearer tokens.</p>
                        ) : (
                            <Table>
                                <TableHeader>
                                    <TableRow>
                                        <TableHead>Name</TableHead>
                                        <TableHead>Last Used</TableHead>
                                        <TableHead>Expires</TableHead>
                                    </TableRow>
                                </TableHeader>
                                <TableBody>
                                    {activeTokens.map((token) => (
                                        <TableRow key={token.id}>
                                            <TableCell className="font-medium">{token.name}</TableCell>
                                            <TableCell className="font-mono text-[11px] text-muted-foreground">
                                                {formatTimestamp(token.lastUsedAt)}
                                            </TableCell>
                                            <TableCell className="font-mono text-[11px] text-muted-foreground">
                                                {token.expiresAt ? formatTimestamp(token.expiresAt) : 'Never'}
                                            </TableCell>
                                        </TableRow>
                                    ))}
                                </TableBody>
                            </Table>
                        )}
                    </section>
                </div>
            </div>
        </AdminLayout>
    );
}

import { Head, router, usePage } from '@inertiajs/react';
import { Play, RefreshCw } from 'lucide-react';
import { useState } from 'react';
import { formatTimestamp, StatusBadge, type AdminBaseProps } from '@/components/admin/shared';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { AdminLayout } from '@/layouts/AdminLayout';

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

interface ConnectorRow {
    key: 'exchange_rates' | 'eprel' | 'structured_feed';
    label: string;
    enrichOnly: boolean;
    configuredSource: string | null;
}

interface SyncIndexProps extends AdminBaseProps {
    syncRuns: SyncRunRow[];
    exchangeRates: ExchangeRateRow[];
    lastFxSync: string | null;
    connectors: ConnectorRow[];
}

export default function AdminSyncIndex({ syncRuns, exchangeRates, lastFxSync, connectors }: SyncIndexProps) {
    const pageErrors = (usePage().props.errors ?? {}) as Record<string, string | undefined>;
    const [busyKey, setBusyKey] = useState<string | null>(null);

    const triggerSync = (connector: string, mode: 'sync' | 'queue') => {
        const token = `${connector}:${mode}`;
        setBusyKey(token);
        router.post(
            '/admin/sync',
            { connector, mode },
            {
                preserveScroll: true,
                onFinish: () => setBusyKey(null),
            },
        );
    };

    return (
        <AdminLayout
            title="Sync Runs"
            subtitle="Manual ingestion triggers, EPREL enrichment, structured feed, and cached FX rates"
        >
            <Head title="Sync Runs — PICAPARE Admin" />

            <div className="space-y-6">
                {pageErrors.connector && (
                    <div
                        role="alert"
                        className="border border-destructive/40 bg-destructive/10 px-4 py-3 font-mono text-xs text-destructive"
                    >
                        {pageErrors.connector}
                    </div>
                )}

                <section className="grid grid-cols-1 gap-px border border-border bg-border lg:grid-cols-3">
                    {connectors.map((connector) => {
                        const isSyncBusy = busyKey === `${connector.key}:sync`;
                        const isQueueBusy = busyKey === `${connector.key}:queue`;
                        return (
                            <div key={connector.key} className="flex flex-col justify-between gap-4 bg-card p-5">
                                <div className="space-y-2">
                                    <div className="flex flex-wrap items-center justify-between gap-2">
                                        <span className="font-mono text-xs font-semibold tracking-wider text-foreground uppercase">
                                            {connector.key}
                                        </span>
                                        {connector.enrichOnly && (
                                            <Badge variant="outline" className="font-mono text-[9px] uppercase">
                                                Enrich Only
                                            </Badge>
                                        )}
                                    </div>
                                    <h2 className="text-sm font-medium text-foreground">{connector.label}</h2>
                                    <p className="break-all font-mono text-[10px] text-muted-foreground">
                                        Source: {connector.configuredSource || 'Not configured'}
                                    </p>
                                </div>
                                <div className="flex flex-wrap gap-2">
                                    <Button
                                        type="button"
                                        size="sm"
                                        disabled={busyKey !== null}
                                        onClick={() => triggerSync(connector.key, 'sync')}
                                        className="flex-1 font-mono"
                                    >
                                        <Play className="size-3" />
                                        <span>{isSyncBusy ? 'Running...' : 'Run Now'}</span>
                                    </Button>
                                    <Button
                                        type="button"
                                        variant="outline"
                                        size="sm"
                                        disabled={busyKey !== null}
                                        onClick={() => triggerSync(connector.key, 'queue')}
                                        className="flex-1 font-mono"
                                    >
                                        <RefreshCw className="size-3" />
                                        <span>{isQueueBusy ? 'Queueing...' : 'Queue Job'}</span>
                                    </Button>
                                </div>
                            </div>
                        );
                    })}
                </section>

                <section className="border border-border bg-card">
                    <div className="flex flex-wrap items-center justify-between gap-2 border-b border-border px-4 py-3">
                        <h2 className="font-mono text-xs font-semibold tracking-wider uppercase">
                            Cached Exchange Rates
                        </h2>
                        <span className="font-mono text-[11px] text-muted-foreground">
                            Last FX sync: {formatTimestamp(lastFxSync)}
                        </span>
                    </div>
                    {exchangeRates.length === 0 ? (
                        <p className="p-6 font-mono text-xs text-muted-foreground">No exchange rates cached yet.</p>
                    ) : (
                        <Table>
                            <TableHeader>
                                <TableRow>
                                    <TableHead>Pair</TableHead>
                                    <TableHead>Rate</TableHead>
                                    <TableHead>Source</TableHead>
                                    <TableHead>Fetched At</TableHead>
                                </TableRow>
                            </TableHeader>
                            <TableBody>
                                {exchangeRates.map((row) => (
                                    <TableRow key={row.targetCurrency}>
                                        <TableCell className="font-mono text-xs font-semibold">
                                            {row.baseCurrency} / {row.targetCurrency}
                                        </TableCell>
                                        <TableCell className="font-mono text-xs">{row.rate}</TableCell>
                                        <TableCell className="font-mono text-xs text-muted-foreground">
                                            {row.source}
                                        </TableCell>
                                        <TableCell className="font-mono text-[11px] text-muted-foreground">
                                            {formatTimestamp(row.fetchedAt)}
                                        </TableCell>
                                    </TableRow>
                                ))}
                            </TableBody>
                        </Table>
                    )}
                </section>

                <section className="border border-border bg-card">
                    <div className="border-b border-border px-4 py-3">
                        <h2 className="font-mono text-xs font-semibold tracking-wider uppercase">
                            Sync Run History ({syncRuns.length})
                        </h2>
                    </div>
                    {syncRuns.length === 0 ? (
                        <p className="p-8 text-center font-mono text-xs text-muted-foreground">
                            No sync runs recorded yet.
                        </p>
                    ) : (
                        <Table>
                            <TableHeader>
                                <TableRow>
                                    <TableHead>ID</TableHead>
                                    <TableHead>Connector</TableHead>
                                    <TableHead>Status</TableHead>
                                    <TableHead>Processed</TableHead>
                                    <TableHead>Created</TableHead>
                                    <TableHead>Updated</TableHead>
                                    <TableHead>Skipped</TableHead>
                                    <TableHead>Started</TableHead>
                                    <TableHead>Finished</TableHead>
                                    <TableHead>Error</TableHead>
                                </TableRow>
                            </TableHeader>
                            <TableBody>
                                {syncRuns.map((run) => (
                                    <TableRow key={run.id}>
                                        <TableCell className="font-mono text-xs text-muted-foreground">
                                            #{run.id}
                                        </TableCell>
                                        <TableCell className="font-mono text-xs font-medium">{run.connector}</TableCell>
                                        <TableCell>
                                            <StatusBadge status={run.status} />
                                        </TableCell>
                                        <TableCell className="font-mono text-xs">{run.itemsProcessed}</TableCell>
                                        <TableCell className="font-mono text-xs">{run.itemsCreated}</TableCell>
                                        <TableCell className="font-mono text-xs">{run.itemsUpdated}</TableCell>
                                        <TableCell className="font-mono text-xs">{run.itemsSkipped}</TableCell>
                                        <TableCell className="font-mono text-[11px] text-muted-foreground">
                                            {formatTimestamp(run.startedAt)}
                                        </TableCell>
                                        <TableCell className="font-mono text-[11px] text-muted-foreground">
                                            {formatTimestamp(run.finishedAt)}
                                        </TableCell>
                                        <TableCell className="max-w-xs whitespace-normal font-mono text-[10px] text-destructive">
                                            {run.errorSummary || '—'}
                                        </TableCell>
                                    </TableRow>
                                ))}
                            </TableBody>
                        </Table>
                    )}
                </section>
            </div>
        </AdminLayout>
    );
}

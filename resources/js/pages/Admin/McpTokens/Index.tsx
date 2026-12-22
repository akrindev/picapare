import { Head, router, usePage } from '@inertiajs/react';
import { KeyRound, Plus, ShieldAlert, Terminal } from 'lucide-react';
import { type FormEvent, useMemo, useState } from 'react';
import {
    ConfirmDeleteButton,
    CopyButton,
    FieldError,
    formatTimestamp,
    fromDateTimeLocal,
    getFlashObject,
} from '@/components/admin/shared';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Switch } from '@/components/ui/switch';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { AdminLayout } from '@/layouts/AdminLayout';
import { cn } from '@/lib/utils';
import type { SharedProps } from '@/types/picapare';

interface AdminTokenRow {
    id: number;
    userId: number;
    name: string;
    abilities: string[];
    lastUsedAt: string | null;
    expiresAt: string | null;
    createdAt: string;
}

interface CreatedTokenFlash {
    id: number;
    name: string;
    token: string;
}

interface HarnessEntry {
    transport?: string;
    cli?: string;
    config?: Record<string, unknown>;
    stdio?: Record<string, unknown>;
    http_alternative?: Record<string, unknown>;
}

interface McpTokensProps extends SharedProps {
    tokens: AdminTokenRow[];
    endpointUrl: string;
    harnessSnippets: Record<string, HarnessEntry>;
}

const HARNESS_META: Array<{ key: string; label: string; note: string }> = [
    { key: 'muse', label: 'Muse', note: 'Streamable HTTP MCP server config' },
    { key: 'grok_bot', label: 'Grok bot', note: 'HTTP bearer config entry' },
    { key: 'openclaw', label: 'OpenClaw', note: 'Nested mcp.servers HTTP block' },
    { key: 'hermes', label: 'Hermes', note: 'Streamable HTTP or local stdio' },
    { key: 'claude_desktop', label: 'Claude Desktop', note: 'Local stdio launcher or HTTP alternative' },
    { key: 'claude_code', label: 'Claude Code', note: 'CLI command, .mcp.json HTTP, or stdio' },
    { key: 'cursor', label: 'Cursor', note: 'mcp.json HTTP or local stdio' },
];

function substituteToken(raw: string, replacement: string | null): string {
    if (!replacement) return raw;
    return raw.split('<YOUR_TOKEN>').join(replacement);
}

export default function AdminMcpTokensIndex({ tokens, endpointUrl, harnessSnippets }: McpTokensProps) {
    const page = usePage<SharedProps>();
    const createdToken = getFlashObject<CreatedTokenFlash>(page, 'createdToken');

    const [name, setName] = useState('');
    const [expiresAt, setExpiresAt] = useState('');
    const [errors, setErrors] = useState<Record<string, string>>({});
    const [processing, setProcessing] = useState(false);

    const availableHarnesses = useMemo(
        () => HARNESS_META.filter((meta) => Boolean(harnessSnippets?.[meta.key])),
        [harnessSnippets],
    );
    const [selectedHarness, setSelectedHarness] = useState<string>(availableHarnesses[0]?.key ?? 'muse');
    const [embedCreatedToken, setEmbedCreatedToken] = useState(false);

    const activeMeta = availableHarnesses.find((meta) => meta.key === selectedHarness) ?? availableHarnesses[0] ?? null;
    const activeSnippet = activeMeta ? harnessSnippets[activeMeta.key] : null;
    const activeTokenValue = createdToken && embedCreatedToken ? createdToken.token : null;

    const handleCreate = (event: FormEvent) => {
        event.preventDefault();
        setProcessing(true);
        setErrors({});
        router.post(
            '/admin/mcp-tokens',
            {
                name: name.trim(),
                expires_at: fromDateTimeLocal(expiresAt),
            },
            {
                preserveScroll: true,
                onError: (errs) => setErrors(errs),
                onSuccess: () => {
                    setName('');
                    setExpiresAt('');
                    setEmbedCreatedToken(false);
                },
                onFinish: () => setProcessing(false),
            },
        );
    };

    const configJson = activeSnippet?.config
        ? substituteToken(JSON.stringify(activeSnippet.config, null, 2), activeTokenValue)
        : null;
    const cliCommand = activeSnippet?.cli ? substituteToken(activeSnippet.cli, activeTokenValue) : null;
    const stdioJson = activeSnippet?.stdio ? JSON.stringify(activeSnippet.stdio, null, 2) : null;
    const httpAltJson = activeSnippet?.http_alternative
        ? substituteToken(JSON.stringify(activeSnippet.http_alternative, null, 2), activeTokenValue)
        : null;

    return (
        <AdminLayout
            title="MCP Tokens"
            subtitle="Issue revocable Bearer tokens for /mcp and copy ready-to-paste AI harness configs"
        >
            <Head title="MCP Tokens — PICAPARE Admin" />

            <div className="space-y-6">
                {createdToken && (
                    <section role="alert" className="space-y-3 border-2 border-primary bg-card p-5">
                        <div className="flex flex-wrap items-center justify-between gap-2">
                            <div className="flex items-center gap-2 font-mono text-xs font-semibold tracking-wider text-primary uppercase">
                                <ShieldAlert className="size-4" />
                                <span>New Token Created: {createdToken.name}</span>
                            </div>
                            <Badge variant="default" className="font-mono text-[10px] uppercase">
                                Shown Once
                            </Badge>
                        </div>
                        <p className="text-xs text-muted-foreground">
                            Copy this plaintext token now and store it securely. Only its SHA-256 hash is kept in the
                            database—it will not be shown again after you leave or reload this page.
                        </p>
                        <div className="flex flex-wrap items-center gap-2 border border-border bg-muted/50 p-3">
                            <code className="min-w-0 flex-1 break-all font-mono text-xs font-semibold text-foreground select-all">
                                {createdToken.token}
                            </code>
                            <CopyButton text={createdToken.token} label="Copy Token" variant="default" size="sm" />
                        </div>
                    </section>
                )}

                <div className="grid grid-cols-1 gap-6 xl:grid-cols-12">
                    <section className="space-y-4 xl:col-span-5">
                        <form onSubmit={handleCreate} className="space-y-4 border border-border bg-card p-5">
                            <div className="flex items-center gap-2 border-b border-border pb-3 font-mono text-xs font-semibold tracking-wider uppercase">
                                <KeyRound className="size-3.5 text-primary" />
                                <span>Create Bearer Token</span>
                            </div>

                            <div className="space-y-1">
                                <Label htmlFor="token-name" className="font-mono text-[11px] uppercase">
                                    Token Name *
                                </Label>
                                <Input
                                    id="token-name"
                                    required
                                    value={name}
                                    placeholder="Claude Code laptop"
                                    onChange={(event) => setName(event.target.value)}
                                />
                                <FieldError message={errors.name} />
                            </div>

                            <div className="space-y-1">
                                <Label htmlFor="token-expires" className="font-mono text-[11px] uppercase">
                                    Expires At (UTC, optional)
                                </Label>
                                <Input
                                    id="token-expires"
                                    type="datetime-local"
                                    value={expiresAt}
                                    onChange={(event) => setExpiresAt(event.target.value)}
                                    className="font-mono"
                                />
                                <p className="text-[11px] text-muted-foreground">
                                    Leave blank for a non-expiring token until manually revoked.
                                </p>
                                <FieldError message={errors.expires_at} />
                            </div>

                            <Button type="submit" disabled={processing} className="w-full font-mono uppercase">
                                <Plus className="size-3.5" />
                                <span>{processing ? 'Generating...' : 'Generate Token'}</span>
                            </Button>
                        </form>

                        <div className="border border-border bg-card">
                            <div className="flex items-center justify-between border-b border-border px-4 py-3">
                                <h2 className="font-mono text-xs font-semibold tracking-wider uppercase">
                                    Active Tokens ({tokens.length})
                                </h2>
                                <span className="font-mono text-[10px] text-muted-foreground">SHA-256 hashed</span>
                            </div>
                            {tokens.length === 0 ? (
                                <p className="p-6 font-mono text-xs text-muted-foreground">No active MCP tokens.</p>
                            ) : (
                                <Table>
                                    <TableHeader>
                                        <TableRow>
                                            <TableHead>Name</TableHead>
                                            <TableHead>Last Used</TableHead>
                                            <TableHead>Expires</TableHead>
                                            <TableHead className="text-end">Action</TableHead>
                                        </TableRow>
                                    </TableHeader>
                                    <TableBody>
                                        {tokens.map((token) => (
                                            <TableRow key={token.id}>
                                                <TableCell className="whitespace-normal">
                                                    <div className="font-medium text-foreground">{token.name}</div>
                                                    <div className="mt-0.5 flex flex-wrap gap-1">
                                                        {(token.abilities ?? []).map((ability) => (
                                                            <Badge
                                                                key={ability}
                                                                variant="outline"
                                                                className="font-mono text-[9px]"
                                                            >
                                                                {ability}
                                                            </Badge>
                                                        ))}
                                                    </div>
                                                </TableCell>
                                                <TableCell className="font-mono text-[10px] text-muted-foreground">
                                                    {formatTimestamp(token.lastUsedAt)}
                                                </TableCell>
                                                <TableCell className="font-mono text-[10px] text-muted-foreground">
                                                    {token.expiresAt ? formatTimestamp(token.expiresAt) : 'Never'}
                                                </TableCell>
                                                <TableCell className="text-end">
                                                    <ConfirmDeleteButton
                                                        url={`/admin/mcp-tokens/${token.id}`}
                                                        label="Revoke"
                                                        confirmLabel="Revoke?"
                                                    />
                                                </TableCell>
                                            </TableRow>
                                        ))}
                                    </TableBody>
                                </Table>
                            )}
                        </div>
                    </section>

                    <section className="space-y-4 border border-border bg-card p-5 xl:col-span-7">
                        <div className="flex flex-wrap items-center justify-between gap-2 border-b border-border pb-3">
                            <div>
                                <div className="flex items-center gap-2 font-mono text-xs font-semibold tracking-wider uppercase">
                                    <Terminal className="size-3.5 text-primary" />
                                    <span>AI Harness Config Switcher</span>
                                </div>
                                <p className="mt-0.5 break-all font-mono text-[11px] text-muted-foreground">
                                    Endpoint: {endpointUrl}
                                </p>
                            </div>
                            {createdToken && (
                                <label className="flex cursor-pointer items-center gap-2 text-xs">
                                    <Switch
                                        size="sm"
                                        checked={embedCreatedToken}
                                        onCheckedChange={setEmbedCreatedToken}
                                    />
                                    <span className="font-mono text-[10px] uppercase">Insert new token</span>
                                </label>
                            )}
                        </div>

                        <div className="flex flex-wrap gap-px border border-border bg-border">
                            {availableHarnesses.map((meta) => {
                                const active = activeMeta?.key === meta.key;
                                return (
                                    <button
                                        key={meta.key}
                                        type="button"
                                        onClick={() => setSelectedHarness(meta.key)}
                                        className={cn(
                                            'px-3 py-2 font-mono text-xs tracking-wide transition-colors',
                                            active
                                                ? 'bg-foreground text-background'
                                                : 'bg-background text-muted-foreground hover:bg-muted hover:text-foreground',
                                        )}
                                    >
                                        {meta.label}
                                    </button>
                                );
                            })}
                        </div>

                        {activeMeta && activeSnippet && (
                            <div className="space-y-4">
                                <div className="flex flex-wrap items-center justify-between gap-2">
                                    <div>
                                        <h3 className="text-sm font-semibold text-foreground">{activeMeta.label}</h3>
                                        <p className="text-xs text-muted-foreground">{activeMeta.note}</p>
                                    </div>
                                    {activeSnippet.transport && (
                                        <Badge variant="outline" className="font-mono text-[10px] uppercase">
                                            {activeSnippet.transport}
                                        </Badge>
                                    )}
                                </div>

                                {cliCommand && (
                                    <div className="space-y-1.5">
                                        <div className="flex items-center justify-between">
                                            <span className="font-mono text-[10px] font-semibold tracking-wider text-muted-foreground uppercase">
                                                CLI Command
                                            </span>
                                            <CopyButton text={cliCommand} label="Copy CLI" />
                                        </div>
                                        <pre className="overflow-x-auto border border-border bg-muted p-3 font-mono text-xs leading-relaxed text-foreground">
                                            <code>{cliCommand}</code>
                                        </pre>
                                    </div>
                                )}

                                {configJson && (
                                    <div className="space-y-1.5">
                                        <div className="flex items-center justify-between">
                                            <span className="font-mono text-[10px] font-semibold tracking-wider text-muted-foreground uppercase">
                                                Primary Config JSON
                                            </span>
                                            <CopyButton text={configJson} label="Copy JSON" />
                                        </div>
                                        <pre className="overflow-x-auto border border-border bg-muted p-3 font-mono text-xs leading-relaxed text-foreground">
                                            <code>{configJson}</code>
                                        </pre>
                                    </div>
                                )}

                                {stdioJson && (
                                    <div className="space-y-1.5">
                                        <div className="flex items-center justify-between">
                                            <span className="font-mono text-[10px] font-semibold tracking-wider text-muted-foreground uppercase">
                                                Local stdio Alternative
                                            </span>
                                            <CopyButton text={stdioJson} label="Copy stdio" />
                                        </div>
                                        <pre className="overflow-x-auto border border-border bg-muted p-3 font-mono text-xs leading-relaxed text-foreground">
                                            <code>{stdioJson}</code>
                                        </pre>
                                    </div>
                                )}

                                {httpAltJson && (
                                    <div className="space-y-1.5">
                                        <div className="flex items-center justify-between">
                                            <span className="font-mono text-[10px] font-semibold tracking-wider text-muted-foreground uppercase">
                                                HTTP Alternative
                                            </span>
                                            <CopyButton text={httpAltJson} label="Copy HTTP" />
                                        </div>
                                        <pre className="overflow-x-auto border border-border bg-muted p-3 font-mono text-xs leading-relaxed text-foreground">
                                            <code>{httpAltJson}</code>
                                        </pre>
                                    </div>
                                )}

                                {!activeTokenValue && (
                                    <p className="border-s-2 border-primary bg-muted/40 py-2 ps-3 font-mono text-[11px] text-muted-foreground">
                                        Replace <code>&lt;YOUR_TOKEN&gt;</code> with a generated plaintext token before
                                        pasting into your harness.
                                    </p>
                                )}
                            </div>
                        )}
                    </section>
                </div>
            </div>
        </AdminLayout>
    );
}

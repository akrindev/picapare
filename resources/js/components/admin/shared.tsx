import { router } from '@inertiajs/react';
import { Check, Copy, Trash2 } from 'lucide-react';
import { useState } from 'react';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Textarea } from '@/components/ui/textarea';
import { cn } from '@/lib/utils';
import type { Currency, Direction, Locale, LocalizedText } from '@/types/picapare';

export interface AdminBaseProps {
    [key: string]: unknown;
    name: string;
    status: string | null;
    locale: Locale;
    dir: Direction;
    currency: Currency;
    lastFxSync: string | null;
}

export const ADMIN_LOCALES: Locale[] = ['en', 'id', 'ja', 'ar'];
export const ADMIN_CURRENCIES: Currency[] = ['USD', 'IDR', 'EUR', 'JPY', 'SAR', 'AED'];

export type EditableLocalizedText = Record<Locale, string>;

export function emptyLocalizedText(): EditableLocalizedText {
    return { en: '', id: '', ja: '', ar: '' };
}

export function toEditableLocalizedText(value: LocalizedText | null | undefined): EditableLocalizedText {
    return {
        en: typeof value?.en === 'string' ? value.en : '',
        id: typeof value?.id === 'string' ? value.id : '',
        ja: typeof value?.ja === 'string' ? value.ja : '',
        ar: typeof value?.ar === 'string' ? value.ar : '',
    };
}

export function localizedDisplay(value: LocalizedText | null | undefined, fallback = ''): string {
    if (!value) return fallback;
    return value.en || value.id || value.ja || value.ar || fallback;
}

export function hasAnyLocalizedText(value: EditableLocalizedText): boolean {
    return ADMIN_LOCALES.some((loc) => value[loc].trim().length > 0);
}

export function getFlashObject<T>(page: unknown, key: string): T | null {
    const flash = (page as { flash?: Record<string, unknown> } | null)?.flash;
    const value = flash?.[key];
    if (!value || typeof value !== 'object') return null;
    return value as T;
}

export function getFlashString(page: unknown, key: string): string | null {
    const flash = (page as { flash?: Record<string, unknown> } | null)?.flash;
    const value = flash?.[key];
    return typeof value === 'string' && value.length > 0 ? value : null;
}

export function slugify(input: string): string {
    return input
        .trim()
        .toLowerCase()
        .replace(/[^a-z0-9]+/g, '-')
        .replace(/^-+|-+$/g, '');
}

export function formatTimestamp(value: string | null | undefined): string {
    if (!value) return '—';
    const parsed = new Date(value);
    if (Number.isNaN(parsed.getTime())) return value;
    return parsed.toISOString().replace('T', ' ').slice(0, 19) + 'Z';
}

export function toDateTimeLocal(value: string | null | undefined): string {
    if (!value) return '';
    const parsed = new Date(value);
    if (Number.isNaN(parsed.getTime())) return '';
    const pad = (n: number) => String(n).padStart(2, '0');
    return `${parsed.getUTCFullYear()}-${pad(parsed.getUTCMonth() + 1)}-${pad(parsed.getUTCDate())}T${pad(parsed.getUTCHours())}:${pad(parsed.getUTCMinutes())}`;
}

export function fromDateTimeLocal(value: string): string | null {
    const trimmed = value.trim();
    if (!trimmed) return null;
    const withSeconds = trimmed.length === 16 ? `${trimmed}:00Z` : trimmed.endsWith('Z') ? trimmed : `${trimmed}Z`;
    const parsed = new Date(withSeconds);
    if (Number.isNaN(parsed.getTime())) return null;
    return parsed.toISOString();
}

export function formatUsdCents(cents: number): string {
    if (!Number.isFinite(cents)) return '$0.00';
    return new Intl.NumberFormat('en-US', {
        style: 'currency',
        currency: 'USD',
    }).format(cents / 100);
}

export function formatMinorHint(currency: Currency): string {
    if (currency === 'IDR' || currency === 'JPY') return 'Whole units';
    return 'Minor units (x100)';
}

export function FieldError({ message }: { message?: string | null }) {
    if (!message) return null;
    return <p className="mt-1 font-mono text-[11px] text-destructive">{message}</p>;
}

export function StatusBadge({ status }: { status: string }) {
    const normalized = status.toLowerCase();
    const variant =
        normalized === 'published' || normalized === 'succeeded'
            ? 'default'
            : normalized === 'failed'
              ? 'destructive'
              : normalized === 'draft' || normalized === 'partial' || normalized === 'running'
                ? 'outline'
                : 'secondary';
    return (
        <Badge variant={variant} className="font-mono text-[10px] tracking-widest uppercase">
            {status}
        </Badge>
    );
}

export interface AdminPagination {
    currentPage: number;
    perPage: number;
    total: number;
    lastPage: number;
}

export function PaginationBar({
    pagination,
    onPageChange,
}: {
    pagination: AdminPagination;
    onPageChange: (page: number) => void;
}) {
    if (pagination.lastPage <= 1 && pagination.total <= pagination.perPage) {
        return (
            <div className="flex items-center justify-between border border-t-0 border-border bg-card px-4 py-2.5 font-mono text-[11px] text-muted-foreground">
                <span>{pagination.total} total</span>
                <span>
                    Page {pagination.currentPage} / {pagination.lastPage}
                </span>
            </div>
        );
    }

    return (
        <div className="flex flex-wrap items-center justify-between gap-2 border border-t-0 border-border bg-card px-4 py-2.5 font-mono text-[11px]">
            <span className="text-muted-foreground">
                {pagination.total} total · Page {pagination.currentPage} / {pagination.lastPage}
            </span>
            <div className="flex items-center gap-1.5">
                <Button
                    type="button"
                    variant="outline"
                    size="xs"
                    disabled={pagination.currentPage <= 1}
                    onClick={() => onPageChange(pagination.currentPage - 1)}
                >
                    Prev
                </Button>
                <Button
                    type="button"
                    variant="outline"
                    size="xs"
                    disabled={pagination.currentPage >= pagination.lastPage}
                    onClick={() => onPageChange(pagination.currentPage + 1)}
                >
                    Next
                </Button>
            </div>
        </div>
    );
}

export function LocalizedField({
    idPrefix,
    label,
    value,
    onChange,
    multiline = false,
    error,
    placeholder,
}: {
    idPrefix: string;
    label: string;
    value: EditableLocalizedText;
    onChange: (next: EditableLocalizedText) => void;
    multiline?: boolean;
    error?: string;
    placeholder?: string;
}) {
    const [activeLocale, setActiveLocale] = useState<Locale>('en');

    return (
        <div className="space-y-1.5">
            <div className="flex flex-wrap items-center justify-between gap-2">
                <Label
                    htmlFor={`${idPrefix}-${activeLocale}`}
                    className="font-mono text-[11px] tracking-wider uppercase"
                >
                    {label}
                </Label>
                <div className="flex items-center border border-border bg-muted/40">
                    {ADMIN_LOCALES.map((loc) => {
                        const filled = value[loc].trim().length > 0;
                        return (
                            <button
                                key={loc}
                                type="button"
                                onClick={() => setActiveLocale(loc)}
                                className={cn(
                                    'px-2 py-0.5 font-mono text-[10px] tracking-wider uppercase transition-colors',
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
            </div>
            {multiline ? (
                <Textarea
                    id={`${idPrefix}-${activeLocale}`}
                    dir={activeLocale === 'ar' ? 'rtl' : 'ltr'}
                    value={value[activeLocale]}
                    placeholder={
                        placeholder
                            ? `${placeholder} (${activeLocale.toUpperCase()})`
                            : `${activeLocale.toUpperCase()}...`
                    }
                    onChange={(event) => onChange({ ...value, [activeLocale]: event.target.value })}
                    rows={3}
                />
            ) : (
                <Input
                    id={`${idPrefix}-${activeLocale}`}
                    dir={activeLocale === 'ar' ? 'rtl' : 'ltr'}
                    value={value[activeLocale]}
                    placeholder={
                        placeholder
                            ? `${placeholder} (${activeLocale.toUpperCase()})`
                            : `${activeLocale.toUpperCase()}...`
                    }
                    onChange={(event) => onChange({ ...value, [activeLocale]: event.target.value })}
                />
            )}
            <FieldError message={error} />
        </div>
    );
}

export function ConfirmDeleteButton({
    url,
    label = 'Delete',
    confirmLabel = 'Confirm?',
    size = 'xs',
    disabled = false,
}: {
    url: string;
    label?: string;
    confirmLabel?: string;
    size?: 'xs' | 'sm' | 'default';
    disabled?: boolean;
}) {
    const [confirming, setConfirming] = useState(false);
    const [busy, setBusy] = useState(false);

    if (confirming) {
        return (
            <div className="inline-flex items-center gap-1">
                <Button
                    type="button"
                    variant="destructive"
                    size={size}
                    disabled={busy || disabled}
                    onClick={() => {
                        setBusy(true);
                        router.delete(url, {
                            preserveScroll: true,
                            onFinish: () => {
                                setBusy(false);
                                setConfirming(false);
                            },
                        });
                    }}
                >
                    {busy ? '...' : confirmLabel}
                </Button>
                <Button
                    type="button"
                    variant="outline"
                    size={size}
                    disabled={busy}
                    onClick={() => setConfirming(false)}
                >
                    Cancel
                </Button>
            </div>
        );
    }

    return (
        <Button
            type="button"
            variant="ghost"
            size={size}
            disabled={disabled}
            onClick={() => setConfirming(true)}
            className="text-destructive hover:bg-destructive/10 hover:text-destructive"
        >
            <Trash2 className="size-3.5" />
            <span>{label}</span>
        </Button>
    );
}

export function CopyButton({
    text,
    label = 'Copy',
    variant = 'outline',
    size = 'xs',
}: {
    text: string;
    label?: string;
    variant?: 'outline' | 'default' | 'secondary' | 'ghost';
    size?: 'xs' | 'sm' | 'default';
}) {
    const [copyState, setCopyState] = useState<'ready' | 'copied' | 'error'>('ready');

    const handleCopy = async () => {
        try {
            await navigator.clipboard.writeText(text);
            setCopyState('copied');
            window.setTimeout(() => setCopyState('ready'), 2000);
        } catch {
            setCopyState('error');
            window.setTimeout(() => setCopyState('ready'), 2500);
        }
    };

    return (
        <Button type="button" variant={variant} size={size} onClick={() => void handleCopy()} className="font-mono">
            {copyState === 'copied' ? <Check className="size-3" /> : <Copy className="size-3" />}
            <span>{copyState === 'copied' ? 'Copied' : copyState === 'error' ? 'Copy failed' : label}</span>
        </Button>
    );
}

export function JsonObjectEditor({
    id,
    label,
    value,
    onChange,
    error,
    helpText,
}: {
    id: string;
    label: string;
    value: string;
    onChange: (next: string) => void;
    error?: string;
    helpText?: string;
}) {
    return (
        <div className="space-y-1">
            <Label htmlFor={id} className="font-mono text-[11px] tracking-wider uppercase">
                {label}
            </Label>
            <Textarea
                id={id}
                value={value}
                onChange={(event) => onChange(event.target.value)}
                rows={4}
                className="font-mono text-xs"
                spellCheck={false}
            />
            {helpText && <p className="text-[11px] text-muted-foreground">{helpText}</p>}
            <FieldError message={error} />
        </div>
    );
}

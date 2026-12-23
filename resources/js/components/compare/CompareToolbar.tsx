import {
    CheckIcon,
    ChevronsDownUpIcon,
    ChevronsUpDownIcon,
    LinkIcon,
    Loader2Icon,
    PlusIcon,
    SearchIcon,
    XIcon,
} from 'lucide-react';
import { VALUE_PRESET_SLUG } from '@/components/compare/compare-utils';
import { Input } from '@/components/ui/input';
import { getMessages } from '@/lib/i18n';
import { cn } from '@/lib/utils';
import type { Locale, ScoringPreset } from '@/types/picapare';

export type ShareStatus = 'idle' | 'saving' | 'copied' | 'ready' | 'error';

export interface CompareToolbarProps {
    locale: Locale;
    presets: ScoringPreset[];
    activePresetSlug: string;
    onPresetChange: (slug: string) => void;
    diffOnly: boolean;
    onToggleDiffOnly: () => void;
    autoWinner: boolean;
    onToggleAutoWinner: () => void;
    deltaMode: boolean;
    onToggleDeltaMode: () => void;
    searchSpec: string;
    onSearchSpecChange: (value: string) => void;
    allExpanded: boolean;
    onToggleExpandAll: () => void;
    itemCount: number;
    maxItems: number;
    onOpenAddModal: () => void;
    onShare: () => void;
    onDismissSharedUrl: () => void;
    shareStatus: ShareStatus;
    sharedUrl: string | null;
}

export function CompareToolbar({
    locale,
    presets,
    activePresetSlug,
    onPresetChange,
    diffOnly,
    onToggleDiffOnly,
    autoWinner,
    onToggleAutoWinner,
    deltaMode,
    onToggleDeltaMode,
    searchSpec,
    onSearchSpecChange,
    allExpanded,
    onToggleExpandAll,
    itemCount,
    maxItems,
    onOpenAddModal,
    onShare,
    onDismissSharedUrl,
    shareStatus,
    sharedUrl,
}: CompareToolbarProps) {
    const t = getMessages(locale);
    const canAdd = itemCount < maxItems;

    return (
        <div className="flex flex-col gap-3 border border-border bg-card p-3 sm:p-4 text-start">
            <div className="flex flex-col gap-3 xl:flex-row xl:items-center xl:justify-between">
                <div className="flex flex-wrap items-center gap-2">
                    <span className="font-mono text-[10px] tracking-[0.14em] text-muted-foreground uppercase">
                        {t.compare.presetLabel}
                    </span>
                    <div className="flex flex-wrap gap-px border border-border bg-border">
                        {presets.map((preset) => {
                            const isActive = activePresetSlug === preset.slug;
                            const label = preset.slug === 'balanced' ? t.product.presetBalanced : preset.label;
                            return (
                                <button
                                    key={preset.slug}
                                    type="button"
                                    onClick={() => onPresetChange(preset.slug)}
                                    aria-pressed={isActive}
                                    className={cn(
                                        'cursor-pointer rounded-none px-2.5 py-1.5 font-mono text-[10px] font-medium uppercase transition-colors',
                                        isActive
                                            ? 'bg-primary text-primary-foreground'
                                            : 'bg-background text-muted-foreground hover:text-foreground',
                                    )}
                                >
                                    {label}
                                </button>
                            );
                        })}
                        <button
                            type="button"
                            onClick={() => onPresetChange(VALUE_PRESET_SLUG)}
                            aria-pressed={activePresetSlug === VALUE_PRESET_SLUG}
                            className={cn(
                                'cursor-pointer rounded-none px-2.5 py-1.5 font-mono text-[10px] font-medium uppercase transition-colors',
                                activePresetSlug === VALUE_PRESET_SLUG
                                    ? 'bg-primary text-primary-foreground'
                                    : 'bg-background text-muted-foreground hover:text-foreground',
                            )}
                        >
                            {t.product.presetValue}
                        </button>
                    </div>
                </div>

                <div className="flex flex-wrap items-center gap-1.5">
                    <button
                        type="button"
                        onClick={onOpenAddModal}
                        disabled={!canAdd}
                        className="inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-none border border-border bg-background px-2.5 font-mono text-[10px] font-medium text-foreground uppercase transition-colors hover:border-foreground disabled:cursor-not-allowed disabled:opacity-45"
                    >
                        <PlusIcon className="size-3.5" aria-hidden="true" />
                        <span>
                            {t.compare.addProduct} ({itemCount}/{maxItems})
                        </span>
                    </button>

                    <button
                        type="button"
                        onClick={onShare}
                        disabled={itemCount < 2 || shareStatus === 'saving'}
                        className={cn(
                            'inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-none border px-2.5 font-mono text-[10px] font-semibold uppercase transition-colors disabled:cursor-not-allowed disabled:opacity-45',
                            shareStatus === 'copied' || shareStatus === 'ready'
                                ? 'border-[#007A59] bg-[#007A59] text-white'
                                : shareStatus === 'error'
                                  ? 'border-destructive bg-destructive text-destructive-foreground'
                                  : 'border-primary bg-primary text-primary-foreground hover:opacity-90',
                        )}
                    >
                        {shareStatus === 'saving' ? (
                            <Loader2Icon className="size-3.5 animate-spin" aria-hidden="true" />
                        ) : shareStatus === 'copied' ? (
                            <CheckIcon className="size-3.5" aria-hidden="true" />
                        ) : (
                            <LinkIcon className="size-3.5" aria-hidden="true" />
                        )}
                        <span>
                            {shareStatus === 'saving'
                                ? t.compare.sharing
                                : shareStatus === 'copied'
                                  ? t.compare.copied
                                  : shareStatus === 'ready'
                                    ? t.compare.shareReady
                                    : shareStatus === 'error'
                                      ? t.compare.shareError
                                      : t.compare.shareLink}
                        </span>
                    </button>
                </div>
            </div>

            <div className="flex flex-col gap-2 border-t border-border pt-3 lg:flex-row lg:items-center lg:justify-between">
                <div className="flex flex-wrap items-center gap-1.5">
                    <button
                        type="button"
                        onClick={onToggleDiffOnly}
                        aria-pressed={diffOnly}
                        className={cn(
                            'h-8 cursor-pointer rounded-none border px-2.5 font-mono text-[10px] font-medium uppercase transition-colors',
                            diffOnly
                                ? 'border-foreground bg-foreground text-background'
                                : 'border-border bg-background text-muted-foreground hover:text-foreground',
                        )}
                    >
                        {t.compare.diffOnly}
                    </button>
                    <button
                        type="button"
                        onClick={onToggleAutoWinner}
                        aria-pressed={autoWinner}
                        className={cn(
                            'h-8 cursor-pointer rounded-none border px-2.5 font-mono text-[10px] font-medium uppercase transition-colors',
                            autoWinner
                                ? 'border-foreground bg-foreground text-background'
                                : 'border-border bg-background text-muted-foreground hover:text-foreground',
                        )}
                    >
                        {t.compare.autoWinner}
                    </button>
                    <button
                        type="button"
                        onClick={onToggleDeltaMode}
                        aria-pressed={deltaMode}
                        className={cn(
                            'h-8 cursor-pointer rounded-none border px-2.5 font-mono text-[10px] font-medium uppercase transition-colors',
                            deltaMode
                                ? 'border-primary bg-primary/10 text-primary'
                                : 'border-border bg-background text-muted-foreground hover:text-foreground',
                        )}
                    >
                        {t.compare.deltaMode}
                    </button>
                    <button
                        type="button"
                        onClick={onToggleExpandAll}
                        className="inline-flex h-8 cursor-pointer items-center gap-1 rounded-none border border-border bg-background px-2.5 font-mono text-[10px] font-medium text-muted-foreground uppercase transition-colors hover:text-foreground"
                    >
                        {allExpanded ? (
                            <ChevronsDownUpIcon className="size-3" aria-hidden="true" />
                        ) : (
                            <ChevronsUpDownIcon className="size-3" aria-hidden="true" />
                        )}
                        <span>{allExpanded ? t.compare.collapseAll : t.compare.expandAll}</span>
                    </button>
                </div>

                <div className="relative flex w-full items-center lg:w-64">
                    <SearchIcon className="pointer-events-none absolute start-2.5 size-3.5 text-muted-foreground" />
                    <Input
                        value={searchSpec}
                        onChange={(event) => onSearchSpecChange(event.target.value)}
                        placeholder={t.compare.searchSpecPlaceholder}
                        className="h-8 rounded-none border-border bg-background ps-8 pe-8 font-mono text-[11px]"
                    />
                    {searchSpec.length > 0 && (
                        <button
                            type="button"
                            onClick={() => onSearchSpecChange('')}
                            aria-label={t.common.clear}
                            className="absolute end-2 cursor-pointer text-muted-foreground hover:text-foreground"
                        >
                            <XIcon className="size-3.5" />
                        </button>
                    )}
                </div>
            </div>

            {sharedUrl && (
                <div className="flex flex-wrap items-center justify-between gap-2 border border-[#007A59]/50 bg-[#007A59]/10 px-3 py-1.5 font-mono text-[10px]">
                    <a
                        href={sharedUrl}
                        className="min-w-0 flex-1 truncate text-foreground underline-offset-2 hover:underline"
                    >
                        {sharedUrl}
                    </a>
                    <div className="flex shrink-0 items-center gap-2">
                        <span className="font-semibold text-[#007A59] uppercase dark:text-[#34D399]">
                            {shareStatus === 'copied' ? t.compare.copied : t.compare.shareReady}
                        </span>
                        <button
                            type="button"
                            onClick={onDismissSharedUrl}
                            aria-label={t.common.close}
                            className="inline-flex size-4 cursor-pointer items-center justify-center text-muted-foreground hover:text-foreground"
                        >
                            <XIcon className="size-3" />
                        </button>
                    </div>
                </div>
            )}
        </div>
    );
}

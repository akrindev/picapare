import {
    BatteryChargingIcon,
    BoxIcon,
    CameraIcon,
    CircuitBoardIcon,
    CpuIcon,
    Gamepad2Icon,
    GaugeIcon,
    InfoIcon,
    ListIcon,
    MemoryStickIcon,
    MonitorIcon,
    RadioIcon,
    RefrigeratorIcon,
    SlidersHorizontalIcon,
    SnowflakeIcon,
    TvIcon,
    Volume2Icon,
    WifiIcon,
    ZapIcon,
} from 'lucide-react';
import { Tooltip, TooltipContent, TooltipProvider, TooltipTrigger } from '@/components/ui/tooltip';
import { getMessages } from '@/lib/i18n';
import { cn } from '@/lib/utils';
import type { Locale, SpecDefinitionRow, SpecGroupRow } from '@/types/picapare';

export interface SpecTableProps {
    locale: Locale;
    specGroups: SpecGroupRow[];
}

const GROUP_ICONS = new Map([
    ['display', MonitorIcon],
    ['performance', GaugeIcon],
    ['camera', CameraIcon],
    ['battery', BatteryChargingIcon],
    ['build', BoxIcon],
    ['connectivity', WifiIcon],
    ['sensors_misc', RadioIcon],
    ['architecture', CircuitBoardIcon],
    ['compute', CpuIcon],
    ['memory', MemoryStickIcon],
    ['efficiency', ZapIcon],
    ['picture', TvIcon],
    ['gaming', Gamepad2Icon],
    ['audio', Volume2Icon],
    ['capacity', RefrigeratorIcon],
    ['cooling', SnowflakeIcon],
    ['features', SlidersHorizontalIcon],
]);

function SpecGroupIcon({ slug }: { slug: string }) {
    const Icon = GROUP_ICONS.get(slug) ?? ListIcon;
    return <Icon aria-hidden="true" className="size-4 shrink-0 text-primary" />;
}

type ProvenanceKey = 'official' | 'lab_tested' | 'benchmark' | 'estimated';

const PROVENANCE_BADGE_MAP: Record<ProvenanceKey, { code: string; className: string }> = {
    official: {
        code: 'OFFICIAL',
        className: 'border-border bg-background text-foreground',
    },
    lab_tested: {
        code: 'LAB',
        className: 'border-primary/50 bg-primary/10 text-primary',
    },
    benchmark: {
        code: 'BENCH',
        className: 'border-foreground/40 bg-muted text-foreground',
    },
    estimated: {
        code: 'EST',
        className: 'border-dashed border-muted-foreground/60 bg-background text-muted-foreground',
    },
};

function normalizeProvenance(raw: unknown): ProvenanceKey | null {
    if (typeof raw !== 'string') return null;
    const key = raw.trim().toLowerCase();
    if (key === 'official' || key === 'lab_tested' || key === 'benchmark' || key === 'estimated') {
        return key;
    }
    return null;
}

function formatSpecValue(def: SpecDefinitionRow, yesLabel: string, noLabel: string): string {
    const val = def.value;
    if (val === null || val === undefined || val === '') {
        return '—';
    }

    if (def.dataType === 'boolean' || typeof val === 'boolean') {
        return val === true ? yesLabel : val === false ? noLabel : '—';
    }

    if (Array.isArray(val)) {
        const items = val.filter((entry) => entry !== null && entry !== undefined && String(entry).trim().length > 0);
        return items.length > 0 ? items.map(String).join(', ') : '—';
    }

    if (typeof val === 'number') {
        if (!Number.isFinite(val)) return '—';
        const formatted = def.dataType === 'integer' ? String(Math.round(val)) : String(val);
        return def.unit ? `${formatted} ${def.unit}` : formatted;
    }

    if (typeof val === 'string') {
        const str = val.trim();
        if (str.length === 0) return '—';
        return def.unit ? `${str} ${def.unit}` : str;
    }

    return '—';
}

export function SpecTable({ locale, specGroups }: SpecTableProps) {
    const t = getMessages(locale);

    if (specGroups.length === 0) return null;

    return (
        <TooltipProvider delay={120}>
            <div className="flex flex-col gap-5 text-start">
                <div className="border-b border-border pb-3">
                    <h2 className="text-xl font-semibold tracking-tight text-foreground">{t.product.specsTitle}</h2>
                    <p className="mt-1 text-xs text-muted-foreground">{t.product.specsSubtitle}</p>
                </div>

                <div className="flex flex-col gap-4">
                    {specGroups.map((group) => (
                        <div key={group.id} className="border border-border bg-card">
                            <div className="flex items-center justify-between gap-2 border-b border-border bg-muted/60 px-4 py-2.5">
                                <h3 className="flex items-center gap-2 font-mono text-xs font-semibold tracking-[0.12em] text-foreground uppercase">
                                    <SpecGroupIcon slug={group.slug} />
                                    {group.name}
                                </h3>
                                <span className="font-mono text-[10px] text-muted-foreground tabular-nums">
                                    {group.definitions.length} // {t.product.weightLabel}:{group.scoreWeight.toFixed(1)}
                                </span>
                            </div>

                            <div className="w-full overflow-x-auto">
                                <table className="w-full table-fixed border-collapse text-xs">
                                    <thead>
                                        <tr className="border-b border-border bg-background/60 font-mono text-[10px] text-muted-foreground uppercase">
                                            <th className="w-[42%] px-4 py-2 text-start font-medium">
                                                {t.product.specColName}
                                            </th>
                                            <th className="w-[38%] px-4 py-2 text-start font-medium">
                                                {t.product.specColValue}
                                            </th>
                                            <th className="w-[20%] px-4 py-2 text-end font-medium">
                                                {t.product.specColProvenance}
                                            </th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {group.definitions.map((def) => {
                                            const formatted = formatSpecValue(def, t.common.yes, t.common.no);
                                            const isEmpty = formatted === '—';
                                            const provKey = normalizeProvenance(def.provenance);
                                            const badge = provKey ? PROVENANCE_BADGE_MAP[provKey] : null;
                                            const isNumeric =
                                                def.dataType === 'number' ||
                                                def.dataType === 'integer' ||
                                                typeof def.value === 'number';

                                            return (
                                                <tr
                                                    key={def.id}
                                                    className="border-b border-border last:border-b-0 hover:bg-muted/30"
                                                >
                                                    <td className="px-4 py-2.5 align-top">
                                                        <div className="flex items-center gap-1.5">
                                                            <span
                                                                className={cn(
                                                                    'text-xs',
                                                                    def.isKeySpec
                                                                        ? 'font-semibold text-foreground'
                                                                        : 'text-foreground/90',
                                                                )}
                                                            >
                                                                {def.label}
                                                            </span>
                                                            {def.tooltip && (
                                                                <Tooltip>
                                                                    <TooltipTrigger
                                                                        render={
                                                                            <button
                                                                                type="button"
                                                                                aria-label={def.tooltip}
                                                                                className="inline-flex cursor-help text-muted-foreground hover:text-foreground"
                                                                            />
                                                                        }
                                                                    >
                                                                        <InfoIcon className="size-3.5" />
                                                                    </TooltipTrigger>
                                                                    <TooltipContent
                                                                        side="top"
                                                                        className="rounded-none text-[11px]"
                                                                    >
                                                                        {def.tooltip}
                                                                    </TooltipContent>
                                                                </Tooltip>
                                                            )}
                                                            {def.isOverridden && (
                                                                <span className="border border-primary/50 bg-primary/10 px-1 py-0.5 font-mono text-[8px] font-semibold tracking-wider text-primary uppercase">
                                                                    {t.product.overrideBadge}
                                                                </span>
                                                            )}
                                                        </div>
                                                    </td>
                                                    <td
                                                        className={cn(
                                                            'px-4 py-2.5 align-top font-mono text-xs break-words',
                                                            isNumeric && 'tabular-nums',
                                                            isEmpty
                                                                ? 'text-muted-foreground'
                                                                : 'font-medium text-foreground',
                                                        )}
                                                    >
                                                        {formatted}
                                                    </td>
                                                    <td className="px-4 py-2.5 text-end align-top">
                                                        {badge && provKey ? (
                                                            <Tooltip>
                                                                <TooltipTrigger
                                                                    render={
                                                                        <button
                                                                            type="button"
                                                                            aria-label={`${badge.code}: ${t.product.provenanceLabels[provKey]}`}
                                                                            className={cn(
                                                                                'inline-flex cursor-help border px-1.5 py-0.5 font-mono text-[9px] font-semibold tracking-wider uppercase focus-visible:outline-1 focus-visible:outline-offset-2 focus-visible:outline-primary',
                                                                                badge.className,
                                                                            )}
                                                                        />
                                                                    }
                                                                >
                                                                    {badge.code}
                                                                </TooltipTrigger>
                                                                <TooltipContent
                                                                    side="top"
                                                                    className="rounded-none text-[11px]"
                                                                >
                                                                    {t.product.provenanceLabels[provKey]}
                                                                </TooltipContent>
                                                            </Tooltip>
                                                        ) : (
                                                            <span className="font-mono text-[10px] text-muted-foreground">
                                                                —
                                                            </span>
                                                        )}
                                                    </td>
                                                </tr>
                                            );
                                        })}
                                    </tbody>
                                </table>
                            </div>
                        </div>
                    ))}
                </div>
            </div>
        </TooltipProvider>
    );
}

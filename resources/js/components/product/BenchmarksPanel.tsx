import { getMessages } from '@/lib/i18n';
import type { BenchmarkItem, Locale } from '@/types/picapare';

export interface BenchmarksPanelProps {
    locale: Locale;
    benchmarks: BenchmarkItem[];
    activeVariantId: number | null;
}

function formatDate(raw: string | null): string {
    if (!raw) return '—';
    return raw.trim().slice(0, 10);
}

export function BenchmarksPanel({ locale, benchmarks, activeVariantId }: BenchmarksPanelProps) {
    const t = getMessages(locale);

    return (
        <div className="border border-border bg-card text-start">
            <div className="flex items-center justify-between gap-2 border-b border-border bg-muted/60 px-4 py-3">
                <h2 className="font-mono text-xs font-semibold tracking-[0.12em] text-foreground uppercase">
                    {t.product.benchmarksTitle}
                </h2>
                <span className="font-mono text-[10px] text-muted-foreground tabular-nums">{benchmarks.length}</span>
            </div>

            {benchmarks.length === 0 ? (
                <div className="p-8 text-center font-mono text-xs text-muted-foreground">
                    {t.product.benchmarksEmpty}
                </div>
            ) : (
                <div className="w-full overflow-x-auto">
                    <table className="w-full border-collapse text-xs">
                        <thead>
                            <tr className="border-b border-border bg-background/60 font-mono text-[10px] text-muted-foreground uppercase">
                                <th className="px-4 py-2 text-start font-medium">{t.product.benchColSuite}</th>
                                <th className="px-4 py-2 text-start font-medium">{t.product.benchColMetric}</th>
                                <th className="px-4 py-2 text-end font-medium">{t.product.benchColScore}</th>
                                <th className="px-4 py-2 text-start font-medium">{t.product.benchColSource}</th>
                                <th className="px-4 py-2 text-end font-medium">{t.product.benchColDate}</th>
                            </tr>
                        </thead>
                        <tbody>
                            {benchmarks.map((item) => {
                                const isVariantSpecific = item.variantId !== null && item.variantId === activeVariantId;
                                return (
                                    <tr
                                        key={item.id}
                                        className="border-b border-border last:border-b-0 hover:bg-muted/30"
                                    >
                                        <td className="px-4 py-2.5 font-mono text-xs font-medium text-foreground">
                                            <div className="flex items-center gap-1.5">
                                                <span>{item.suite}</span>
                                                {isVariantSpecific && (
                                                    <span className="border border-primary/50 bg-primary/10 px-1 py-0.5 font-mono text-[8px] font-semibold text-primary uppercase">
                                                        {t.product.overrideBadge}
                                                    </span>
                                                )}
                                            </div>
                                        </td>
                                        <td className="px-4 py-2.5 text-xs text-foreground">{item.metric}</td>
                                        <td className="px-4 py-2.5 text-end font-mono text-xs font-semibold text-primary tabular-nums">
                                            {Number.isFinite(item.score)
                                                ? `${item.score}${item.unit ? ` ${item.unit}` : ''}`
                                                : '—'}
                                        </td>
                                        <td className="px-4 py-2.5 font-mono text-[11px] text-muted-foreground">
                                            {item.source}
                                        </td>
                                        <td className="px-4 py-2.5 text-end font-mono text-[11px] text-muted-foreground tabular-nums">
                                            {formatDate(item.testedAt)}
                                        </td>
                                    </tr>
                                );
                            })}
                        </tbody>
                    </table>
                </div>
            )}
        </div>
    );
}

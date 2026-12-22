import { router } from '@inertiajs/react';
import { Pencil, Plus, X } from 'lucide-react';
import { type FormEvent, useState } from 'react';
import {
    ConfirmDeleteButton,
    FieldError,
    formatTimestamp,
    fromDateTimeLocal,
    toDateTimeLocal,
} from '@/components/admin/shared';
import type { AdminVariant } from '@/components/admin/ProductVariantsSection';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';

export interface AdminBenchmark {
    id: number;
    variantId: number | null;
    suite: string;
    metric: string;
    score: number;
    unit: string | null;
    source: string;
    testedAt: string | null;
}

export function ProductBenchmarksSection({
    productId,
    benchmarks,
    variants,
}: {
    productId: number;
    benchmarks: AdminBenchmark[];
    variants: AdminVariant[];
}) {
    const [formOpen, setFormOpen] = useState(false);
    const [editingId, setEditingId] = useState<number | null>(null);
    const [suite, setSuite] = useState('');
    const [metric, setMetric] = useState('');
    const [score, setScore] = useState('');
    const [unit, setUnit] = useState('');
    const [source, setSource] = useState('');
    const [variantSlug, setVariantSlug] = useState('');
    const [testedAt, setTestedAt] = useState('');
    const [errors, setErrors] = useState<Record<string, string>>({});
    const [processing, setProcessing] = useState(false);

    const openCreate = () => {
        setEditingId(null);
        setSuite('');
        setMetric('');
        setScore('');
        setUnit('');
        setSource('');
        setVariantSlug('');
        setTestedAt('');
        setErrors({});
        setFormOpen(true);
    };

    const openEdit = (bench: AdminBenchmark) => {
        const matchedVariant = bench.variantId ? variants.find((v) => v.id === bench.variantId) : undefined;
        setEditingId(bench.id);
        setSuite(bench.suite);
        setMetric(bench.metric);
        setScore(String(bench.score));
        setUnit(bench.unit ?? '');
        setSource(bench.source);
        setVariantSlug(matchedVariant?.slug ?? '');
        setTestedAt(toDateTimeLocal(bench.testedAt));
        setErrors({});
        setFormOpen(true);
    };

    const handleSubmit = (event: FormEvent) => {
        event.preventDefault();
        const numericScore = Number(score);
        if (!Number.isFinite(numericScore)) {
            setErrors({ score: 'Enter a valid numeric score.' });
            return;
        }

        const payload = {
            suite: suite.trim(),
            metric: metric.trim(),
            score: numericScore,
            unit: unit.trim() ? unit.trim() : null,
            source: source.trim(),
            variant_slug: variantSlug ? variantSlug : null,
            tested_at: fromDateTimeLocal(testedAt),
        };

        setProcessing(true);
        setErrors({});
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
            router.put(`/admin/products/${productId}/benchmarks/${editingId}`, payload, options);
        } else {
            router.post(`/admin/products/${productId}/benchmarks`, payload, options);
        }
    };

    const variantLabel = (id: number | null) => {
        if (id === null) return 'All / Base';
        return variants.find((v) => v.id === id)?.label ?? `Variant #${id}`;
    };

    return (
        <div className="space-y-4">
            <div className="flex flex-wrap items-center justify-between gap-2">
                <div>
                    <h2 className="font-mono text-xs font-semibold tracking-wider uppercase">
                        Benchmarks ({benchmarks.length})
                    </h2>
                    <p className="text-xs text-muted-foreground">
                        Measured suite metrics (Geekbench, Cinebench, 3DMark, battery rundown) scoped to product or
                        variant.
                    </p>
                </div>
                <Button type="button" size="sm" onClick={openCreate} className="font-mono">
                    <Plus className="size-3.5" />
                    <span>Add Benchmark</span>
                </Button>
            </div>

            {formOpen && (
                <form onSubmit={handleSubmit} className="space-y-4 border border-border bg-card p-4">
                    <div className="flex items-center justify-between border-b border-border pb-3">
                        <span className="font-mono text-xs font-semibold tracking-wider uppercase">
                            {editingId !== null ? 'Edit Benchmark' : 'Add Benchmark'}
                        </span>
                        <Button
                            type="button"
                            variant="ghost"
                            size="icon-xs"
                            onClick={() => {
                                setFormOpen(false);
                                setEditingId(null);
                            }}
                            aria-label="Close benchmark form"
                        >
                            <X className="size-4" />
                        </Button>
                    </div>

                    <div className="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-4">
                        <div className="space-y-1">
                            <Label htmlFor="bench-suite" className="font-mono text-[11px] uppercase">
                                Suite
                            </Label>
                            <Input
                                id="bench-suite"
                                required
                                value={suite}
                                placeholder="Geekbench 6"
                                onChange={(event) => setSuite(event.target.value)}
                            />
                            <FieldError message={errors.suite} />
                        </div>
                        <div className="space-y-1">
                            <Label htmlFor="bench-metric" className="font-mono text-[11px] uppercase">
                                Metric
                            </Label>
                            <Input
                                id="bench-metric"
                                required
                                value={metric}
                                placeholder="Multi-Core"
                                onChange={(event) => setMetric(event.target.value)}
                            />
                            <FieldError message={errors.metric} />
                        </div>
                        <div className="space-y-1">
                            <Label htmlFor="bench-score" className="font-mono text-[11px] uppercase">
                                Score
                            </Label>
                            <Input
                                id="bench-score"
                                type="number"
                                step="any"
                                required
                                value={score}
                                onChange={(event) => setScore(event.target.value)}
                                className="font-mono"
                            />
                            <FieldError message={errors.score} />
                        </div>
                        <div className="space-y-1">
                            <Label htmlFor="bench-unit" className="font-mono text-[11px] uppercase">
                                Unit
                            </Label>
                            <Input
                                id="bench-unit"
                                value={unit}
                                placeholder="pts / fps / min"
                                onChange={(event) => setUnit(event.target.value)}
                                className="font-mono"
                            />
                            <FieldError message={errors.unit} />
                        </div>
                    </div>

                    <div className="grid grid-cols-1 gap-4 sm:grid-cols-3">
                        <div className="space-y-1">
                            <Label htmlFor="bench-source" className="font-mono text-[11px] uppercase">
                                Source
                            </Label>
                            <Input
                                id="bench-source"
                                required
                                value={source}
                                placeholder="Notebookcheck"
                                onChange={(event) => setSource(event.target.value)}
                            />
                            <FieldError message={errors.source} />
                        </div>
                        <div className="space-y-1">
                            <Label htmlFor="bench-variant" className="font-mono text-[11px] uppercase">
                                Variant Scope
                            </Label>
                            <select
                                id="bench-variant"
                                value={variantSlug}
                                onChange={(event) => setVariantSlug(event.target.value)}
                                className="h-8 w-full rounded-none border border-input bg-background px-2 font-mono text-xs"
                            >
                                <option value="">All / Base product</option>
                                {variants.map((variant) => (
                                    <option key={variant.id} value={variant.slug}>
                                        {variant.label} ({variant.slug})
                                    </option>
                                ))}
                            </select>
                        </div>
                        <div className="space-y-1">
                            <Label htmlFor="bench-tested" className="font-mono text-[11px] uppercase">
                                Tested At (UTC)
                            </Label>
                            <Input
                                id="bench-tested"
                                type="datetime-local"
                                value={testedAt}
                                onChange={(event) => setTestedAt(event.target.value)}
                                className="font-mono"
                            />
                            <FieldError message={errors.tested_at} />
                        </div>
                    </div>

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
                            {processing ? 'Saving...' : editingId !== null ? 'Update Benchmark' : 'Save Benchmark'}
                        </Button>
                    </div>
                </form>
            )}

            <div className="border border-border bg-card">
                {benchmarks.length === 0 ? (
                    <p className="p-6 font-mono text-xs text-muted-foreground">No benchmarks recorded yet.</p>
                ) : (
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead>Suite</TableHead>
                                <TableHead>Metric</TableHead>
                                <TableHead>Score</TableHead>
                                <TableHead>Variant</TableHead>
                                <TableHead>Source</TableHead>
                                <TableHead>Tested</TableHead>
                                <TableHead className="text-end">Actions</TableHead>
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            {benchmarks.map((bench) => (
                                <TableRow key={bench.id}>
                                    <TableCell className="font-medium">{bench.suite}</TableCell>
                                    <TableCell className="font-mono text-xs">{bench.metric}</TableCell>
                                    <TableCell className="font-mono text-xs font-semibold">
                                        {bench.score}
                                        {bench.unit ? ` ${bench.unit}` : ''}
                                    </TableCell>
                                    <TableCell className="font-mono text-[11px] text-muted-foreground">
                                        {variantLabel(bench.variantId)}
                                    </TableCell>
                                    <TableCell className="text-xs text-muted-foreground">{bench.source}</TableCell>
                                    <TableCell className="font-mono text-[11px] text-muted-foreground">
                                        {formatTimestamp(bench.testedAt)}
                                    </TableCell>
                                    <TableCell className="text-end">
                                        <div className="inline-flex items-center gap-1">
                                            <Button
                                                type="button"
                                                variant="outline"
                                                size="xs"
                                                onClick={() => openEdit(bench)}
                                            >
                                                <Pencil className="size-3" />
                                                <span>Edit</span>
                                            </Button>
                                            <ConfirmDeleteButton
                                                url={`/admin/products/${productId}/benchmarks/${bench.id}`}
                                            />
                                        </div>
                                    </TableCell>
                                </TableRow>
                            ))}
                        </TableBody>
                    </Table>
                )}
            </div>
        </div>
    );
}

import { Head, useForm } from '@inertiajs/react';
import { FieldError, LocalizedField, toEditableLocalizedText } from '@/components/admin/shared';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Switch } from '@/components/ui/switch';
import { AdminLayout } from '@/layouts/AdminLayout';
import type { LocalizedText } from '@/types/picapare';

interface Settings {
    ga_enabled: boolean;
    ga_id: string | null;
    pixel_enabled: boolean;
    pixel_id: string | null;
    verification: string | null;
    description: LocalizedText;
    structured_data: boolean;
}

const providers = [
    {
        name: 'Google Analytics 4',
        enabled: 'ga_enabled',
        field: 'ga_id',
        label: 'Measurement ID',
        example: 'G-A123456789',
    },
    { name: 'Meta Pixel', enabled: 'pixel_enabled', field: 'pixel_id', label: 'Pixel ID', example: '123456789012345' },
] as const;

export default function AdminSettings({ settings }: { settings: Settings }) {
    const form = useForm({
        ...settings,
        ga_id: settings.ga_id ?? '',
        pixel_id: settings.pixel_id ?? '',
        verification: settings.verification ?? '',
        description: toEditableLocalizedText(settings.description),
    });
    const { data, setData, errors } = form;
    return (
        <AdminLayout
            title="Analytics & Search"
            subtitle="Manage visitor tracking and how public pages appear in search."
        >
            <Head title="Analytics & Search — PICAPARE Admin" />
            <form
                className="max-w-5xl divide-y divide-border border border-border bg-card"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.put('/admin/settings', { preserveScroll: true });
                }}
            >
                <section className="grid gap-5 p-5 sm:p-7 md:grid-cols-[2fr_3fr] md:gap-10">
                    <div className="space-y-2">
                        <h2 className="text-lg font-semibold">Visitor tracking</h2>
                        <p className="text-sm leading-relaxed text-muted-foreground">
                            Count page views and product comparisons after visitors agree. Admin pages are excluded.
                        </p>
                    </div>
                    <div className="space-y-6">
                        {providers.map(({ name, enabled, field, label, example }) => (
                            <div key={field} className="space-y-2">
                                <div className="flex items-center justify-between gap-4">
                                    <Label htmlFor={enabled}>{name}</Label>
                                    <Switch
                                        id={enabled}
                                        checked={data[enabled]}
                                        onCheckedChange={(on) => setData(enabled, on)}
                                    />
                                </div>
                                <Label htmlFor={field} className="text-xs text-muted-foreground">
                                    {label}
                                </Label>
                                <Input
                                    id={field}
                                    dir="ltr"
                                    className="font-mono"
                                    placeholder={example}
                                    value={data[field]}
                                    onChange={(e) => setData(field, e.target.value)}
                                    aria-invalid={!!errors[field]}
                                />
                                <FieldError message={errors[field]} />
                                {field === 'ga_id' && (
                                    <p className="text-xs leading-relaxed text-muted-foreground">
                                        To avoid duplicate views, turn off “Page changes based on browser history
                                        events” in GA4 under Enhanced measurement → Page views.
                                    </p>
                                )}
                            </div>
                        ))}
                    </div>
                </section>
                <section className="grid gap-5 p-5 sm:p-7 md:grid-cols-[2fr_3fr] md:gap-10">
                    <div className="space-y-2">
                        <h2 className="text-lg font-semibold">Google Search Console</h2>
                        <p className="text-sm leading-relaxed text-muted-foreground">
                            Choose HTML tag verification for your URL-prefix property. Save here, then select Verify in
                            Search Console.
                        </p>
                        <a
                            className="text-sm underline underline-offset-4 hover:text-primary"
                            href="/sitemap.xml"
                            target="_blank"
                            rel="noreferrer"
                        >
                            View sitemap.xml
                        </a>
                    </div>
                    <div className="space-y-2">
                        <Label htmlFor="verification">Verification token</Label>
                        <Input
                            id="verification"
                            dir="ltr"
                            value={data.verification}
                            onChange={(e) => setData('verification', e.target.value)}
                            aria-invalid={!!errors.verification}
                        />
                        <FieldError message={errors.verification} />
                        <p className="text-xs text-muted-foreground">Paste only the value inside content="…".</p>
                    </div>
                </section>
                <section className="grid gap-5 p-5 sm:p-7 md:grid-cols-[2fr_3fr] md:gap-10">
                    <div className="space-y-2">
                        <h2 className="text-lg font-semibold">Search & AI (SEO / GEO)</h2>
                        <p className="text-sm leading-relaxed text-muted-foreground">
                            Set a description for pages without their own summary. Canonical and alternate language
                            links are automatic.
                        </p>
                    </div>
                    <div className="space-y-5">
                        <LocalizedField
                            idPrefix="description"
                            label="Default description"
                            multiline
                            value={data.description}
                            onChange={(value) => setData('description', value)}
                            error={errors.description}
                            placeholder="Describe Picapare in a sentence"
                        />
                        <div className="space-y-2">
                            <div className="flex items-center justify-between gap-4">
                                <Label htmlFor="structured_data">Structured data</Label>
                                <Switch
                                    id="structured_data"
                                    checked={data.structured_data}
                                    onCheckedChange={(on) => setData('structured_data', on)}
                                />
                            </div>
                            <p className="text-xs leading-relaxed text-muted-foreground">
                                Include product details and article information in JSON-LD so search engines and AI
                                tools can read them.
                            </p>
                        </div>
                    </div>
                </section>
                <div className="flex justify-end p-5 sm:px-7">
                    <Button type="submit" disabled={form.processing}>
                        {form.processing ? 'Saving…' : 'Save settings'}
                    </Button>
                </div>
            </form>
        </AdminLayout>
    );
}

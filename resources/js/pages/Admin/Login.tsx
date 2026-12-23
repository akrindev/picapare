import { Head, Link, useForm, usePage } from '@inertiajs/react';
import { ArrowLeft, Lock } from 'lucide-react';
import { type FormEvent, useEffect } from 'react';
import { FieldError } from '@/components/admin/shared';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import type { SharedProps } from '@/types/picapare';

export default function AdminLogin() {
    const page = usePage<SharedProps>();
    const { locale, dir, status } = page.props;

    const form = useForm({
        email: '',
        password: '',
        remember: false,
    });

    useEffect(() => {
        document.documentElement.lang = locale;
        document.documentElement.dir = dir;
    }, [locale, dir]);

    const handleSubmit = (event: FormEvent) => {
        event.preventDefault();
        form.post('/admin/login', {
            onFinish: () => form.reset('password'),
        });
    };

    const formErrors = form.errors as Record<string, string | undefined>;
    const generalError = formErrors.throttle ?? formErrors.message;

    return (
        <div className="flex min-h-screen flex-col justify-between bg-background text-foreground">
            <Head title="Admin Sign In — PICAPARE" />

            <header className="flex h-14 items-center justify-between border-b border-border bg-card px-4 sm:px-6">
                <div className="flex items-center gap-2 font-mono text-xs font-semibold tracking-[0.14em] uppercase">
                    <span className="inline-block size-3 bg-primary" aria-hidden="true" />
                    <span>PICAPARE</span>
                    <span className="border border-border bg-muted px-1.5 py-0.5 text-[10px] tracking-widest text-muted-foreground">
                        ADMIN
                    </span>
                </div>
                <Link
                    href={`/${locale}`}
                    className="inline-flex items-center gap-1.5 font-mono text-xs text-muted-foreground transition-colors hover:text-foreground"
                >
                    <ArrowLeft className="size-3.5 rtl-mirror" />
                    <span>Back to Site</span>
                </Link>
            </header>

            <main className="flex flex-1 items-center justify-center p-4 sm:p-6">
                <div className="w-full max-w-md border border-border bg-card">
                    <div className="border-b border-border bg-muted/40 px-6 py-4">
                        <div className="flex items-center gap-2 font-mono text-xs font-semibold tracking-wider text-foreground uppercase">
                            <Lock className="size-3.5 text-primary" />
                            <span>Administrator Sign In</span>
                        </div>
                        <p className="mt-1 text-xs text-muted-foreground">
                            Session-protected control plane for catalog, media, blog, sync, and MCP tokens.
                        </p>
                    </div>

                    <form onSubmit={handleSubmit} className="space-y-4 p-6">
                        {status && (
                            <p
                                role="status"
                                className="border border-border border-s-2 border-s-primary bg-muted/40 p-3 font-mono text-xs"
                            >
                                {status}
                            </p>
                        )}
                        {generalError && (
                            <p
                                role="alert"
                                className="border border-destructive/40 bg-destructive/10 p-3 font-mono text-xs text-destructive"
                            >
                                {generalError}
                            </p>
                        )}

                        <div className="space-y-1.5">
                            <Label htmlFor="admin-email" className="font-mono text-[11px] tracking-wider uppercase">
                                Email
                            </Label>
                            <Input
                                id="admin-email"
                                type="email"
                                autoComplete="email"
                                autoFocus
                                required
                                value={form.data.email}
                                onChange={(event) => form.setData('email', event.target.value)}
                                aria-invalid={Boolean(form.errors.email)}
                                placeholder="admin@picapare.com"
                            />
                            <FieldError message={form.errors.email} />
                        </div>

                        <div className="space-y-1.5">
                            <Label htmlFor="admin-password" className="font-mono text-[11px] tracking-wider uppercase">
                                Password
                            </Label>
                            <Input
                                id="admin-password"
                                type="password"
                                autoComplete="current-password"
                                required
                                value={form.data.password}
                                onChange={(event) => form.setData('password', event.target.value)}
                                aria-invalid={Boolean(form.errors.password)}
                            />
                            <FieldError message={form.errors.password} />
                        </div>

                        <label className="flex cursor-pointer items-center gap-2 text-xs text-muted-foreground select-none">
                            <input
                                type="checkbox"
                                checked={form.data.remember}
                                onChange={(event) => form.setData('remember', event.target.checked)}
                                className="size-3.5 rounded-none border border-input accent-primary"
                            />
                            <span>Keep session signed in</span>
                        </label>

                        <Button
                            type="submit"
                            disabled={form.processing}
                            className="w-full font-mono tracking-wider uppercase"
                        >
                            {form.processing ? 'Signing in...' : 'Sign In'}
                        </Button>
                    </form>
                </div>
            </main>

            <footer className="border-t border-border bg-card px-4 py-3 text-center font-mono text-[10px] tracking-widest text-muted-foreground uppercase">
                Rate-limited to 5 attempts / minute
            </footer>
        </div>
    );
}

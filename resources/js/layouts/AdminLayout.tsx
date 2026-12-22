import { Link, router, usePage } from '@inertiajs/react';
import {
    Activity,
    ArrowUpRight,
    FileText,
    GitCompareArrows,
    KeyRound,
    LayoutDashboard,
    LogOut,
    Menu,
    Package,
    Tags,
    X,
} from 'lucide-react';
import { type ReactNode, useEffect, useState } from 'react';
import { getFlashString } from '@/components/admin/shared';
import { Button } from '@/components/ui/button';
import { cn } from '@/lib/utils';
import type { SharedProps } from '@/types/picapare';

export interface AdminLayoutProps {
    title: string;
    subtitle?: string;
    actions?: ReactNode;
    children: ReactNode;
}

interface NavItem {
    label: string;
    href: string;
    icon: typeof LayoutDashboard;
    match: (path: string) => boolean;
}

const NAV_ITEMS: NavItem[] = [
    {
        label: 'Dashboard',
        href: '/admin',
        icon: LayoutDashboard,
        match: (path) => path === '/admin' || path === '/admin/',
    },
    {
        label: 'Products',
        href: '/admin/products',
        icon: Package,
        match: (path) => path.startsWith('/admin/products'),
    },
    {
        label: 'Blog',
        href: '/admin/blog',
        icon: FileText,
        match: (path) =>
            path === '/admin/blog' || (path.startsWith('/admin/blog/') && !path.startsWith('/admin/blog/taxonomies')),
    },
    {
        label: 'Taxonomies',
        href: '/admin/blog/taxonomies',
        icon: Tags,
        match: (path) => path.startsWith('/admin/blog/taxonomies'),
    },
    {
        label: 'Comparisons',
        href: '/admin/comparisons',
        icon: GitCompareArrows,
        match: (path) => path.startsWith('/admin/comparisons'),
    },
    {
        label: 'Sync Runs',
        href: '/admin/sync',
        icon: Activity,
        match: (path) => path.startsWith('/admin/sync'),
    },
    {
        label: 'MCP Tokens',
        href: '/admin/mcp-tokens',
        icon: KeyRound,
        match: (path) => path.startsWith('/admin/mcp-tokens'),
    },
];

export function AdminLayout({ title, subtitle, actions, children }: AdminLayoutProps) {
    const page = usePage<SharedProps>();
    const { locale, dir, status } = page.props;
    const [mobileMenuOpen, setMobileMenuOpen] = useState(false);

    const pathname = page.url.split('?')[0];
    const toast = getFlashString(page, 'toast') ?? (typeof status === 'string' && status.length > 0 ? status : null);

    useEffect(() => {
        document.documentElement.lang = locale;
        document.documentElement.dir = dir;
    }, [locale, dir]);

    const handleLogout = () => {
        router.post('/admin/logout');
    };

    const renderNav = (onNavigate?: () => void) => (
        <nav aria-label="Admin navigation" className="flex flex-col gap-0.5 p-3">
            {NAV_ITEMS.map((item) => {
                const active = item.match(pathname);
                const Icon = item.icon;
                return (
                    <Link
                        key={item.href}
                        href={item.href}
                        onClick={onNavigate}
                        className={cn(
                            'flex items-center gap-2.5 border px-3 py-2 font-mono text-xs tracking-wide transition-colors',
                            active
                                ? 'border-border border-s-2 border-s-primary bg-muted text-foreground'
                                : 'border-transparent text-muted-foreground hover:border-border hover:bg-muted/60 hover:text-foreground',
                        )}
                    >
                        <Icon className="size-3.5 shrink-0" />
                        <span>{item.label}</span>
                    </Link>
                );
            })}
        </nav>
    );

    const renderSidebarFooter = () => (
        <div className="mt-auto flex flex-col gap-1 border-t border-border p-3">
            <Link
                href={`/${locale}`}
                className="flex items-center justify-between border border-border bg-background px-3 py-2 font-mono text-xs text-foreground transition-colors hover:bg-muted"
            >
                <span>Back to Site</span>
                <ArrowUpRight className="size-3.5 shrink-0 text-muted-foreground" />
            </Link>
            <Button
                type="button"
                variant="outline"
                onClick={handleLogout}
                className="w-full justify-start gap-2 font-mono text-xs"
            >
                <LogOut className="size-3.5" />
                <span>Logout</span>
            </Button>
        </div>
    );

    return (
        <div className="flex min-h-screen bg-background text-foreground">
            <aside className="sticky top-0 hidden h-screen w-60 shrink-0 flex-col border-e border-border bg-card lg:flex">
                <div className="flex h-14 items-center gap-2.5 border-b border-border px-4">
                    <Link href="/admin" className="flex items-center gap-2">
                        <span className="inline-block size-3 shrink-0 bg-primary" aria-hidden="true" />
                        <span className="font-mono text-xs font-semibold tracking-[0.14em] uppercase">PICAPARE</span>
                        <span className="border border-border bg-muted px-1.5 py-0.5 font-mono text-[10px] tracking-widest text-muted-foreground uppercase">
                            ADMIN
                        </span>
                    </Link>
                </div>
                {renderNav()}
                {renderSidebarFooter()}
            </aside>

            {mobileMenuOpen && (
                <div className="fixed inset-0 z-50 flex lg:hidden">
                    <button
                        type="button"
                        aria-label="Close navigation"
                        onClick={() => setMobileMenuOpen(false)}
                        className="fixed inset-0 bg-black/40"
                    />
                    <aside className="relative z-10 flex h-full w-64 max-w-[85vw] flex-col border-e border-border bg-card">
                        <div className="flex h-14 items-center justify-between border-b border-border px-4">
                            <span className="flex items-center gap-2 font-mono text-xs font-semibold tracking-[0.14em] uppercase">
                                <span className="inline-block size-3 shrink-0 bg-primary" aria-hidden="true" />
                                PICAPARE // ADMIN
                            </span>
                            <Button
                                type="button"
                                variant="ghost"
                                size="icon-sm"
                                onClick={() => setMobileMenuOpen(false)}
                                aria-label="Close menu"
                            >
                                <X className="size-4" />
                            </Button>
                        </div>
                        {renderNav(() => setMobileMenuOpen(false))}
                        {renderSidebarFooter()}
                    </aside>
                </div>
            )}

            <div className="flex min-w-0 flex-1 flex-col">
                <header className="sticky top-0 z-30 flex min-h-14 flex-wrap items-center justify-between gap-3 border-b border-border bg-card px-4 py-2.5 sm:px-6">
                    <div className="flex min-w-0 items-center gap-3">
                        <Button
                            type="button"
                            variant="outline"
                            size="icon-sm"
                            onClick={() => setMobileMenuOpen(true)}
                            className="lg:hidden"
                            aria-label="Open navigation menu"
                        >
                            <Menu className="size-4" />
                        </Button>
                        <div className="min-w-0">
                            <h1 className="truncate font-mono text-sm font-semibold tracking-wider text-foreground uppercase">
                                {title}
                            </h1>
                            {subtitle && <p className="truncate text-xs text-muted-foreground">{subtitle}</p>}
                        </div>
                    </div>
                    {actions && <div className="flex flex-wrap items-center gap-2">{actions}</div>}
                </header>

                {toast && (
                    <div className="border-b border-border bg-card px-4 py-2.5 sm:px-6">
                        <p role="status" className="border-s-2 border-primary ps-3 font-mono text-xs text-foreground">
                            {toast}
                        </p>
                    </div>
                )}

                <main className="mx-auto w-full max-w-[1440px] flex-1 p-4 sm:p-6">{children}</main>
            </div>
        </div>
    );
}

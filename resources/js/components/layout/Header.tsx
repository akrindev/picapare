import { Link, router, usePage } from '@inertiajs/react';
import { ChevronDownIcon, GlobeIcon, MenuIcon, MoonIcon, SearchIcon, SunIcon } from 'lucide-react';
import { useEffect, useState } from 'react';
import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Sheet, SheetContent, SheetHeader, SheetTitle, SheetTrigger } from '@/components/ui/sheet';
import {
    CURRENCY_META,
    getMessages,
    LOCALE_META,
    localePath,
    SUPPORTED_CURRENCIES,
    SUPPORTED_LOCALES,
} from '@/lib/i18n';
import { cn } from '@/lib/utils';
import type { CategoryNode, Currency, Locale, SharedProps } from '@/types/picapare';

const THEME_STORAGE_KEY = 'picapare:theme:v1';

export interface HeaderProps {
    onOpenSearch: () => void;
    activeCategorySlug?: string;
}

function BrandMark() {
    return (
        <svg viewBox="0 0 24 24" className="size-5 shrink-0" aria-hidden="true">
            <rect x="1" y="1" width="22" height="22" fill="none" stroke="currentColor" strokeWidth="1.5" />
            <line x1="1" y1="12" x2="23" y2="12" stroke="currentColor" strokeWidth="1" opacity="0.35" />
            <line x1="12" y1="1" x2="12" y2="23" stroke="currentColor" strokeWidth="1" opacity="0.35" />
            <rect x="5" y="5" width="6" height="14" fill="#D94E2A" />
            <rect x="13" y="5" width="6" height="6" fill="currentColor" />
            <rect x="13" y="13" width="6" height="6" fill="none" stroke="currentColor" strokeWidth="1.25" />
        </svg>
    );
}

function CategoryDropdownItem({
    node,
    locale,
    activeCategorySlug,
}: {
    node: CategoryNode;
    locale: Locale;
    activeCategorySlug?: string;
}) {
    const isActive = activeCategorySlug === node.slug;

    if (node.children.length === 0) {
        return (
            <Link
                href={localePath(locale, `c/${node.slug}`)}
                className={cn(
                    'inline-flex h-14 items-center border-b-2 px-3 text-xs font-medium tracking-wide whitespace-nowrap transition-colors',
                    isActive
                        ? 'border-primary text-foreground'
                        : 'border-transparent text-muted-foreground hover:text-foreground',
                )}
            >
                {node.name}
            </Link>
        );
    }

    const childActive = isActive || node.children.some((child) => child.slug === activeCategorySlug);

    return (
        <DropdownMenu>
            <DropdownMenuTrigger
                render={
                    <button
                        type="button"
                        className={cn(
                            'inline-flex h-14 cursor-pointer items-center gap-1 border-b-2 px-3 text-xs font-medium tracking-wide whitespace-nowrap transition-colors outline-none',
                            childActive
                                ? 'border-primary text-foreground'
                                : 'border-transparent text-muted-foreground hover:text-foreground',
                        )}
                    />
                }
            >
                <span>{node.name}</span>
                <ChevronDownIcon className="size-3 opacity-70" />
            </DropdownMenuTrigger>
            <DropdownMenuContent align="start" className="w-60 rounded-none border border-border p-1 shadow-none">
                <DropdownMenuGroup>
                    <DropdownMenuItem
                        className="rounded-none"
                        render={<Link href={localePath(locale, `c/${node.slug}`)} />}
                    >
                        <div className="flex flex-col gap-0.5 text-start">
                            <span className="font-medium text-foreground">{node.name}</span>
                            <span className="font-mono text-[10px] tracking-wider text-primary uppercase">HUB</span>
                        </div>
                    </DropdownMenuItem>
                    <DropdownMenuSeparator className="my-1" />
                    {node.children.map((child) => (
                        <DropdownMenuItem
                            key={child.id}
                            className="rounded-none"
                            render={<Link href={localePath(locale, `c/${child.slug}`)} />}
                        >
                            <div className="flex w-full items-center justify-between gap-2 text-start">
                                <span
                                    className={cn(
                                        'truncate',
                                        activeCategorySlug === child.slug && 'font-medium text-primary',
                                    )}
                                >
                                    {child.name}
                                </span>
                                <span className="font-mono text-[10px] text-muted-foreground uppercase">
                                    {child.slug}
                                </span>
                            </div>
                        </DropdownMenuItem>
                    ))}
                </DropdownMenuGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    );
}

export function Header({ onOpenSearch, activeCategorySlug }: HeaderProps) {
    const page = usePage<SharedProps>();
    const { locale, dir, currency, categories } = page.props;
    const t = getMessages(locale);

    const [isDark, setIsDark] = useState(false);
    const [mobileOpen, setMobileOpen] = useState(false);
    const [switchingPref, setSwitchingPref] = useState(false);

    useEffect(() => {
        const stored = window.localStorage.getItem(THEME_STORAGE_KEY);
        const prefersDark =
            stored === 'dark' || (stored === null && window.matchMedia('(prefers-color-scheme: dark)').matches);
        document.documentElement.classList.toggle('dark', prefersDark);
        setIsDark(prefersDark);
    }, []);

    const toggleTheme = () => {
        const next = !isDark;
        setIsDark(next);
        document.documentElement.classList.toggle('dark', next);
        try {
            window.localStorage.setItem(THEME_STORAGE_KEY, next ? 'dark' : 'light');
        } catch {
            // Ignore storage write failures.
        }
    };

    const switchLocale = (nextLocale: Locale) => {
        if (nextLocale === locale || switchingPref) return;
        setSwitchingPref(true);
        router.post(
            '/preferences',
            { locale: nextLocale },
            {
                preserveScroll: false,
                onFinish: () => setSwitchingPref(false),
            },
        );
    };

    const switchCurrency = (nextCurrency: Currency) => {
        if (nextCurrency === currency || switchingPref) return;
        setSwitchingPref(true);
        router.post(
            '/preferences',
            { currency: nextCurrency },
            {
                preserveScroll: true,
                onFinish: () => setSwitchingPref(false),
            },
        );
    };

    const onBlogRoute = page.url.includes(`/${locale}/blog`);

    return (
        <header className="sticky top-0 z-40 h-14 w-full border-b border-border bg-background/95 backdrop-blur-xs">
            <div className="mx-auto flex h-full max-w-7xl items-center gap-2 px-4 sm:px-6">
                <Link
                    href={localePath(locale)}
                    className="flex shrink-0 items-center gap-2.5 pe-3 text-foreground transition-opacity hover:opacity-80"
                >
                    <BrandMark />
                    <span className="font-mono text-sm font-semibold tracking-[0.16em] uppercase">PICAPARE</span>
                </Link>

                <span className="hidden h-5 w-px bg-border lg:inline-block" aria-hidden="true" />

                <nav aria-label={t.common.categories} className="hidden h-full items-center lg:flex">
                    {categories.map((node) => (
                        <CategoryDropdownItem
                            key={node.id}
                            node={node}
                            locale={locale}
                            activeCategorySlug={activeCategorySlug}
                        />
                    ))}
                    <Link
                        href={localePath(locale, 'blog')}
                        className={cn(
                            'inline-flex h-14 items-center border-b-2 px-3 text-xs font-medium tracking-wide whitespace-nowrap transition-colors',
                            onBlogRoute
                                ? 'border-primary text-foreground'
                                : 'border-transparent text-muted-foreground hover:text-foreground',
                        )}
                    >
                        {t.common.blog}
                    </Link>
                </nav>

                <div className="ms-auto flex items-center gap-1.5">
                    <Button
                        type="button"
                        variant="outline"
                        size="sm"
                        onClick={onOpenSearch}
                        className="h-8 gap-2 rounded-none border-border bg-card px-2.5 text-muted-foreground hover:text-foreground"
                        aria-label={t.common.search}
                    >
                        <SearchIcon className="size-3.5" />
                        <span className="hidden text-xs sm:inline">{t.common.search}</span>
                        <kbd className="hidden border border-border bg-muted px-1 font-mono text-[10px] leading-4 text-muted-foreground md:inline-block">
                            {t.common.searchShortcut}
                        </kbd>
                    </Button>

                    <DropdownMenu>
                        <DropdownMenuTrigger
                            render={
                                <Button
                                    type="button"
                                    variant="outline"
                                    size="sm"
                                    disabled={switchingPref}
                                    className="hidden h-8 gap-1 rounded-none border-border bg-card px-2 font-mono text-[11px] sm:inline-flex"
                                    aria-label={t.common.currency}
                                />
                            }
                        >
                            <span>{currency}</span>
                            <ChevronDownIcon className="size-3 opacity-60" />
                        </DropdownMenuTrigger>
                        <DropdownMenuContent
                            align="end"
                            className="w-48 rounded-none border border-border p-1 shadow-none"
                        >
                            <DropdownMenuGroup>
                                <DropdownMenuLabel className="font-mono text-[10px] tracking-widest uppercase">
                                    {t.common.currency}
                                </DropdownMenuLabel>
                                <DropdownMenuSeparator className="my-1" />
                                {SUPPORTED_CURRENCIES.map((code) => (
                                    <DropdownMenuItem
                                        key={code}
                                        className={cn(
                                            'cursor-pointer justify-between rounded-none font-mono text-xs',
                                            code === currency && 'bg-muted font-semibold text-primary',
                                        )}
                                        onClick={() => switchCurrency(code)}
                                    >
                                        <span>{code}</span>
                                        <span className="text-[10px] text-muted-foreground">
                                            {CURRENCY_META[code].symbol}
                                        </span>
                                    </DropdownMenuItem>
                                ))}
                            </DropdownMenuGroup>
                        </DropdownMenuContent>
                    </DropdownMenu>

                    <DropdownMenu>
                        <DropdownMenuTrigger
                            render={
                                <Button
                                    type="button"
                                    variant="outline"
                                    size="sm"
                                    disabled={switchingPref}
                                    className="hidden h-8 gap-1 rounded-none border-border bg-card px-2 font-mono text-[11px] sm:inline-flex"
                                    aria-label={t.common.language}
                                />
                            }
                        >
                            <GlobeIcon className="size-3 opacity-70" />
                            <span>{LOCALE_META[locale].shortLabel}</span>
                        </DropdownMenuTrigger>
                        <DropdownMenuContent
                            align="end"
                            className="w-52 rounded-none border border-border p-1 shadow-none"
                        >
                            <DropdownMenuGroup>
                                <DropdownMenuLabel className="font-mono text-[10px] tracking-widest uppercase">
                                    {t.common.language}
                                </DropdownMenuLabel>
                                <DropdownMenuSeparator className="my-1" />
                                {SUPPORTED_LOCALES.map((code) => {
                                    const meta = LOCALE_META[code];
                                    return (
                                        <DropdownMenuItem
                                            key={code}
                                            className={cn(
                                                'cursor-pointer justify-between rounded-none text-xs',
                                                code === locale && 'bg-muted font-semibold text-primary',
                                            )}
                                            onClick={() => switchLocale(code)}
                                        >
                                            <span>{meta.nativeLabel}</span>
                                            <span className="font-mono text-[10px] text-muted-foreground uppercase">
                                                {meta.shortLabel}
                                                {meta.dir === 'rtl' ? ' · RTL' : ''}
                                            </span>
                                        </DropdownMenuItem>
                                    );
                                })}
                            </DropdownMenuGroup>
                        </DropdownMenuContent>
                    </DropdownMenu>

                    <Button
                        type="button"
                        variant="outline"
                        size="icon-sm"
                        onClick={toggleTheme}
                        className="size-8 rounded-none border-border bg-card"
                        aria-label={t.common.toggleTheme}
                    >
                        {isDark ? <SunIcon className="size-3.5" /> : <MoonIcon className="size-3.5" />}
                    </Button>

                    <Sheet open={mobileOpen} onOpenChange={setMobileOpen}>
                        <SheetTrigger
                            render={
                                <Button
                                    type="button"
                                    variant="outline"
                                    size="icon-sm"
                                    className="size-8 rounded-none border-border bg-card lg:hidden"
                                    aria-label={t.common.menu}
                                />
                            }
                        >
                            <MenuIcon className="size-4" />
                        </SheetTrigger>
                        <SheetContent
                            side={dir === 'rtl' ? 'left' : 'right'}
                            className="w-80 rounded-none border-border bg-background p-0 shadow-none"
                        >
                            <SheetHeader className="border-b border-border px-4 py-3 text-start">
                                <SheetTitle className="font-mono text-xs tracking-[0.16em] uppercase">
                                    PICAPARE // {LOCALE_META[locale].shortLabel}
                                </SheetTitle>
                            </SheetHeader>

                            <div className="flex flex-1 flex-col overflow-y-auto p-4">
                                <div className="flex flex-col gap-1 border-b border-border pb-4">
                                    <span className="mb-1 font-mono text-[10px] tracking-widest text-muted-foreground uppercase">
                                        {t.common.categories}
                                    </span>
                                    {categories.map((node) => (
                                        <div key={node.id} className="flex flex-col">
                                            <Link
                                                href={localePath(locale, `c/${node.slug}`)}
                                                onClick={() => setMobileOpen(false)}
                                                className={cn(
                                                    'flex items-center justify-between border border-transparent px-2 py-2 text-xs font-medium hover:border-border hover:bg-card',
                                                    activeCategorySlug === node.slug && 'border-primary text-primary',
                                                )}
                                            >
                                                <span>{node.name}</span>
                                                <span className="font-mono text-[10px] text-muted-foreground uppercase">
                                                    {node.isComparable ? t.home.leafBadge : t.home.hubBadge}
                                                </span>
                                            </Link>
                                            {node.children.length > 0 && (
                                                <div className="ms-3 flex flex-col border-s border-border ps-2">
                                                    {node.children.map((child) => (
                                                        <Link
                                                            key={child.id}
                                                            href={localePath(locale, `c/${child.slug}`)}
                                                            onClick={() => setMobileOpen(false)}
                                                            className={cn(
                                                                'px-2 py-1.5 text-xs text-muted-foreground hover:text-foreground',
                                                                activeCategorySlug === child.slug &&
                                                                    'font-medium text-primary',
                                                            )}
                                                        >
                                                            {child.name}
                                                        </Link>
                                                    ))}
                                                </div>
                                            )}
                                        </div>
                                    ))}
                                </div>

                                <div className="flex flex-col gap-1 border-b border-border py-4">
                                    <Link
                                        href={localePath(locale, 'blog')}
                                        onClick={() => setMobileOpen(false)}
                                        className="px-2 py-2 text-xs font-medium hover:bg-card"
                                    >
                                        {t.common.blog}
                                    </Link>
                                    <Link
                                        href="/admin"
                                        onClick={() => setMobileOpen(false)}
                                        className="px-2 py-2 font-mono text-xs text-muted-foreground hover:bg-card hover:text-foreground"
                                    >
                                        {t.footer.adminConsole}
                                    </Link>
                                </div>

                                <div className="flex flex-col gap-3 pt-4">
                                    <div>
                                        <span className="mb-2 block font-mono text-[10px] tracking-widest text-muted-foreground uppercase">
                                            {t.common.language}
                                        </span>
                                        <div className="grid grid-cols-2 gap-1.5">
                                            {SUPPORTED_LOCALES.map((code) => (
                                                <Button
                                                    key={code}
                                                    type="button"
                                                    size="sm"
                                                    variant={code === locale ? 'default' : 'outline'}
                                                    className="justify-between rounded-none font-mono text-[11px]"
                                                    disabled={switchingPref}
                                                    onClick={() => {
                                                        setMobileOpen(false);
                                                        switchLocale(code);
                                                    }}
                                                >
                                                    <span>{LOCALE_META[code].shortLabel}</span>
                                                    <span className="truncate text-[10px] opacity-80">
                                                        {LOCALE_META[code].nativeLabel}
                                                    </span>
                                                </Button>
                                            ))}
                                        </div>
                                    </div>

                                    <div>
                                        <span className="mb-2 block font-mono text-[10px] tracking-widest text-muted-foreground uppercase">
                                            {t.common.currency}
                                        </span>
                                        <div className="grid grid-cols-3 gap-1.5">
                                            {SUPPORTED_CURRENCIES.map((code) => (
                                                <Button
                                                    key={code}
                                                    type="button"
                                                    size="sm"
                                                    variant={code === currency ? 'default' : 'outline'}
                                                    className="rounded-none font-mono text-[11px]"
                                                    disabled={switchingPref}
                                                    onClick={() => {
                                                        setMobileOpen(false);
                                                        switchCurrency(code);
                                                    }}
                                                >
                                                    {code}
                                                </Button>
                                            ))}
                                        </div>
                                    </div>
                                </div>
                            </div>
                        </SheetContent>
                    </Sheet>
                </div>
            </div>
        </header>
    );
}

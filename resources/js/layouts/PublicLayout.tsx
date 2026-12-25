import { usePage } from '@inertiajs/react';
import { type ReactNode, useCallback, useEffect, useRef, useState } from 'react';
import { AsciiFooter } from '@/components/layout/AsciiFooter';
import { CompareDock } from '@/components/layout/CompareDock';
import { Header } from '@/components/layout/Header';
import { SearchModal } from '@/components/layout/SearchModal';
import { TrackingConsent } from '@/components/layout/TrackingConsent';
import { PageTransition } from '@/components/motion/page-transition';
import { useCompareTray } from '@/lib/compare-tray';
import { cn } from '@/lib/utils';
import type { SharedProps } from '@/types/picapare';

export interface PublicLayoutProps {
    children: ReactNode;
    activeCategorySlug?: string;
    searchOpenExternal?: boolean;
    onSearchOpenChange?: (open: boolean) => void;
}

export function PublicLayout({
    children,
    activeCategorySlug,
    searchOpenExternal,
    onSearchOpenChange,
}: PublicLayoutProps) {
    const page = usePage<SharedProps>();
    const { locale, dir, status } = page.props;
    const { totalCount } = useCompareTray();
    const [managingTracking, setManagingTracking] = useState(false);

    const [internalSearchOpen, setInternalSearchOpen] = useState(false);
    const searchOpen = searchOpenExternal ?? internalSearchOpen;
    const setSearchOpen = useCallback(
        (next: boolean) => {
            if (onSearchOpenChange) {
                onSearchOpenChange(next);
            } else {
                setInternalSearchOpen(next);
            }
        },
        [onSearchOpenChange],
    );

    const searchOpenRef = useRef(searchOpen);
    searchOpenRef.current = searchOpen;
    const setSearchOpenRef = useRef(setSearchOpen);
    setSearchOpenRef.current = setSearchOpen;

    const flashPayload = (page as { flash?: Record<string, unknown> }).flash;
    const flashMessage =
        typeof flashPayload?.toast === 'string'
            ? flashPayload.toast
            : typeof status === 'string' && status.length > 0
              ? status
              : null;

    useEffect(() => {
        document.documentElement.lang = locale;
        document.documentElement.dir = dir;
    }, [locale, dir]);

    useEffect(() => {
        const handleKeyDown = (event: KeyboardEvent) => {
            if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 'k') {
                event.preventDefault();
                setSearchOpenRef.current(!searchOpenRef.current);
            }
        };
        window.addEventListener('keydown', handleKeyDown);
        return () => window.removeEventListener('keydown', handleKeyDown);
    }, []);

    return (
        <div className={cn('flex min-h-screen flex-col bg-background text-foreground', totalCount > 0 && 'pb-16')}>
            <Header onOpenSearch={() => setSearchOpen(true)} activeCategorySlug={activeCategorySlug} />
            <TrackingConsent managing={managingTracking} onClose={() => setManagingTracking(false)} />

            {flashMessage && (
                <div className="border-b border-border bg-card">
                    <div className="mx-auto max-w-7xl px-4 py-2.5 sm:px-6">
                        <p className="border-s-2 border-primary ps-3 font-mono text-xs text-foreground">
                            {flashMessage}
                        </p>
                    </div>
                </div>
            )}

            <main className="flex-1">
                <PageTransition transitionKey={page.url.split('?')[0]}>{children}</PageTransition>
            </main>

            <AsciiFooter onManageTracking={() => setManagingTracking(true)} />

            <CompareDock currentCategorySlug={activeCategorySlug} />

            <SearchModal open={searchOpen} onOpenChange={setSearchOpen} categorySlug={activeCategorySlug} />
        </div>
    );
}

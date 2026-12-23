import { useCallback, useEffect, useMemo, useState } from 'react';
import { localePath } from '@/lib/i18n';
import type { CompareTrayItem, CompareTrayMap, Locale } from '@/types/picapare';

export const COMPARE_TRAY_STORAGE_KEY = 'picapare:compare-tray:v1';
export const MAX_COMPARE_ITEMS = 10;
const TRAY_EVENT_NAME = 'picapare:compare-tray-change';

function sanitizeTrayMap(raw: unknown): CompareTrayMap {
    if (!raw || typeof raw !== 'object' || Array.isArray(raw)) return {};
    const out: CompareTrayMap = {};
    for (const [slug, value] of Object.entries(raw)) {
        if (!slug || !Array.isArray(value)) continue;
        const items = value
            .filter(
                (entry): entry is CompareTrayItem =>
                    Boolean(entry) &&
                    typeof entry === 'object' &&
                    typeof (entry as CompareTrayItem).productSlug === 'string' &&
                    typeof (entry as CompareTrayItem).categorySlug === 'string',
            )
            .slice(0, MAX_COMPARE_ITEMS);
        if (items.length > 0) {
            out[slug] = items;
        }
    }
    return out;
}

function readStorage(): CompareTrayMap {
    if (typeof window === 'undefined') return {};
    try {
        const raw = window.localStorage.getItem(COMPARE_TRAY_STORAGE_KEY);
        if (!raw) return {};
        return sanitizeTrayMap(JSON.parse(raw));
    } catch {
        return {};
    }
}

function writeStorage(map: CompareTrayMap): void {
    if (typeof window === 'undefined') return;
    try {
        window.localStorage.setItem(COMPARE_TRAY_STORAGE_KEY, JSON.stringify(map));
    } catch {
        // Ignore storage quota or private browsing write failures.
    }
    window.dispatchEvent(new CustomEvent<CompareTrayMap>(TRAY_EVENT_NAME, { detail: map }));
}

export function buildCompareUrl(locale: Locale, categorySlug: string, items: CompareTrayItem[]): string {
    const tokens = items.map((item) =>
        item.variantSlug ? `${item.productSlug}:${item.variantSlug}` : item.productSlug,
    );
    const base = localePath(locale, `compare/${encodeURIComponent(categorySlug)}`);
    return tokens.length > 0 ? `${base}?items=${encodeURIComponent(tokens.join(',')).replace(/%2C/gi, ',')}` : base;
}

export interface AddTrayResult {
    added: boolean;
    reason?: 'exists' | 'full';
}

export function useCompareTray() {
    const [trays, setTrays] = useState<CompareTrayMap>({});
    const [hydrated, setHydrated] = useState(false);

    useEffect(() => {
        setTrays(readStorage());
        setHydrated(true);

        const handleLocalSync = (event: Event) => {
            const custom = event as CustomEvent<CompareTrayMap>;
            setTrays(custom.detail ? sanitizeTrayMap(custom.detail) : readStorage());
        };

        const handleStorage = (event: StorageEvent) => {
            if (event.key === COMPARE_TRAY_STORAGE_KEY) {
                setTrays(readStorage());
            }
        };

        window.addEventListener(TRAY_EVENT_NAME, handleLocalSync);
        window.addEventListener('storage', handleStorage);
        return () => {
            window.removeEventListener(TRAY_EVENT_NAME, handleLocalSync);
            window.removeEventListener('storage', handleStorage);
        };
    }, []);

    const updateTrays = useCallback((updater: (prev: CompareTrayMap) => CompareTrayMap) => {
        const current = readStorage();
        const next = sanitizeTrayMap(updater(current));
        setTrays(next);
        writeStorage(next);
    }, []);

    const getItems = useCallback((categorySlug: string): CompareTrayItem[] => trays[categorySlug] ?? [], [trays]);

    const hasItem = useCallback(
        (categorySlug: string, productSlug: string): boolean =>
            (trays[categorySlug] ?? []).some((entry) => entry.productSlug === productSlug),
        [trays],
    );

    const addItem = useCallback((item: CompareTrayItem): AddTrayResult => {
        const current = readStorage();
        const list = current[item.categorySlug] ?? [];
        if (list.some((entry) => entry.productSlug === item.productSlug)) {
            return { added: false, reason: 'exists' };
        }
        if (list.length >= MAX_COMPARE_ITEMS) {
            return { added: false, reason: 'full' };
        }
        const next = { ...current, [item.categorySlug]: [...list, item] };
        setTrays(next);
        writeStorage(next);
        return { added: true };
    }, []);

    const removeItem = useCallback(
        (categorySlug: string, productSlug: string) => {
            updateTrays((prev) => {
                const filtered = (prev[categorySlug] ?? []).filter((entry) => entry.productSlug !== productSlug);
                if (filtered.length === 0) {
                    const copy = { ...prev };
                    delete copy[categorySlug];
                    return copy;
                }
                return { ...prev, [categorySlug]: filtered };
            });
        },
        [updateTrays],
    );

    const toggleItem = useCallback(
        (item: CompareTrayItem): AddTrayResult => {
            const current = readStorage();
            const list = current[item.categorySlug] ?? [];
            if (list.some((entry) => entry.productSlug === item.productSlug)) {
                removeItem(item.categorySlug, item.productSlug);
                return { added: false };
            }
            return addItem(item);
        },
        [addItem, removeItem],
    );

    const reorderItems = useCallback(
        (categorySlug: string, fromIndex: number, toIndex: number) => {
            updateTrays((prev) => {
                const list = [...(prev[categorySlug] ?? [])];
                if (
                    fromIndex < 0 ||
                    toIndex < 0 ||
                    fromIndex >= list.length ||
                    toIndex >= list.length ||
                    fromIndex === toIndex
                ) {
                    return prev;
                }
                const [moved] = list.splice(fromIndex, 1);
                list.splice(toIndex, 0, moved);
                return { ...prev, [categorySlug]: list };
            });
        },
        [updateTrays],
    );

    const clearCategory = useCallback(
        (categorySlug: string) => {
            updateTrays((prev) => {
                const copy = { ...prev };
                delete copy[categorySlug];
                return copy;
            });
        },
        [updateTrays],
    );

    const replaceCategory = useCallback(
        (categorySlug: string, items: CompareTrayItem[]) => {
            updateTrays((prev) => {
                const nextItems = items.slice(0, MAX_COMPARE_ITEMS);
                if (nextItems.length === 0) {
                    const copy = { ...prev };
                    delete copy[categorySlug];
                    return copy;
                }
                return { ...prev, [categorySlug]: nextItems };
            });
        },
        [updateTrays],
    );

    const activeCategories = useMemo(
        () => Object.keys(trays).filter((slug) => (trays[slug]?.length ?? 0) > 0),
        [trays],
    );
    const totalCount = useMemo(() => Object.values(trays).reduce((sum, list) => sum + list.length, 0), [trays]);

    return {
        trays,
        hydrated,
        activeCategories,
        totalCount,
        getItems,
        hasItem,
        addItem,
        removeItem,
        toggleItem,
        reorderItems,
        clearCategory,
        replaceCategory,
        buildCompareUrl: (locale: Locale, categorySlug: string) =>
            buildCompareUrl(locale, categorySlug, trays[categorySlug] ?? []),
    };
}

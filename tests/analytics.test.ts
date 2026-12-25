/// <reference types="bun" />
import { expect, test } from 'bun:test';
import { monitorPage, rememberChoice, savedChoice } from '../resources/js/lib/analytics';

test('only opted-in providers get one view per navigation and comparisons of two or more items', () => {
    const scripts: string[] = [];
    const storage = new Map<string, string>();
    let reloads = 0;
    const browser = {
        localStorage: {
            getItem: (key: string) => storage.get(key) ?? null,
            setItem: (key: string, value: string) => storage.set(key, value),
        },
        location: { origin: 'https://example.test', reload: () => reloads++ },
        dataLayer: [] as IArguments[],
        fbq: undefined as { queue: IArguments[] } | undefined,
    };
    Object.assign(globalThis, {
        window: browser,
        document: {
            createElement: () => ({}),
            head: { append: ({ src }: { src: string }) => scripts.push(src) },
        },
    });
    const ga = { ga: 'G-A123456789', pixel: null };
    const both = { ...ga, pixel: '123456789012345' };
    expect(savedChoice(ga)).toBeNull();
    monitorPage(ga, '/en', 0);
    rememberChoice(ga, false);
    monitorPage(ga, '/en', 0);
    expect(scripts).toEqual([]);
    rememberChoice(ga, true);
    expect(savedChoice(both)).toBeNull();
    monitorPage(ga, '/admin/settings', 0);
    monitorPage({ ga: null, pixel: null }, '/en', 0);
    expect(scripts).toEqual([]);
    monitorPage(ga, '/en?email=private', 0);
    expect(scripts).toEqual(['https://www.googletagmanager.com/gtag/js?id=G-A123456789']);
    const events = () => browser.dataLayer.filter((args) => args[0] === 'event').map((args) => args[1]);
    expect(events()).toEqual(['page_view']);
    expect(JSON.stringify(browser.dataLayer)).not.toContain('private');
    rememberChoice(ga, false);
    monitorPage(ga, '/ja', 0);
    expect(events()).toEqual(['page_view']);
    expect(reloads).toBe(1);
    rememberChoice(both, true);
    monitorPage(both, '/en/compare/cameras?items=a', 1);
    monitorPage(both, '/en/compare/cameras?items=a,b', 2);
    monitorPage(both, '/en/compare/cameras?items=a,b', 2);
    expect(scripts.at(-1)).toBe('https://connect.facebook.net/en_US/fbevents.js');
    expect(events()).toEqual(['page_view', 'page_view', 'page_view', 'compare_products']);
    expect(browser.fbq?.queue.filter((args) => args[0].startsWith('track')).map((args) => args[1])).toEqual([
        'PageView',
        'PageView',
        'CompareProducts',
    ]);
    rememberChoice(both, false);
    monitorPage(both, '/ar', 0);
    expect(browser.fbq?.queue.at(-1)?.[1]).toBe('revoke');
    expect(reloads).toBe(2);
});

test('admin links in public layout force a full document navigation', async () => {
    const header = await Bun.file(new URL('../resources/js/components/layout/Header.tsx', import.meta.url)).text();
    const footer = await Bun.file(new URL('../resources/js/components/layout/AsciiFooter.tsx', import.meta.url)).text();
    for (const source of [header, footer]) {
        expect(source).not.toMatch(/<Link\b[^>]*\bhref=["']\/admin(?:\/|["'])/);
        expect(source).toMatch(/<a\b[^>]*\bhref=["']\/admin(?:\/|["'])/);
    }
});

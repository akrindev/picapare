import { Link, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';
import { Brand } from '@/components/layout/Brand';
import { privacyText } from '@/components/layout/TrackingConsent';
import { getMessages, LOCALE_META, localePath } from '@/lib/i18n';
import type { SharedProps } from '@/types/picapare';

const FRAME_INTERVAL_MS = 1000 / 14;
const LATTICE_COLS = 96;
const LATTICE_ROWS = 13;
const SHIMMER_GLYPHS = [' ', '·', '·', ':', '+', '=', '/', '\\', '#'] as const;

const WORDMARK_LINES = [
    '██████╗  ██╗  ██████╗  █████╗  ██████╗   █████╗  ██████╗  ███████╗',
    '██╔══██╗ ██║ ██╔════╝ ██╔══██╗ ██╔══██╗ ██╔══██╗ ██╔══██╗ ██╔════╝',
    '██████╔╝ ██║ ██║      ███████║ ██████╔╝ ███████║ ██████╔╝ █████╗  ',
    '██╔═══╝  ██║ ██║      ██╔══██║ ██╔═══╝  ██╔══██║ ██╔══██╗ ██╔══╝  ',
    '██║      ██║ ╚██████╗ ██║  ██║ ██║      ██║  ██║ ██║  ██║ ███████╗',
    '╚═╝      ╚═╝  ╚═════╝ ╚═╝  ╚═╝ ╚═╝      ╚═╝  ╚═╝ ╚═╝  ╚═╝ ╚══════╝',
] as const;

const WORDMARK_WIDTH = WORDMARK_LINES[0].length;
const WORDMARK_START_COL = Math.floor((LATTICE_COLS - WORDMARK_WIDTH) / 2);
const WORDMARK_START_ROW = 3;

function renderBlueprintFrame(tick: number): string {
    const lines: string[] = [];

    for (let row = 0; row < LATTICE_ROWS; row += 1) {
        let line = '';
        const wordRow = row - WORDMARK_START_ROW;
        const hasWordRow = wordRow >= 0 && wordRow < WORDMARK_LINES.length;

        for (let col = 0; col < LATTICE_COLS; col += 1) {
            if (hasWordRow) {
                const wordCol = col - WORDMARK_START_COL;
                if (wordCol >= 0 && wordCol < WORDMARK_WIDTH) {
                    const ch = WORDMARK_LINES[wordRow][wordCol];
                    if (ch !== ' ') {
                        line += ch;
                        continue;
                    }
                }
            }

            if (row === 0 || row === LATTICE_ROWS - 1) {
                line += col % 12 === 0 ? '+' : col % 2 === 0 ? '=' : '·';
                continue;
            }

            if (col === 0 || col === LATTICE_COLS - 1) {
                line += row % 3 === 0 ? '+' : ':';
                continue;
            }

            const waveA = Math.sin((col + tick * 1.4) * 0.16 + row * 0.45);
            const waveB = Math.cos((col - tick * 0.9) * 0.11 - row * 0.55);
            const energy = waveA * 0.55 + waveB * 0.45;
            const isGridCross = row % 4 === 0 && col % 8 === 0;

            if (isGridCross) {
                line += '+';
            } else if (energy > 0.78) {
                line += '#';
            } else if (energy > 0.58) {
                line += (col + row + tick) % 2 === 0 ? '/' : '\\';
            } else if (energy > 0.36) {
                line += '=';
            } else if (energy > 0.12) {
                line += ':';
            } else if (energy > -0.2) {
                line += '·';
            } else {
                line += SHIMMER_GLYPHS[0];
            }
        }
        lines.push(line);
    }

    return lines.join('\n');
}

function formatSyncTimestamp(raw: string | null, fallback: string): string {
    if (!raw) return fallback;
    const trimmed = raw.trim();
    if (trimmed.length >= 16) {
        return `${trimmed.slice(0, 10)} ${trimmed.slice(11, 16)} UTC`;
    }
    return trimmed;
}

export function AsciiFooter({ onManageTracking }: { onManageTracking: () => void }) {
    const { locale, dir, currency, exchangeRates, lastFxSync, categories, tracking } = usePage<SharedProps>().props;
    const t = getMessages(locale);

    const containerRef = useRef<HTMLDivElement | null>(null);
    const [frame, setFrame] = useState<string>(() => renderBlueprintFrame(0));
    const [isVisible, setIsVisible] = useState(false);
    const [reducedMotion, setReducedMotion] = useState(false);

    useEffect(() => {
        const media = window.matchMedia('(prefers-reduced-motion: reduce)');
        setReducedMotion(media.matches);

        const handleChange = (event: MediaQueryListEvent) => {
            setReducedMotion(event.matches);
        };
        media.addEventListener('change', handleChange);
        return () => media.removeEventListener('change', handleChange);
    }, []);

    useEffect(() => {
        const node = containerRef.current;
        if (!node || typeof IntersectionObserver === 'undefined') {
            setIsVisible(true);
            return;
        }

        const observer = new IntersectionObserver(
            ([entry]) => {
                setIsVisible(Boolean(entry?.isIntersecting));
            },
            { threshold: 0.01 },
        );

        observer.observe(node);
        return () => observer.disconnect();
    }, []);

    useEffect(() => {
        if (!isVisible || reducedMotion) {
            return;
        }

        let rafId = 0;
        let lastFrameTime = 0;
        let tick = 0;

        const step = (now: number) => {
            if (now - lastFrameTime >= FRAME_INTERVAL_MS) {
                lastFrameTime = now;
                tick += 1;
                setFrame(renderBlueprintFrame(tick));
            }
            rafId = window.requestAnimationFrame(step);
        };

        rafId = window.requestAnimationFrame(step);
        return () => window.cancelAnimationFrame(rafId);
    }, [isVisible, reducedMotion]);

    const fxReadout = exchangeRates[currency] ? `1 USD = ${exchangeRates[currency]} ${currency}` : `${currency}`;
    const leafCategories = categories.flatMap((cat) => (cat.children.length > 0 ? cat.children : [cat]));

    return (
        <footer className="mt-16 border-t border-border bg-card text-foreground">
            <div ref={containerRef} className="overflow-hidden border-b border-border bg-background">
                <div className="mx-auto max-w-7xl px-4 py-6 sm:px-6">
                    <pre
                        aria-hidden="true"
                        dir="ltr"
                        className="mx-auto w-full overflow-hidden text-center font-mono text-[6px] leading-[1.15] tracking-tight text-foreground/75 select-none sm:text-[9px] md:text-[11px] lg:text-[13px]"
                    >
                        {frame}
                    </pre>
                </div>
            </div>

            <div className="border-b border-border bg-muted/40">
                <div className="mx-auto grid max-w-7xl grid-cols-1 divide-y divide-border font-mono text-[11px] sm:grid-cols-3 sm:divide-x sm:divide-y-0 sm:rtl:divide-x-reverse">
                    <div className="flex items-center justify-between gap-2 px-4 py-2.5 sm:px-6">
                        <span className="tracking-widest text-muted-foreground uppercase">
                            {t.footer.readoutLocale}
                        </span>
                        <span className="font-medium text-foreground uppercase">
                            {LOCALE_META[locale].shortLabel} / {dir}
                        </span>
                    </div>
                    <div className="flex items-center justify-between gap-2 px-4 py-2.5 sm:px-6">
                        <span className="tracking-widest text-muted-foreground uppercase">
                            {t.footer.readoutCurrency}
                        </span>
                        <span className="font-medium text-primary tabular-nums">{fxReadout}</span>
                    </div>
                    <div className="flex items-center justify-between gap-2 px-4 py-2.5 sm:px-6">
                        <span className="tracking-widest text-muted-foreground uppercase">
                            {t.footer.readoutFxSync}
                        </span>
                        <span className="font-medium text-foreground tabular-nums">
                            {formatSyncTimestamp(lastFxSync, t.footer.fxUnavailable)}
                        </span>
                    </div>
                </div>
            </div>

            <div className="mx-auto grid max-w-7xl grid-cols-1 gap-8 px-4 py-10 sm:grid-cols-2 sm:px-6 lg:grid-cols-4">
                <div className="flex flex-col gap-2 text-start">
                    <Link href={localePath(locale)} className="flex w-fit text-lg">
                        <Brand />
                    </Link>
                    <p className="text-xs leading-relaxed text-muted-foreground">{t.footer.blueprintNote}</p>
                    <p className="pt-2 font-mono text-[10px] tracking-widest text-muted-foreground uppercase">
                        {t.common.brandTagline}
                    </p>
                </div>

                <div className="flex flex-col gap-2 text-start">
                    <h3 className="font-mono text-[10px] font-semibold tracking-[0.16em] text-muted-foreground uppercase">
                        {t.footer.colCategories}
                    </h3>
                    <ul className="flex flex-col gap-1.5 text-xs">
                        {leafCategories.map((cat) => (
                            <li key={cat.id}>
                                <Link
                                    href={localePath(locale, `c/${cat.slug}`)}
                                    className="text-muted-foreground transition-colors hover:text-primary"
                                >
                                    {cat.name}
                                </Link>
                            </li>
                        ))}
                    </ul>
                </div>

                <div className="flex flex-col gap-2 text-start">
                    <h3 className="font-mono text-[10px] font-semibold tracking-[0.16em] text-muted-foreground uppercase">
                        {t.footer.colNavigation}
                    </h3>
                    <ul className="flex flex-col gap-1.5 text-xs">
                        <li>
                            <Link
                                href={localePath(locale)}
                                className="text-muted-foreground transition-colors hover:text-primary"
                            >
                                {t.footer.home}
                            </Link>
                        </li>
                        <li>
                            <Link
                                href={localePath(locale, 'blog')}
                                className="text-muted-foreground transition-colors hover:text-primary"
                            >
                                {t.footer.editorial}
                            </Link>
                        </li>
                        {categories.map((cat) => (
                            <li key={`top-${cat.id}`}>
                                <Link
                                    href={localePath(locale, `c/${cat.slug}`)}
                                    className="text-muted-foreground transition-colors hover:text-primary"
                                >
                                    {cat.name}
                                </Link>
                            </li>
                        ))}
                    </ul>
                </div>

                <div className="flex flex-col gap-2 text-start">
                    <h3 className="font-mono text-[10px] font-semibold tracking-[0.16em] text-muted-foreground uppercase">
                        {t.footer.colSystem}
                    </h3>
                    <ul className="flex flex-col gap-1.5 font-mono text-xs">
                        <li>
                            {/* Leave the public document and its optional analytics scripts behind. */}
                            <a href="/admin" className="text-muted-foreground transition-colors hover:text-primary">
                                {t.footer.adminConsole}
                            </a>
                        </li>
                        {(tracking?.ga || tracking?.pixel) && (
                            <li>
                                <button
                                    type="button"
                                    className="cursor-pointer text-muted-foreground hover:text-primary"
                                    onClick={onManageTracking}
                                >
                                    {privacyText[locale].manage}
                                </button>
                            </li>
                        )}
                        <li className="text-muted-foreground">0px // SWISS BLUEPRINT</li>
                        <li className="text-muted-foreground">4 LOCALES // 6 FX</li>
                    </ul>
                </div>
            </div>

            <div className="border-t border-border">
                <div className="mx-auto flex max-w-7xl flex-wrap items-center justify-between gap-2 px-4 py-4 font-mono text-[10px] tracking-widest text-muted-foreground uppercase sm:px-6">
                    <span>{t.footer.rights}</span>
                    <span>
                        LOCALE:{locale} · FX:{currency}
                    </span>
                </div>
            </div>
        </footer>
    );
}

import { motion } from 'motion/react';
import { useId } from 'react';
import { Monogram } from '@/components/layout/Brand';
import { EASE_MECHANICAL } from '@/components/motion/motion-section';

function Phone({ pattern }: { pattern: number }) {
    return (
        <g transform="translate(92 33)">
            <path d="M0 0 49-23 56-20 7 3Z" />
            <path d="M0 0 7 3v105l-7-4Z" fill="currentColor" />
            <path d="M3 19v10m0 3v10" stroke="var(--card)" />
            <g transform="matrix(1 -.47 0 1 7 3)">
                <rect width="49" height="105" />
                {pattern % 2 === 1 ? (
                    <>
                        <rect x="3" y="4" width="43" height="97" fill="currentColor" />
                        <g transform="translate(5 94) rotate(-90) scale(.99 .66)" fill="none" stroke="var(--card)">
                            <Wallpaper pattern={pattern} />
                            <path
                                className="moving-part screen-glint"
                                d="M5 53 26 4h9L14 53Z"
                                fill="var(--card)"
                                stroke="none"
                                opacity=".24"
                            />
                        </g>
                        <path d="M19 8h11m-14 89h17" stroke="var(--card)" />
                    </>
                ) : (
                    <>
                        <g className="moving-part camera-module">
                            <rect x="4" y="4" width="27" height="31" />
                            {[
                                [11, 12],
                                [11, 26],
                                [23, 19],
                            ].map(([cx, cy]) => (
                                <g key={cy}>
                                    <circle cx={cx} cy={cy} r="6" fill="currentColor" />
                                    <circle cx={cx} cy={cy} r="3.5" stroke="var(--card)" />
                                </g>
                            ))}
                            <circle cx="23" cy="9" r="2" />
                            <circle cx="23" cy="29" r="1" fill="currentColor" />
                        </g>
                        <g transform="translate(21 52) scale(.26)" stroke="none">
                            <Monogram />
                        </g>
                        <path d="M18 96h14m-10 3h6" />
                    </>
                )}
            </g>
        </g>
    );
}

function Wallpaper({ pattern }: { pattern: number }) {
    switch (pattern) {
        case 1:
            return (
                <>
                    <circle cx="42" cy="23" r="14" fill="var(--card)" />
                    <path d="M3 40 30 23 42 33 65 18 82 31V54H3Z" fill="currentColor" />
                    <path d="M3 48 30 31 42 41 65 26 82 39M3 54 30 37 42 47 65 32 82 45" />
                </>
            );
        case 2:
            return (
                <>
                    {[0, 1, 2, 3, 4].map((i) => (
                        <ellipse
                            key={i}
                            cx={30 + i * 6}
                            cy="28"
                            rx="12"
                            ry="20"
                            transform={`rotate(${i * 16 - 32} ${30 + i * 6} 28)`}
                        />
                    ))}
                </>
            );
        case 3:
            return (
                <>
                    {Array.from({ length: 7 }, (_, i) => (
                        <path key={i} transform={`translate(0 ${i * 4})`} d="M4 26Q18 1 39 18T81 6" />
                    ))}
                </>
            );
        case 4:
            return (
                <>
                    <path d="M4 34 42 13 81 34 42 51ZM4 27 42 6 81 27 42 44Z" />
                    <path d="M17 27 42 13 68 27 42 41Z" fill="var(--card)" />
                </>
            );
        default:
            return (
                <>
                    <path d="M3 49 22 23l13 17L56 13l26 31M3 44l19-14 14 16 21-25 25 29M3 37l13-15 6 1m-8 31 21-14m7-9 9-13 5-5" />
                    <circle cx="34" cy="15" r="5" />
                </>
            );
    }
}

function Display({ pattern }: { pattern: number }) {
    return (
        <>
            <rect width="85" height="58" />
            <rect x="3" y="3" width="79" height="51" fill="currentColor" />
            <g fill="none" stroke="var(--card)">
                <Wallpaper pattern={pattern} />
            </g>
        </>
    );
}

function Laptop({ pattern }: { pattern: number }) {
    return (
        <>
            <g transform="matrix(1 -.45 0 1 54 104)">
                <g className="moving-part laptop-lid">
                    <path d="M0 0h-3v-58h88v2H0Z" fill="currentColor" />
                    <g transform="translate(0 -58)">
                        <Display pattern={pattern} />
                    </g>
                </g>
            </g>
            <path d="m54 104 85-38 58 29v4l-85 38-58-29Z" />
            <path d="m54 104 58 29 85-38m-85 38v4m-45-25 10 5" />
            <g transform="matrix(1 -.45 1 .5 54 104)">
                {[6, 12, 18, 24, 30].map((y) => (
                    <path key={y} d={`M7 ${y}h72`} strokeWidth="4" strokeDasharray="5 1" />
                ))}
                <rect x="28" y="37" width="29" height="16" />
            </g>
        </>
    );
}

function GraphicsCard() {
    return (
        <g transform="translate(56 35)">
            <path d="M0 0 16-8 143 46 127 54Z" />
            <path d="M127 54 143 46v48l-16 8Z" fill="currentColor" />
            <path d="M131 58l8-4m-8 8 8-4m-8 8 8-4m-8 8 8-4m-8 8 8-4m-8 8 8-4" stroke="var(--card)" />
            <g transform="matrix(1 .425 0 1 0 0)">
                <path d="M-9-5h9v63h-3V0h-6ZM7 47v8h20v-8m4 0v8h46v-8" fill="currentColor" />
                <rect width="127" height="48" />
                <path d="M3 4h8l5 5m90 0 5-5h12m-120 40h9l5-5m90 0 5 5h11M58 5h8v38h-8" />
                {[34, 90].map((x) => (
                    <g key={x} transform={`translate(${x} 24)`}>
                        <circle r="22" />
                        <g className="moving-part fan-blades">
                            {Array.from({ length: 10 }, (_, i) => (
                                <path
                                    key={i}
                                    transform={`rotate(${36 * i})`}
                                    d="M-1-6Q-9-14-7-19L2-20Q-3-14 1-6Z"
                                    fill="currentColor"
                                />
                            ))}
                        </g>
                        <circle r="6" />
                        <circle r="3" fill="currentColor" />
                    </g>
                ))}
                <path d="M116 11v26m4-26v26" strokeDasharray="2 2" />
            </g>
        </g>
    );
}

function Refrigerator() {
    return (
        <g transform="translate(77 27)">
            <path d="M0 0 35-17 88 6 53 23Z" />
            <path d="M0 0v92l53 23V23Z" />
            <path d="M0 0v92l53 23V23Z" fill="currentColor" fillOpacity=".12" />
            <path d="M47 21v91M6 86l12 5m-12-8 12 5m-12-8 12 5" />
            <g transform="matrix(1 -.48 0 1 53 23)">
                <rect width="35" height="92" />
                <path d="M4 64h27v24H4Z" fill="currentColor" opacity=".25" />
                <g className="moving-part freezer-drawer">
                    <rect y="62" width="35" height="30" />
                    <path d="M4 7h22v2H4Z" transform="translate(0 62)" fill="currentColor" />
                </g>
                <path d="M0 61h35v4H0ZM4 20h2v26H4ZM15 12h13v19H15Z" fill="currentColor" />
                <path d="M18 16h7m-7 3h4m-4 9h7" stroke="var(--card)" />
            </g>
        </g>
    );
}

function Television({ pattern }: { pattern: number }) {
    return (
        <g transform="matrix(1 -.35 0 1 56 60)">
            <path d="M19 80 8 94H0l9-14m97 0 9 14h8l-11-14" fill="currentColor" />
            <path d="M0 0l-5-4v84l5 4h124l-5-4Z" fill="currentColor" />
            <g transform="scale(1.46 1.42)">
                <Display pattern={pattern} />
                <path
                    className="moving-part screen-glint"
                    d="M5 53 26 4h9L14 53Z"
                    fill="var(--card)"
                    stroke="none"
                    opacity=".24"
                />
            </g>
        </g>
    );
}

function Cpu({ pattern }: { pattern: number }) {
    return (
        <g transform="translate(120 95)">
            <g transform="matrix(1 .5 -1 .5 0 0)">
                <rect x="-40" y="-40" width="80" height="80" strokeWidth="11" strokeDasharray="2 3" />
                <rect x="-37" y="-37" width="74" height="74" />
                <rect x="-29" y="-29" width="58" height="58" strokeWidth="6" strokeDasharray="2 2" />
            </g>
            <g className="moving-part cpu-die">
                <path d="M-42-9 0-30 42-9v7L0 19-42-2Z" />
                <path d="M-42-9 0-30 42-9 0 12Z" fill="currentColor" />
                <path d="M-21-19 21 2M-21 2 21-19M-10 7 32-14" stroke="var(--card)" />
            </g>
            <g className="moving-part cpu-cover">
                <path d="M-68-25 0-59 68-25v7L0 16-68-18Z" />
                <path d="M-68-25 0-59 68-25 0 9Z" />
                <g transform="matrix(1 .5 -1 .5 0 -25)">
                    <rect x="-30" y="-30" width="60" height="60" fill="currentColor" />
                    <path
                        d="M-24 -24h48M-24 24h48"
                        stroke="var(--card)"
                        strokeWidth="4"
                        strokeDasharray={`${pattern + 1} 3`}
                    />
                    <g transform="translate(-15 -20)" stroke="none" color="var(--card)">
                        <Monogram />
                    </g>
                </g>
            </g>
        </g>
    );
}

function Drawing({ slug, pattern }: { slug: string; pattern: number }) {
    switch (slug) {
        case 'smartphones':
            return <Phone pattern={pattern} />;
        case 'laptops':
            return <Laptop pattern={pattern} />;
        case 'hardware':
        case 'gpus':
            return <GraphicsCard />;
        case 'home-appliances':
        case 'refrigerators':
            return <Refrigerator />;
        case 'smart-tvs':
            return <Television pattern={pattern} />;
        case 'cpus':
            return <Cpu pattern={pattern} />;
        default:
            return (
                <g transform="translate(84 26) scale(2.4)" stroke="none">
                    <Monogram />
                </g>
            );
    }
}

function DraftingGrid() {
    const grid = useId();
    return (
        <>
            <defs>
                <pattern id={grid} width="20" height="10" patternUnits="userSpaceOnUse">
                    <path d="M0 0 20 10M0 10 20 0" stroke="currentColor" strokeWidth=".6" />
                </pattern>
            </defs>
            <path d="M12 100 120 46 228 100 120 154Z" fill={`url(#${grid})`} opacity=".19" />
            <path
                d="M23 39h10m-5-5v10M207 39h10m-5-5v10M23 119h10m-5-5v10M207 119h10m-5-5v10"
                stroke="currentColor"
                opacity=".6"
            />
        </>
    );
}

export function CategoryDrawing({ slug }: { slug: string }) {
    return (
        <svg viewBox="0 0 240 154" aria-hidden="true" className="h-36 w-full text-primary dark:text-[#ff764e]">
            <DraftingGrid />
            <motion.g
                fill="var(--card)"
                stroke="currentColor"
                strokeWidth="1.25"
                initial={{ y: 8 }}
                whileInView={{ y: 0 }}
                transition={{ duration: 0.45, ease: EASE_MECHANICAL }}
            >
                <g className="motion-safe:transition-transform motion-safe:duration-300 motion-safe:group-hover:-translate-y-2 motion-safe:group-focus-visible:-translate-y-2">
                    <Drawing slug={slug} pattern={0} />
                </g>
            </motion.g>
        </svg>
    );
}

const inks = [
    'text-[#306a65] dark:text-[#6ad2c1]',
    'text-[#75528a] dark:text-[#d2a3f4]',
    'text-[#3659a4] dark:text-[#94b4ff]',
    'text-[#966123] dark:text-[#f9be72]',
    'text-primary dark:text-[#ff764e]',
];

function drawingSeed(value: string) {
    let seed = 0;
    for (const char of value) seed = (31 * seed + char.charCodeAt(0)) >>> 0;
    return seed;
}

function measurement(slug: string, specs: Record<string, unknown>) {
    switch (slug) {
        case 'laptops':
        case 'smartphones':
            return { value: specs.display_size_in, suffix: '″' };
        case 'smart-tvs':
            return { value: specs.screen_size_in, suffix: '″' };
        case 'cpus':
            return { value: specs.cores, suffix: 'C' };
        case 'gpus':
            return { value: specs.vram_gb, suffix: ' GB' };
        case 'refrigerators':
            return { value: specs.net_capacity_l, suffix: ' L' };
        default:
            return { value: null, suffix: '' };
    }
}

interface ProductDrawingProps {
    slug: string;
    name: string;
    brandName?: string;
    specs?: Record<string, unknown>;
}

export function ProductDrawing({ slug, name, brandName, specs = {} }: ProductDrawingProps) {
    const seed = drawingSeed(name);
    const ink = inks[drawingSeed(brandName || name) % inks.length];
    const { value, suffix } = measurement(slug, specs);
    const size = typeof value === 'number' && Number.isFinite(value) && value > 0 ? value : null;
    const typicalSize = { laptops: 15, smartphones: 6.5, 'smart-tvs': 55, refrigerators: 450 }[slug];
    const scale = size && typicalSize ? Math.min(1.08, Math.max(0.85, size / typicalSize)) : 1;
    const mirrored = ['laptops', 'smart-tvs', 'gpus', 'refrigerators'].includes(slug) && (seed & 64) !== 0;

    return (
        <svg viewBox="0 0 240 180" aria-hidden="true" className={`product-drawing h-full w-full ${ink}`}>
            <g transform="translate(0 12)">
                <DraftingGrid />
                <g
                    transform={`translate(120 77) scale(${mirrored ? -scale : scale} ${scale}) translate(-120 -77)`}
                    fill="var(--card)"
                    stroke="currentColor"
                    strokeWidth="1.35"
                >
                    <Drawing slug={slug} pattern={seed % 5} />
                </g>
            </g>
            {size !== null && (
                <g className="drawing-measurement" transform="translate(12 164)">
                    <path d="M0 -11h28" stroke="currentColor" strokeWidth="4" strokeDasharray="1 3" />
                    <text fontSize="10" direction="ltr" fill="currentColor" className="font-mono">
                        {size}
                        {suffix}
                    </text>
                </g>
            )}
        </svg>
    );
}

import { motion } from 'motion/react';
import { useId } from 'react';
import { Monogram } from '@/components/layout/Brand';
import { EASE_MECHANICAL } from '@/components/motion/motion-section';

function Phone() {
    return (
        <g transform="translate(92 33)">
            <path d="M0 0 49-23 56-20 7 3Z" />
            <path d="M0 0 7 3v105l-7-4Z" fill="currentColor" />
            <path d="M3 19v10m0 3v10" stroke="var(--card)" />
            <g transform="matrix(1 -.47 0 1 7 3)">
                <rect width="49" height="105" />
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
                <g transform="translate(21 52) scale(.26)" stroke="none">
                    <Monogram />
                </g>
                <path d="M18 96h14m-10 3h6" />
            </g>
        </g>
    );
}

function Laptop() {
    return (
        <>
            <path d="m46 45 85-38 3 1-85 38 5 58-3-1Z" fill="currentColor" />
            <g transform="matrix(1 -.45 .09 1 49 46)">
                <rect width="85" height="58" />
                <rect x="3" y="3" width="79" height="51" fill="currentColor" />
                <path
                    d="M3 49 22 23l13 17L56 13l26 31M3 44l19-14 14 16 21-25 25 29M3 37l13-15 6 1m-8 31 21-14m7-9 9-13 5-5"
                    fill="none"
                    stroke="var(--card)"
                />
                <circle cx="34" cy="15" r="5" stroke="var(--card)" fill="none" />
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
                        {Array.from({ length: 10 }, (_, i) => (
                            <path
                                key={i}
                                transform={`rotate(${36 * i})`}
                                d="M-1-6Q-9-14-7-19L2-20Q-3-14 1-6Z"
                                fill="currentColor"
                            />
                        ))}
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
                <path d="M0 61h35v4H0ZM4 20h2v26H4ZM4 69h22v2H4ZM15 12h13v19H15Z" fill="currentColor" />
                <path d="M18 16h7m-7 3h4m-4 9h7" stroke="var(--card)" />
            </g>
        </g>
    );
}

function Drawing({ slug }: { slug: string }) {
    switch (slug) {
        case 'smartphones':
            return <Phone />;
        case 'laptops':
            return <Laptop />;
        case 'hardware':
            return <GraphicsCard />;
        case 'home-appliances':
            return <Refrigerator />;
        default:
            return (
                <g transform="translate(84 26) scale(2.4)" stroke="none">
                    <Monogram />
                </g>
            );
    }
}

export function CategoryDrawing({ slug }: { slug: string }) {
    const grid = useId();
    return (
        <svg viewBox="0 0 240 154" aria-hidden="true" className="h-36 w-full text-primary dark:text-[#ff764e]">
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
            <motion.g
                fill="var(--card)"
                stroke="currentColor"
                strokeWidth="1.25"
                initial={{ y: 8 }}
                whileInView={{ y: 0 }}
                transition={{ duration: 0.45, ease: EASE_MECHANICAL }}
            >
                <g className="motion-safe:transition-transform motion-safe:duration-300 motion-safe:group-hover:-translate-y-2 motion-safe:group-focus-visible:-translate-y-2">
                    <Drawing slug={slug} />
                </g>
            </motion.g>
        </svg>
    );
}

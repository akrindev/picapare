import { PauseIcon, PlayIcon } from 'lucide-react';
import { useInView } from 'motion/react';
import { useRef, useState } from 'react';
import { Monogram } from '@/components/layout/Brand';
import { Button } from '@/components/ui/button';
import { getMessages } from '@/lib/i18n';
import type { Locale } from '@/types/picapare';

const traces = [
    'M110 44 194 2v-44l86-43v-46l62-31',
    'M125 51 211 8v-44l81-40v-30l74-37',
    'M144 58 227 17v-29l140-70',
    'M150 69 241 24V5l69-35',
    'M166 77 272 24l72 36',
    'M157 102 254 54l110 55',
    'M136 110 192 82l70 35 56-28',
    'M117 118 174 90l144 72',
    'M94 132 170 170l42-21 88 44',
    'M72 143 165 190v32l56 28',
    'M54 152 142 196v32',
    'M36 161 104 195v42',
];

function Circuit() {
    return (
        <g fill="none" stroke="currentColor" strokeWidth="1">
            {traces.map((d, index) => (
                <g key={d}>
                    <path d={d} opacity=".28" />
                    {index % 2 === 0 && (
                        <path
                            d={d}
                            pathLength="100"
                            className="signal"
                            strokeWidth="1.75"
                            strokeDasharray="8 102"
                            style={{ animationDelay: `-${index * 0.32}s` }}
                        />
                    )}
                </g>
            ))}
            <path d="M54 152V-69M181 77V-112M113 121V-83" strokeDasharray="4 5" opacity=".65" />
            <path d="M181-112h81M181-112v-43l64-32" opacity=".5" />
            {[
                [310, -30],
                [318, 89],
                [300, 193],
                [142, 228],
                [262, -112],
                [245, -187],
            ].map(([cx, cy]) => (
                <circle key={cx} cx={cx} cy={cy} r="3.5" fill="var(--card)" />
            ))}
            <path d="M204 -143h12m-6-6v12M262 154h12m-6-6v12M301 -174h12m-6-6v12" />
        </g>
    );
}

function Socket() {
    return (
        <g transform="translate(0 86)" stroke="currentColor" fill="var(--card)">
            <path d="M-185 27 0 120 185 27 0-65Z" fill="url(#chip-hatch)" opacity=".5" stroke="none" />
            <g transform="matrix(1 .5 -1 .5 0 0)" strokeWidth="1.3">
                <path d="M-93-93H93V93H-93Z" fill="none" strokeWidth="12" strokeDasharray="3 5" />
            </g>
            <path d="M-182 0v12L0 103l182-91V0Z" />
            <path d="M-182 0v12L0 103V91Z" fill="url(#chip-hatch)" />
            <path d="M0-91 182 0 0 91 -182 0Z" strokeWidth="1.6" />
            <g transform="matrix(1 .5 -1 .5 0 0)">
                <rect x="-83" y="-83" width="166" height="166" fill="url(#chip-contacts)" />
                <rect x="-57" y="-57" width="114" height="114" />
                <rect x="-50" y="-50" width="100" height="100" fill="url(#chip-hatch)" />
            </g>
        </g>
    );
}

function Chip() {
    return (
        <g stroke="currentColor" fill="var(--card)" strokeWidth="1.3">
            <path d="M-172 0v10L0 96l172-86V0Z" />
            <path d="M-172 0v10L0 96l172-86V0Z" fill="url(#chip-hatch)" />
            <path d="M0-86 172 0 0 86 -172 0Z" />
            <g transform="matrix(1 .5 -1 .5 0 0)">
                {[0, 90, 180, 270].map((angle) => (
                    <g key={angle} transform={`rotate(${angle})`}>
                        <path d="M-78 50v28H78V50M-74 60h12v12h-12ZM-43 68h84M-30 72h55" fill="none" />
                        <path d="M-58 45v16H58V45Z" fill="url(#chip-pads)" stroke="none" />
                        <path d="M67 61h8v8h-8z" fill="currentColor" />
                    </g>
                ))}
            </g>
            <path d="M-90 -10 0-55 90-10V0L0 45 -90 0Z" fill="currentColor" />
            <g transform="matrix(1 .5 -1 .5 0 -10)" stroke="var(--card)" fill="currentColor">
                <rect x="-45" y="-45" width="90" height="90" />
                <path d="M-42-42h84v84h-84ZM-42-5H42M-7-42V42M21-42v37M-7 21h49M-42 9h35" />
                <path d="M-40-40h30v32h-30ZM-5 23h44v17H-5Z" strokeWidth="2" strokeDasharray="2 3" />
            </g>
        </g>
    );
}

function Cover() {
    return (
        <g stroke="currentColor" fill="var(--card)" strokeWidth="1.4">
            <path d="M-160 0v16L0 96l160-80V0Z" />
            <path d="M-160 0v16L0 96V80Z" fill="url(#chip-hatch)" />
            <path d="M0 80v16M12 81l54-27m7-3 5-2.5M136 19l12-6" />
            <path d="M0-80 160 0 0 80 -160 0Z" />
            <path d="M-146 0 0-73 146 0 0 73Z" fill="currentColor" />
            <g transform="matrix(1 .5 -1 .5 0 0)" stroke="white" fill="none">
                <path d="M-62-48v-14h14M62 48v14H48M-62 48v14h14M62-48v-14H48" />
                <path d="M-52 54h29m-29-4h19" />
                <path d="M-52-54h24m-24 5h14" strokeDasharray="2 2" />
                <g transform="translate(-30 -40) scale(2)" color="white" stroke="none">
                    <Monogram />
                </g>
            </g>
        </g>
    );
}

export function Processor({ locale }: { locale: Locale }) {
    const t = getMessages(locale).home;
    const ref = useRef<HTMLDivElement>(null);
    const visible = useInView(ref);
    const [paused, setPaused] = useState(false);
    return (
        <div
            ref={ref}
            className="processor relative mx-auto w-full max-w-xl lg:max-w-none"
            data-paused={!visible || paused}
        >
            <svg aria-hidden="true" viewBox="-330 -240 660 480" className="w-full text-primary dark:text-[#ff764e]">
                <defs>
                    <radialGradient id="signal-range">
                        <stop offset="72%" stopColor="white" />
                        <stop offset="100%" stopColor="white" stopOpacity="0" />
                    </radialGradient>
                    <mask id="signal-fade" maskUnits="userSpaceOnUse" x="-330" y="-240" width="660" height="480">
                        <rect x="-330" y="-240" width="660" height="480" fill="url(#signal-range)" />
                    </mask>
                    <pattern id="chip-hatch" patternUnits="userSpaceOnUse" width="4" height="4">
                        <path d="M-1 1 1-1M0 4 4 0M3 5 5 3" stroke="currentColor" strokeWidth="1" />
                    </pattern>
                    <pattern id="chip-contacts" patternUnits="userSpaceOnUse" width="8" height="8">
                        <rect x="1" y="1" width="4" height="4" fill="currentColor" />
                    </pattern>
                    <pattern id="chip-pads" patternUnits="userSpaceOnUse" width="6" height="16">
                        <rect x="1" y="1" width="3.5" height="11" fill="currentColor" />
                    </pattern>
                </defs>
                <g mask="url(#signal-fade)">
                    <Circuit />
                    <g transform="scale(-1 1)">
                        <Circuit />
                    </g>
                </g>
                <Socket />
                <g className="processor-chip">
                    <Chip />
                </g>
                <g className="processor-cover">
                    <Cover />
                </g>
            </svg>
            <Button
                type="button"
                variant="outline"
                size="icon-sm"
                className="absolute end-0 bottom-0 bg-card text-muted-foreground motion-reduce:hidden"
                onClick={() => setPaused(!paused)}
                aria-label={paused ? t.playAnimation : t.pauseAnimation}
            >
                {paused ? <PlayIcon /> : <PauseIcon />}
            </Button>
        </div>
    );
}

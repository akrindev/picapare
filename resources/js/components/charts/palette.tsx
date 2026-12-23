import { cn } from '@/lib/utils';

export interface SlotSwatch {
    index: number;
    label: string;
    color: string;
    textColor: string;
    name: string;
}

/**
 * 10-color colorblind-safe palette (Okabe-Ito extended with high-contrast swatches).
 * Slot #1 leads with the Picapare Rust accent (#D94E2A).
 */
export const SLOT_PALETTE: readonly SlotSwatch[] = [
    { index: 0, label: '#1', color: '#D94E2A', textColor: '#FFFFFF', name: 'Rust' },
    { index: 1, label: '#2', color: '#005A8D', textColor: '#FFFFFF', name: 'Cobalt' },
    { index: 2, label: '#3', color: '#007A59', textColor: '#FFFFFF', name: 'Teal' },
    { index: 3, label: '#4', color: '#E69F00', textColor: '#141413', name: 'Amber' },
    { index: 4, label: '#5', color: '#6D28D9', textColor: '#FFFFFF', name: 'Violet' },
    { index: 5, label: '#6', color: '#B04E85', textColor: '#FFFFFF', name: 'Berry' },
    { index: 6, label: '#7', color: '#3B97CE', textColor: '#141413', name: 'Sky' },
    { index: 7, label: '#8', color: '#7C4D2B', textColor: '#FFFFFF', name: 'Bronze' },
    { index: 8, label: '#9', color: '#3730A3', textColor: '#FFFFFF', name: 'Indigo' },
    { index: 9, label: '#10', color: '#4D6B1A', textColor: '#FFFFFF', name: 'Olive' },
] as const;

export function getSlotSwatch(index: number): SlotSwatch {
    const safeIndex = ((index % SLOT_PALETTE.length) + SLOT_PALETTE.length) % SLOT_PALETTE.length;
    return SLOT_PALETTE[safeIndex];
}

export function getSlotColor(index: number): string {
    return getSlotSwatch(index).color;
}

export function getSlotLabel(index: number): string {
    return `#${index + 1}`;
}

export interface SlotBadgeProps {
    index: number;
    size?: 'xs' | 'sm' | 'md';
    active?: boolean;
    className?: string;
}

export function SlotBadge({ index, size = 'sm', active = false, className }: SlotBadgeProps) {
    const swatch = getSlotSwatch(index);
    const label = getSlotLabel(index);

    return (
        <span
            className={cn(
                'inline-flex shrink-0 items-center justify-center rounded-none font-mono leading-none font-semibold tabular-nums select-none',
                size === 'xs' && 'h-4 min-w-5 px-1 text-[9px]',
                size === 'sm' && 'h-5 min-w-6 px-1.5 text-[10px]',
                size === 'md' && 'h-6 min-w-7 px-2 text-[11px]',
                active && 'ring-1 ring-foreground ring-offset-1 ring-offset-background',
                className,
            )}
            style={{
                backgroundColor: swatch.color,
                color: swatch.textColor,
            }}
        >
            {label}
        </span>
    );
}

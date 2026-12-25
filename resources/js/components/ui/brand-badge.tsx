import { useState } from 'react';
import { cn } from '@/lib/utils';

export interface BrandBadgeProps {
    name: string;
    logoUrl?: string | null;
    size?: 'xs' | 'sm' | 'md';
    showLabel?: boolean;
    inverted?: boolean;
    className?: string;
}

const textSizeClasses: Record<NonNullable<BrandBadgeProps['size']>, string> = {
    xs: 'text-[9px] tracking-wider',
    sm: 'text-[10px] tracking-wider',
    md: 'text-[10px] tracking-[0.14em]',
};

export function BrandBadge({
    name,
    logoUrl,
    size = 'sm',
    showLabel = false,
    inverted = false,
    className,
}: BrandBadgeProps) {
    const [failedSrc, setFailedSrc] = useState<string | null>(null);
    const showImage = Boolean(logoUrl && failedSrc !== logoUrl);

    if (!showImage) {
        if (showLabel && size === 'xs') {
            return <span className={cn('truncate text-[11px] font-medium', className)}>{name}</span>;
        }
        return (
            <span
                className={cn(
                    'truncate font-mono text-muted-foreground uppercase',
                    textSizeClasses[size],
                    size === 'md' && 'text-foreground',
                    className,
                )}
            >
                {name}
            </span>
        );
    }

    const plateClass = inverted
        ? 'bg-[#FFFFFF] px-1 py-0.5'
        : size === 'md'
          ? 'bg-white px-1.5 py-0.5 dark:bg-[#F7F7F5]'
          : 'dark:bg-[#F7F7F5] dark:px-1 dark:py-0.5';

    const imgSizeClass =
        size === 'xs'
            ? showLabel
                ? 'h-3 max-w-[2.25rem]'
                : 'h-3.5 max-w-[5.25rem]'
            : size === 'sm'
              ? 'h-4 max-w-[6.5rem]'
              : 'h-5 max-w-[7.5rem]';

    return (
        <span
            title={name}
            className={cn(
                'inline-flex max-w-full items-center gap-1.5 rounded-none text-start',
                showLabel ? 'min-w-0' : 'shrink-0',
                className,
            )}
        >
            <span className={cn('inline-flex shrink-0 items-center justify-center rounded-none', plateClass)}>
                <img
                    src={logoUrl ?? undefined}
                    alt={showLabel ? '' : name}
                    loading="lazy"
                    decoding="async"
                    onError={() => setFailedSrc(logoUrl ?? null)}
                    className={cn('w-auto rounded-none object-contain', imgSizeClass)}
                />
            </span>
            {showLabel &&
                (size === 'md' ? (
                    <span className="truncate border-s border-border ps-2 font-mono text-[10px] tracking-[0.14em] text-muted-foreground uppercase">
                        {name}
                    </span>
                ) : (
                    <span className="truncate text-[11px] font-medium">{name}</span>
                ))}
        </span>
    );
}

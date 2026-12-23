import type { ReactNode } from 'react';
import { motion } from 'motion/react';
import { cn } from '@/lib/utils';

export const EASE_MECHANICAL = [0.22, 1, 0.36, 1] as const;

export interface MotionSectionProps {
    children: ReactNode;
    className?: string;
    delay?: number;
    offsetY?: number;
    id?: string;
}

export function MotionSection({ children, className, delay = 0, offsetY = 18, id }: MotionSectionProps) {
    return (
        <motion.section
            id={id}
            className={cn(className)}
            initial={{ opacity: 0, y: offsetY }}
            whileInView={{ opacity: 1, y: 0 }}
            viewport={{ once: false, amount: 'some' }}
            transition={{
                duration: 0.36,
                delay,
                ease: EASE_MECHANICAL,
            }}
        >
            {children}
        </motion.section>
    );
}

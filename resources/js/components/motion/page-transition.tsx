import type { ReactNode } from 'react';
import { AnimatePresence, motion } from 'motion/react';
import { EASE_MECHANICAL } from '@/components/motion/motion-section';
import { cn } from '@/lib/utils';

export interface PageTransitionProps {
    transitionKey: string;
    children: ReactNode;
    className?: string;
}

export function PageTransition({ transitionKey, children, className }: PageTransitionProps) {
    return (
        <AnimatePresence mode="wait" initial={false}>
            <motion.div
                key={transitionKey}
                className={cn(className)}
                initial={{ opacity: 0, y: 8 }}
                animate={{ opacity: 1, y: 0 }}
                exit={{ opacity: 0, y: -6 }}
                transition={{
                    duration: 0.25,
                    ease: EASE_MECHANICAL,
                }}
            >
                {children}
            </motion.div>
        </AnimatePresence>
    );
}

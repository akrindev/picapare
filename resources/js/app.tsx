import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';
import { MotionConfig } from 'motion/react';

void createInertiaApp({
    serverHead: true,
    progress: {
        color: '#D94E2A',
    },
    withApp: (app) => <MotionConfig reducedMotion="user">{app}</MotionConfig>,
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}

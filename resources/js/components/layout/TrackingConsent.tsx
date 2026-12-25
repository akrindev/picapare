import { usePage } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';
import { Button } from '@/components/ui/button';
import { consentKey, monitorPage, rememberChoice, savedChoice } from '@/lib/analytics';
import type { SharedProps } from '@/types/picapare';

export const privacyText = {
    en: {
        manage: 'Privacy settings',
        message:
            'Allow cookies to measure page views and product comparisons? You can change your choice in the footer.',
        ads: 'Meta Pixel also measures advertising performance.',
        accept: 'Allow',
        decline: 'Decline',
    },
    id: {
        manage: 'Pengaturan privasi',
        message:
            'Izinkan cookie untuk mengukur kunjungan halaman dan perbandingan produk? Anda dapat mengubah pilihan di bagian bawah halaman.',
        ads: 'Meta Pixel juga mengukur kinerja iklan.',
        accept: 'Izinkan',
        decline: 'Tolak',
    },
    ja: {
        manage: 'プライバシー設定',
        message:
            'ページ閲覧数と製品の比較回数を測定するために Cookie の使用を許可しますか？設定はページ下部で変更できます。',
        ads: 'Meta Pixel は広告の効果も測定します。',
        accept: '許可する',
        decline: '拒否する',
    },
    ar: {
        manage: 'إعدادات الخصوصية',
        message:
            'هل تسمح باستخدام ملفات تعريف الارتباط لقياس مشاهدات الصفحات ومقارنات المنتجات؟ يمكنك تغيير اختيارك في أسفل الصفحة.',
        ads: 'يقيس Meta Pixel أداء الإعلانات أيضًا.',
        accept: 'السماح',
        decline: 'رفض',
    },
};

export function TrackingConsent({ managing, onClose }: { managing: boolean; onClose: () => void }) {
    const { props, url, component } = usePage<SharedProps>();
    const { locale, tracking } = props;
    const count = component === 'Compare/Show' && Array.isArray(props.items) ? props.items.length : 0;
    const [prompt, setPrompt] = useState(false);
    const panel = useRef<HTMLElement>(null);
    const text = privacyText[locale];

    useEffect(() => {
        if (!tracking) return;
        const sync = () => {
            setPrompt(savedChoice(tracking) === null);
            monitorPage(tracking, url, count);
        };
        const storageChanged = (event: StorageEvent) => {
            if (event.key === consentKey || event.key === null) sync();
        };
        sync();
        window.addEventListener('storage', storageChanged);
        window.addEventListener('pageshow', sync);
        return () => {
            window.removeEventListener('storage', storageChanged);
            window.removeEventListener('pageshow', sync);
        };
    }, [tracking, url, count]);

    useEffect(() => {
        if (managing) {
            panel.current?.focus();
            panel.current?.scrollIntoView({ block: 'center' });
        }
    }, [managing]);

    if ((!tracking?.ga && !tracking?.pixel) || (!prompt && !managing)) return null;
    const choose = (allow: boolean) => {
        rememberChoice(tracking, allow);
        setPrompt(false);
        onClose();
        monitorPage(tracking, url, count);
    };

    return (
        <section ref={panel} tabIndex={-1} aria-label={text.manage} className="border-b border-border bg-card">
            <div className="mx-auto flex max-w-7xl flex-wrap items-center justify-between gap-4 px-4 py-4 sm:px-6">
                <div className="max-w-prose space-y-1 text-sm">
                    <h2 className="font-semibold">
                        {[tracking.ga && 'Google Analytics', tracking.pixel && 'Meta Pixel']
                            .filter(Boolean)
                            .join(' · ')}
                    </h2>
                    <p>
                        {text.message} {tracking.pixel && text.ads}
                    </p>
                </div>
                <div className="flex gap-2">
                    <Button size="lg" variant="outline" onClick={() => choose(false)}>
                        {text.decline}
                    </Button>
                    <Button size="lg" variant="outline" onClick={() => choose(true)}>
                        {text.accept}
                    </Button>
                </div>
            </div>
        </section>
    );
}

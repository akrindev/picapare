export type Tracking = { ga: string | null; pixel: string | null };
export const consentKey = 'picapare.tracking.v1';

type Pixel = {
    (...args: unknown[]): void;
    callMethod?: (...args: unknown[]) => void;
    queue: IArguments[];
    push?: Pixel;
};

declare global {
    interface Window {
        dataLayer?: IArguments[];
        gtag?: (...args: unknown[]) => void;
        fbq?: Pixel;
        _fbq?: Pixel;
    }
}

let active: Tracking | null = null;
let lastPage: string | null = null;
let temporaryChoice: string | undefined;

function scope({ ga, pixel }: Tracking) {
    return `${ga ?? ''}:${pixel ?? ''}`;
}

export function savedChoice(config: Tracking): boolean | null {
    let value = temporaryChoice;
    if (value === undefined) {
        try {
            value = window.localStorage.getItem(consentKey) ?? undefined;
        } catch {
            return null;
        }
    }
    if (value === 'declined') return false;
    return value === scope(config) ? true : null;
}

export function rememberChoice(config: Tracking, allow: boolean) {
    const value = allow ? scope(config) : 'declined';
    try {
        window.localStorage.setItem(consentKey, value);
        temporaryChoice = undefined;
    } catch {
        temporaryChoice = value;
    }
}

function loadScript(src: string) {
    const script = document.createElement('script');
    script.async = true;
    script.src = src;
    document.head.append(script);
}

function start({ ga, pixel }: Tracking) {
    if (ga) {
        window.dataLayer ??= [];
        window.gtag = function () {
            window.dataLayer?.push(arguments);
        };
        window.gtag('js', new Date());
        window.gtag('config', ga, { send_page_view: false });
        loadScript(`https://www.googletagmanager.com/gtag/js?id=${encodeURIComponent(ga)}`);
    }
    if (pixel) {
        const fbq: Pixel = Object.assign(
            function (...args: unknown[]) {
                if (fbq.callMethod) fbq.callMethod(...args);
                else fbq.queue.push(arguments);
            },
            { queue: [] as IArguments[], loaded: true, version: '2.0' },
        );
        fbq.push = fbq;
        window.fbq = window._fbq = fbq;
        fbq('set', 'autoConfig', false, pixel);
        fbq('init', pixel);
        loadScript('https://connect.facebook.net/en_US/fbevents.js');
    }
}

export function monitorPage(config: Tracking, url: string, count: number) {
    const path = url.split(/[?#]/)[0];
    const allowed = (config.ga || config.pixel) && /^\/(en|id|ja|ar)(\/|$)/.test(path) && savedChoice(config);
    if (active && (!allowed || scope(active) !== scope(config))) {
        if (active.ga) Object.assign(window, { [`ga-disable-${active.ga}`]: true });
        if (active.pixel) window.fbq?.('consent', 'revoke');
        active = null;
        lastPage = null;
        // Unload provider scripts and their history listeners when consent or destinations change.
        window.location.reload();
        return;
    }
    if (!allowed || lastPage === url) return;
    if (!active) {
        start(config);
        active = config;
    }
    lastPage = url;
    const page_location = window.location.origin + path;
    if (config.ga) window.gtag?.('event', 'page_view', { page_location });
    if (config.pixel) window.fbq?.('track', 'PageView');
    if (count >= 2) {
        if (config.ga) window.gtag?.('event', 'compare_products', { page_location, product_count: count });
        if (config.pixel) window.fbq?.('trackCustom', 'CompareProducts', { product_count: count });
    }
}

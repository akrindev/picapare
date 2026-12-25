export function Monogram() {
    return (
        <g fill="currentColor" fillRule="evenodd">
            <path className="brand-cap" d="M1 11 22 0l7 3.7-21 11Z" />
            <path className="brand-spine" d="M0 13l7 3.7V40l-7-3.7Z" />
            <path d="M9 16.7 30 5.6V24l-14 7.4v5L9 40Zm7 3.6V24l7-3.7v-3.7Z" />
        </g>
    );
}

export function Brand() {
    return (
        <span className="picapare-brand inline-flex shrink-0 items-center gap-2 text-foreground" dir="ltr">
            <svg viewBox="0 0 30 40" className="h-[1.5em] w-auto overflow-visible text-primary" aria-hidden="true">
                <Monogram />
            </svg>
            <span className="font-sans font-bold tracking-[-0.045em]">Picapare</span>
        </span>
    );
}

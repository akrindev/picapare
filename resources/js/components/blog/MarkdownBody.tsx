import type { Components } from 'react-markdown';
import ReactMarkdown from 'react-markdown';
import remarkGfm from 'remark-gfm';
import { ProductImage } from '@/components/ui/product-image';

export interface MarkdownBodyProps {
    markdown: string;
}

const MARKDOWN_COMPONENTS: Components = {
    h1: ({ children }) => (
        <h2 className="mt-8 mb-3 border-b border-border pb-2 text-2xl font-semibold tracking-tight text-foreground">
            {children}
        </h2>
    ),
    h2: ({ children }) => (
        <h2 className="mt-8 mb-3 border-b border-border pb-2 text-xl font-semibold tracking-tight text-foreground">
            {children}
        </h2>
    ),
    h3: ({ children }) => (
        <h3 className="mt-6 mb-2 text-lg font-semibold tracking-tight text-foreground">{children}</h3>
    ),
    h4: ({ children }) => (
        <h4 className="mt-5 mb-2 font-mono text-xs font-semibold tracking-[0.12em] text-foreground uppercase">
            {children}
        </h4>
    ),
    p: ({ node, children }) => {
        const significantChildren = (node?.children ?? []).filter(
            (child) => !(child.type === 'text' && child.value.trim().length === 0),
        );
        const isStandaloneImage =
            significantChildren.length === 1 &&
            significantChildren[0].type === 'element' &&
            significantChildren[0].tagName === 'img';
        if (isStandaloneImage) {
            return <>{children}</>;
        }
        return <p className="my-4 text-sm leading-relaxed text-foreground/90 sm:text-[15px]">{children}</p>;
    },
    ul: ({ children }) => (
        <ul className="my-4 list-disc space-y-1.5 ps-6 text-sm leading-relaxed text-foreground/90">{children}</ul>
    ),
    ol: ({ children }) => (
        <ol className="my-4 list-decimal space-y-1.5 ps-6 text-sm leading-relaxed text-foreground/90">{children}</ol>
    ),
    li: ({ children }) => <li className="ps-1">{children}</li>,
    blockquote: ({ children }) => (
        <blockquote className="my-5 border-s-2 border-primary bg-muted/50 py-3 ps-4 pe-4 text-sm text-foreground/85">
            {children}
        </blockquote>
    ),
    hr: () => <hr className="my-8 border-t border-border" />,
    a: ({ href, children }) => {
        const isExternal = typeof href === 'string' && /^https?:\/\//i.test(href);
        return (
            <a
                href={href}
                target={isExternal ? '_blank' : undefined}
                rel={isExternal ? 'noopener noreferrer' : undefined}
                className="font-medium text-primary underline underline-offset-4 transition-colors hover:text-foreground"
            >
                {children}
            </a>
        );
    },
    code: ({ className, children }) => {
        const isBlock = typeof className === 'string' && className.includes('language-');
        if (isBlock) {
            return <code className="font-mono text-xs leading-relaxed text-foreground">{children}</code>;
        }
        return (
            <code className="border border-border bg-muted px-1 py-0.5 font-mono text-[12px] text-foreground">
                {children}
            </code>
        );
    },
    pre: ({ children }) => (
        <pre className="my-5 overflow-x-auto border border-border bg-muted p-4 font-mono text-xs leading-relaxed text-foreground">
            {children}
        </pre>
    ),
    table: ({ children }) => (
        <div className="my-6 w-full overflow-x-auto border border-border bg-card">
            <table className="w-full border-collapse text-xs">{children}</table>
        </div>
    ),
    thead: ({ children }) => <thead className="border-b border-border bg-muted/70">{children}</thead>,
    tr: ({ children }) => <tr className="border-b border-border last:border-b-0">{children}</tr>,
    th: ({ children }) => (
        <th className="px-3 py-2 text-start font-mono text-[10px] font-semibold tracking-wider text-muted-foreground uppercase">
            {children}
        </th>
    ),
    td: ({ children }) => <td className="px-3 py-2 text-start text-xs text-foreground/90">{children}</td>,
    img: ({ src, alt }) => (
        <figure className="my-6 border border-border bg-muted p-2">
            <ProductImage
                src={typeof src === 'string' ? src : null}
                alt={alt ?? ''}
                categorySlug="article"
                className="aspect-[16/9] w-full"
            />
            {alt && <figcaption className="mt-2 font-mono text-[10px] text-muted-foreground">{alt}</figcaption>}
        </figure>
    ),
};

export function MarkdownBody({ markdown }: MarkdownBodyProps) {
    return (
        <article className="text-start">
            <ReactMarkdown remarkPlugins={[remarkGfm]} skipHtml components={MARKDOWN_COMPONENTS}>
                {markdown}
            </ReactMarkdown>
        </article>
    );
}

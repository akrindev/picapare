import { Head, Link, usePage } from '@inertiajs/react';
import { ArrowLeftIcon } from 'lucide-react';
import { MarkdownBody } from '@/components/blog/MarkdownBody';
import { RelatedCards } from '@/components/blog/RelatedCards';
import { MotionSection } from '@/components/motion/motion-section';
import { Badge } from '@/components/ui/badge';
import { ProductImage } from '@/components/ui/product-image';
import { PublicLayout } from '@/layouts/PublicLayout';
import { editorialCoverCategory } from '@/lib/blog';
import { getMessages, localePath } from '@/lib/i18n';
import type { BlogShowPageProps } from '@/types/picapare';

function formatShortDate(raw: string | null): string {
    if (!raw) return '';
    return raw.trim().slice(0, 10);
}

export default function BlogShow({ post, relatedCategory, relatedProducts, relatedComparison }: BlogShowPageProps) {
    const { locale, currency, exchangeRates } = usePage<BlogShowPageProps>().props;
    const t = getMessages(locale);

    return (
        <PublicLayout activeCategorySlug={relatedCategory?.slug}>
            <Head title={`${post.title} — PICAPARE`} />

            <section className="border-b border-border bg-card">
                <div className="mx-auto max-w-4xl px-4 py-10 sm:px-6">
                    <nav
                        aria-label="Breadcrumb"
                        className="mb-5 flex flex-wrap items-center gap-2 font-mono text-[11px] text-muted-foreground"
                    >
                        <Link href={localePath(locale)} className="hover:text-primary">
                            {t.category.homeBreadcrumb}
                        </Link>
                        <span>/</span>
                        <Link href={localePath(locale, 'blog')} className="hover:text-primary">
                            {t.common.blog}
                        </Link>
                        <span>/</span>
                        <Link
                            href={localePath(locale, `blog/category/${post.category.slug}`)}
                            className="hover:text-primary"
                        >
                            {post.category.name}
                        </Link>
                    </nav>

                    <div className="flex flex-col gap-4 text-start">
                        <div className="flex flex-wrap items-center gap-2">
                            <Link href={localePath(locale, `blog/category/${post.category.slug}`)}>
                                <Badge
                                    variant="default"
                                    className="rounded-none font-mono text-[10px] tracking-widest uppercase"
                                >
                                    {post.category.name}
                                </Badge>
                            </Link>
                            <span className="font-mono text-[11px] text-muted-foreground tabular-nums">
                                {post.readingTimeMin} {t.common.minRead}
                            </span>
                        </div>

                        <h1 className="text-3xl font-semibold tracking-tight text-foreground sm:text-4xl lg:text-5xl">
                            {post.title}
                        </h1>

                        {post.excerpt && (
                            <p className="text-base leading-relaxed text-muted-foreground">{post.excerpt}</p>
                        )}

                        <div className="flex flex-wrap items-center gap-x-6 gap-y-2 border-t border-border pt-4 font-mono text-[11px] text-muted-foreground">
                            <span>
                                <span className="text-foreground/70 uppercase">{t.blog.authorLabel}:</span>{' '}
                                <span className="text-foreground">{post.author.name}</span>
                            </span>
                            {post.publishedAt && (
                                <span className="tabular-nums">
                                    <span className="text-foreground/70 uppercase">{t.blog.publishedLabel}:</span>{' '}
                                    <span className="text-foreground">{formatShortDate(post.publishedAt)}</span>
                                </span>
                            )}
                            <span className="tabular-nums">
                                <span className="text-foreground/70 uppercase">{t.blog.readingTimeLabel}:</span>{' '}
                                <span className="text-foreground">
                                    {post.readingTimeMin} {t.common.minRead}
                                </span>
                            </span>
                        </div>

                        {post.tags.length > 0 && (
                            <div className="flex flex-wrap gap-1.5 pt-1">
                                {post.tags.map((tag) => (
                                    <Link key={tag.id} href={localePath(locale, `blog/tag/${tag.slug}`)}>
                                        <Badge
                                            variant="outline"
                                            className="rounded-none font-mono text-[10px] hover:border-primary hover:text-primary"
                                        >
                                            #{tag.name}
                                        </Badge>
                                    </Link>
                                ))}
                            </div>
                        )}
                    </div>
                </div>
            </section>

            <MotionSection className="mx-auto max-w-4xl px-4 py-8 sm:px-6">
                <ProductImage
                    src={post.coverImageUrl}
                    alt={post.title}
                    categorySlug={relatedCategory?.slug ?? editorialCoverCategory(post.tags)}
                    priority
                    className="aspect-[16/9] w-full border border-border"
                />
            </MotionSection>

            <MotionSection className="mx-auto max-w-4xl px-4 pb-10 sm:px-6">
                <MarkdownBody markdown={post.bodyMarkdown} />
            </MotionSection>

            <MotionSection className="mx-auto max-w-7xl px-4 py-6 sm:px-6">
                <RelatedCards
                    locale={locale}
                    currency={currency}
                    exchangeRates={exchangeRates}
                    relatedCategory={relatedCategory}
                    relatedProducts={relatedProducts}
                    relatedComparison={relatedComparison}
                />
            </MotionSection>

            <div className="mx-auto max-w-7xl px-4 pt-2 pb-10 text-start sm:px-6">
                <Link
                    href={localePath(locale, 'blog')}
                    className="inline-flex items-center gap-2 border border-border bg-card px-4 py-2 font-mono text-xs font-medium text-foreground uppercase transition-colors hover:border-primary hover:text-primary"
                >
                    <ArrowLeftIcon className="size-3.5 rtl:rotate-180" />
                    <span>{t.blog.backToBlog}</span>
                </Link>
            </div>
        </PublicLayout>
    );
}

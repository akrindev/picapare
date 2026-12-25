import { Head, Link, usePage } from '@inertiajs/react';
import { ChevronLeftIcon, ChevronRightIcon, XIcon } from 'lucide-react';
import { MotionSection } from '@/components/motion/motion-section';
import { Badge } from '@/components/ui/badge';
import { ProductImage } from '@/components/ui/product-image';
import { PublicLayout } from '@/layouts/PublicLayout';
import { editorialCoverCategory } from '@/lib/blog';
import { getMessages, localePath } from '@/lib/i18n';
import { cn } from '@/lib/utils';
import type { BlogIndexPageProps } from '@/types/picapare';

function formatShortDate(raw: string | null): string {
    if (!raw) return '';
    return raw.trim().slice(0, 10);
}

export default function BlogIndex({ posts, blogCategories, blogTags, activeCategory, activeTag }: BlogIndexPageProps) {
    const { locale } = usePage<BlogIndexPageProps>().props;
    const t = getMessages(locale);

    const hasActiveFilter = activeCategory !== null || activeTag !== null;

    return (
        <PublicLayout>
            <Head
                title={
                    activeCategory
                        ? `${activeCategory.name} — ${t.blog.title} — PICAPARE`
                        : activeTag
                          ? `#${activeTag.name} — ${t.blog.title} — PICAPARE`
                          : `${t.blog.title} — PICAPARE`
                }
            />

            <section className="border-b border-border bg-card">
                <div className="mx-auto max-w-7xl px-4 py-10 sm:px-6">
                    <nav
                        aria-label="Breadcrumb"
                        className="mb-4 flex flex-wrap items-center gap-2 font-mono text-[11px] text-muted-foreground"
                    >
                        <Link href={localePath(locale)} className="hover:text-primary">
                            {t.category.homeBreadcrumb}
                        </Link>
                        <span>/</span>
                        {hasActiveFilter ? (
                            <>
                                <Link href={localePath(locale, 'blog')} className="hover:text-primary">
                                    {t.common.blog}
                                </Link>
                                <span>/</span>
                                <span className="text-foreground">
                                    {activeCategory ? activeCategory.name : `#${activeTag?.name}`}
                                </span>
                            </>
                        ) : (
                            <span className="text-foreground">{t.common.blog}</span>
                        )}
                    </nav>

                    <div className="flex flex-col gap-3 text-start">
                        <div className="inline-flex w-fit items-center gap-2 border border-border bg-background px-2.5 py-1 font-mono text-[10px] font-medium tracking-[0.16em] text-primary uppercase">
                            <span className="size-1.5 bg-primary" aria-hidden="true" />
                            <span>{t.blog.eyebrow}</span>
                        </div>

                        <h1 className="text-3xl font-semibold tracking-tight text-foreground sm:text-4xl">
                            {activeCategory ? activeCategory.name : activeTag ? `#${activeTag.name}` : t.blog.title}
                        </h1>

                        <p className="max-w-2xl text-sm leading-relaxed text-muted-foreground">
                            {activeCategory?.description || t.blog.subtitle}
                        </p>
                    </div>
                </div>
            </section>

            <section className="border-b border-border bg-background">
                <div className="mx-auto flex max-w-7xl flex-col gap-4 px-4 py-4 sm:px-6">
                    {blogCategories.length > 0 && (
                        <div className="flex flex-wrap items-center gap-1.5">
                            <span className="me-1 font-mono text-[10px] tracking-widest text-muted-foreground uppercase">
                                {t.blog.categoriesLabel}:
                            </span>
                            <Link
                                href={localePath(locale, 'blog')}
                                className={cn(
                                    'border px-2.5 py-1 font-mono text-[10px] font-medium uppercase transition-colors',
                                    !hasActiveFilter
                                        ? 'border-primary bg-primary text-primary-foreground'
                                        : 'border-border bg-card text-foreground hover:border-foreground',
                                )}
                            >
                                {t.blog.allCategories}
                            </Link>
                            {blogCategories.map((cat) => {
                                const isActive = activeCategory?.slug === cat.slug;
                                return (
                                    <Link
                                        key={cat.id}
                                        href={localePath(locale, `blog/category/${cat.slug}`)}
                                        className={cn(
                                            'border px-2.5 py-1 font-mono text-[10px] font-medium uppercase transition-colors',
                                            isActive
                                                ? 'border-primary bg-primary text-primary-foreground'
                                                : 'border-border bg-card text-foreground hover:border-foreground',
                                        )}
                                    >
                                        {cat.name}
                                    </Link>
                                );
                            })}
                        </div>
                    )}

                    {blogTags.length > 0 && (
                        <div className="flex flex-wrap items-center gap-1.5">
                            <span className="me-1 font-mono text-[10px] tracking-widest text-muted-foreground uppercase">
                                {t.blog.tagsLabel}:
                            </span>
                            {blogTags.map((tag) => {
                                const isActive = activeTag?.slug === tag.slug;
                                return (
                                    <Link
                                        key={tag.id}
                                        href={localePath(locale, `blog/tag/${tag.slug}`)}
                                        className={cn(
                                            'border px-2 py-0.5 font-mono text-[10px] transition-colors',
                                            isActive
                                                ? 'border-primary bg-primary text-primary-foreground'
                                                : 'border-border bg-card text-muted-foreground hover:border-foreground hover:text-foreground',
                                        )}
                                    >
                                        #{tag.name}
                                    </Link>
                                );
                            })}

                            {hasActiveFilter && (
                                <Link
                                    href={localePath(locale, 'blog')}
                                    className="ms-1 inline-flex items-center gap-1 font-mono text-[10px] text-primary hover:underline"
                                >
                                    <XIcon className="size-3" />
                                    <span>{t.blog.clearFilter}</span>
                                </Link>
                            )}
                        </div>
                    )}
                </div>
            </section>

            <MotionSection className="mx-auto max-w-7xl px-4 py-10 sm:px-6">
                <div className="mb-4 flex items-center justify-between font-mono text-[11px] text-muted-foreground tabular-nums">
                    <span>
                        {posts.total} {t.common.results}
                    </span>
                    {activeCategory && (
                        <span className="uppercase">
                            {t.blog.activeCategoryPrefix}: {activeCategory.name}
                        </span>
                    )}
                    {activeTag && (
                        <span className="uppercase">
                            {t.blog.activeTagPrefix}: #{activeTag.name}
                        </span>
                    )}
                </div>

                {posts.data.length === 0 ? (
                    <div className="flex flex-col items-center justify-center gap-3 border border-border bg-card px-6 py-16 text-center">
                        <h2 className="text-base font-semibold text-foreground">{t.blog.emptyTitle}</h2>
                        <p className="max-w-md text-xs text-muted-foreground">{t.blog.emptyDescription}</p>
                        {hasActiveFilter && (
                            <Link
                                href={localePath(locale, 'blog')}
                                className="inline-flex h-8 items-center border border-border bg-background px-3 font-mono text-xs uppercase hover:border-primary hover:text-primary"
                            >
                                {t.blog.clearFilter}
                            </Link>
                        )}
                    </div>
                ) : (
                    <div className="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3">
                        {posts.data.map((post) => (
                            <article
                                key={post.id}
                                className="group flex flex-col border border-border bg-card text-start transition-colors hover:border-primary"
                            >
                                <Link
                                    href={localePath(locale, `blog/${post.slug}`)}
                                    className="block border-b border-border"
                                >
                                    <ProductImage
                                        src={post.coverImageUrl}
                                        alt={post.title}
                                        categorySlug={editorialCoverCategory(post.tags)}
                                        className="aspect-[16/9] w-full"
                                    />
                                </Link>

                                <div className="flex flex-1 flex-col gap-2.5 p-4">
                                    <div className="flex items-center justify-between gap-2 font-mono text-[10px] uppercase">
                                        <Link
                                            href={localePath(locale, `blog/category/${post.category.slug}`)}
                                            className="truncate text-primary hover:underline"
                                        >
                                            {post.category.name}
                                        </Link>
                                        <span className="shrink-0 text-muted-foreground tabular-nums">
                                            {post.readingTimeMin} {t.common.minRead}
                                        </span>
                                    </div>

                                    <Link
                                        href={localePath(locale, `blog/${post.slug}`)}
                                        className="line-clamp-2 text-base font-semibold text-foreground transition-colors group-hover:text-primary"
                                    >
                                        {post.title}
                                    </Link>

                                    <p className="line-clamp-3 text-xs leading-relaxed text-muted-foreground">
                                        {post.excerpt}
                                    </p>

                                    {post.tags.length > 0 && (
                                        <div className="flex flex-wrap gap-1 pt-1">
                                            {post.tags.slice(0, 3).map((tag) => (
                                                <Link key={tag.id} href={localePath(locale, `blog/tag/${tag.slug}`)}>
                                                    <Badge
                                                        variant="outline"
                                                        className="rounded-none font-mono text-[9px] hover:border-primary hover:text-primary"
                                                    >
                                                        #{tag.name}
                                                    </Badge>
                                                </Link>
                                            ))}
                                        </div>
                                    )}

                                    <div className="mt-auto flex items-center justify-between border-t border-border pt-2.5 font-mono text-[10px] text-muted-foreground">
                                        <span className="truncate">{post.author.name}</span>
                                        <span className="shrink-0 tabular-nums">
                                            {formatShortDate(post.publishedAt)}
                                        </span>
                                    </div>
                                </div>
                            </article>
                        ))}
                    </div>
                )}

                {posts.last_page > 1 && posts.links.length > 0 && (
                    <nav
                        aria-label="Pagination"
                        className="flex flex-wrap items-center justify-center gap-1 pt-8 font-mono text-xs"
                    >
                        {posts.links.map((link, index) => {
                            const isPrev = index === 0 || link.label.includes('Previous');
                            const isNext = index === posts.links.length - 1 || link.label.includes('Next');
                            const content = isPrev ? (
                                <span className="inline-flex items-center gap-1">
                                    <ChevronLeftIcon className="size-3.5 rtl:rotate-180" />
                                    <span>{t.common.previous}</span>
                                </span>
                            ) : isNext ? (
                                <span className="inline-flex items-center gap-1">
                                    <span>{t.common.next}</span>
                                    <ChevronRightIcon className="size-3.5 rtl:rotate-180" />
                                </span>
                            ) : (
                                <span>{link.label}</span>
                            );

                            if (!link.url) {
                                return (
                                    <span
                                        key={`${link.label}-${index}`}
                                        className="inline-flex h-8 items-center border border-border bg-muted/40 px-2.5 text-muted-foreground/60"
                                    >
                                        {content}
                                    </span>
                                );
                            }

                            return (
                                <Link
                                    key={`${link.label}-${index}`}
                                    href={link.url}
                                    aria-current={link.active ? 'page' : undefined}
                                    className={cn(
                                        'inline-flex h-8 items-center border px-2.5 tabular-nums transition-colors',
                                        link.active
                                            ? 'border-primary bg-primary text-primary-foreground'
                                            : 'border-border bg-card text-foreground hover:border-foreground',
                                    )}
                                >
                                    {content}
                                </Link>
                            );
                        })}
                    </nav>
                )}
            </MotionSection>
        </PublicLayout>
    );
}

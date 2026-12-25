import type { BlogTag } from '@/types/picapare';

const HARDWARE_CATEGORY_SLUGS = new Set(['smartphones', 'laptops', 'cpus', 'gpus', 'smart-tvs', 'refrigerators']);

export function editorialCoverCategory(tags: BlogTag[], fallback = 'article'): string {
    for (const tag of tags) {
        if (HARDWARE_CATEGORY_SLUGS.has(tag.slug)) {
            return tag.slug;
        }
    }
    return fallback;
}

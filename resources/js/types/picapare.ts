export type Locale = 'id' | 'en' | 'ja' | 'ar';
export type Direction = 'ltr' | 'rtl';
export type Currency = 'IDR' | 'EUR' | 'USD' | 'JPY' | 'SAR' | 'AED';

export type LocalizedText = Partial<Record<Locale, string | null>>;

export type SpecDataType = 'number' | 'integer' | 'boolean' | 'string' | 'enum' | 'multi_enum';
export type SpecPolarity = 'higher_better' | 'lower_better' | 'enum_rank' | 'boolean_yes' | 'info_only';
export type ReviewPlatform = 'youtube' | 'tiktok' | 'instagram' | 'article' | 'other';

export interface CategoryNode {
    id: number;
    parentId: number | null;
    slug: string;
    name: string;
    tagline: string;
    isComparable: boolean;
    sortOrder: number;
    children: CategoryNode[];
}

export interface CategoryRef {
    id: number;
    slug: string;
    name: string;
    tagline: string;
    isComparable: boolean;
}

export interface SubCategory {
    id: number;
    slug: string;
    name: string;
    tagline: string;
    isComparable: boolean;
    productCount: number;
}

export interface CategoryLandingConfig {
    heroAccent?: string;
    heroEyebrow?: string;
    highlights?: string[];
    defaultFilters?: Record<string, string>;
    featuredComparisonSlugs?: string[];
}

export interface ScoringPreset {
    slug: string;
    label: string;
    weights: Record<string, number>;
}

export interface CategoryDetail {
    id: number;
    slug: string;
    name: string;
    tagline: string;
    isComparable: boolean;
    landingConfig: CategoryLandingConfig;
    scoringPresets: ScoringPreset[];
}

export interface Brand {
    id: number;
    slug: string;
    name: string;
    logoUrl: string | null;
}

export interface ResolvedPrice {
    amountMinor: number;
    currency: Currency;
    formatted: string;
    isRegionalOverride: boolean;
}

export interface ProductImageItem {
    id: number;
    variantId: number | null;
    url: string | null;
    altText: string;
    isPrimary: boolean;
    sortOrder: number;
}

export interface VariantSummary {
    id: number;
    slug: string;
    label: string;
    sku: string | null;
    isDefault: boolean;
    basePriceUsdCents: number;
    price: ResolvedPrice;
    computedScores: Record<string, unknown>;
    overallScore: number | null;
}

export interface VariantDetail extends VariantSummary {
    gtin: string | null;
    specOverrides: Record<string, unknown>;
    effectiveSpecs: Record<string, unknown>;
}

export interface ProductSummary {
    id: number;
    slug: string;
    name: string;
    modelCode: string;
    summary: string;
    releaseDate: string | null;
    brand: Brand;
    category: CategoryRef;
    defaultVariant: VariantSummary | null;
    primaryImage: ProductImageItem | null;
    previewSpecs: Record<string, number>;
    overallScore: number | null;
    dataCompleteness: number;
}

export interface ComparisonItemPreview {
    productId: number;
    slug: string;
    name: string;
    brandName: string;
    brandLogoUrl: string | null;
    variantSlug: string | null;
    variantLabel: string | null;
    primaryImage: ProductImageItem | null;
    previewSpecs: Record<string, number>;
    price: ResolvedPrice | null;
    overallScore: number | null;
}

export interface ComparisonSummary {
    id: number;
    shortSlug: string;
    title: string;
    isFeatured: boolean;
    viewsCount: number;
    category: CategoryRef;
    items: ComparisonItemPreview[];
}

export interface SpecDefinitionRow {
    id: number;
    key: string;
    label: string;
    tooltip: string;
    dataType: SpecDataType;
    unit: string | null;
    polarity: SpecPolarity;
    enumRankMap: Record<string, number>;
    scoringWeight: number;
    normConfig: Record<string, unknown>;
    isKeySpec: boolean;
    isChartable: boolean;
    isFilterable: boolean;
    value: unknown;
    provenance: string | null;
    isOverridden: boolean;
}

export interface SpecGroupRow {
    id: number;
    slug: string;
    name: string;
    scoreWeight: number;
    sortOrder: number;
    definitions: SpecDefinitionRow[];
}

export interface FilterDefinition {
    id: number;
    key: string;
    label: string;
    tooltip: string;
    dataType: SpecDataType;
    unit: string | null;
    options: string[];
    minValue: number | null;
    maxValue: number | null;
}

export interface ReviewItem {
    id: number;
    platform: ReviewPlatform;
    url: string;
    embedId: string | null;
    title: string;
    creatorName: string | null;
    thumbnailUrl: string | null;
    locale: string | null;
    verdictSummary: string;
}

export interface BenchmarkItem {
    id: number;
    variantId: number | null;
    suite: string;
    metric: string;
    score: number;
    unit: string | null;
    source: string;
    testedAt: string | null;
}

export interface BlogCategory {
    id: number;
    slug: string;
    name: string;
    description: string;
}

export interface BlogTag {
    id: number;
    slug: string;
    name: string;
}

export interface BlogAuthor {
    id: number;
    name: string;
}

export interface BlogPostSummary {
    id: number;
    slug: string;
    title: string;
    excerpt: string;
    coverImageUrl: string | null;
    publishedAt: string | null;
    readingTimeMin: number;
    category: BlogCategory;
    author: BlogAuthor;
    tags: BlogTag[];
}

export interface PaginationLink {
    url: string | null;
    label: string;
    page?: number | null;
    active: boolean;
}

export interface Paginated<T> {
    data: T[];
    current_page: number;
    last_page: number;
    per_page: number;
    total: number;
    from?: number | null;
    to?: number | null;
    prev_page_url?: string | null;
    next_page_url?: string | null;
    first_page_url?: string | null;
    last_page_url?: string | null;
    path?: string;
    links: PaginationLink[];
}

export type ExchangeRateMap = Record<string, string>;

export interface SharedProps {
    [key: string]: unknown;
    tracking: import('@/lib/analytics').Tracking | null;
    name: string;
    status: string | null;
    locale: Locale;
    dir: Direction;
    currency: Currency;
    exchangeRates: ExchangeRateMap;
    lastFxSync: string | null;
    categories: CategoryNode[];
}

export interface HomePageProps extends SharedProps {
    featuredComparisons: ComparisonSummary[];
    latestProducts: ProductSummary[];
    latestPosts: BlogPostSummary[];
}

export interface CategoryShowPageProps extends SharedProps {
    category: CategoryDetail;
    parent: CategoryRef | null;
    isHub: boolean;
    subCategories: SubCategory[];
    filterDefinitions: FilterDefinition[];
    brands: Brand[];
    products: Paginated<ProductSummary>;
    activeFilters: Record<string, string>;
    featuredComparisons: ComparisonSummary[];
    relatedPosts: BlogPostSummary[];
}

export interface ComputedScores {
    overall?: number | null;
    groups?: Record<string, number | null>;
    data_completeness?: number;
    available_metrics?: number;
    total_metrics?: number;
}

export interface ProductDetail {
    id: number;
    slug: string;
    name: string;
    modelCode: string;
    gtin: string | null;
    summary: string;
    releaseDate: string | null;
    dataCompleteness: number;
    specProvenance: Record<string, string>;
    overallScore: number | null;
}

export interface ProductShowPageProps extends SharedProps {
    product: ProductDetail;
    brand: Brand;
    category: CategoryRef;
    parentCategory: CategoryRef | null;
    gallery: ProductImageItem[];
    primaryImage: ProductImageItem | null;
    variants: VariantDetail[];
    activeVariant: VariantDetail | null;
    effectiveSpecs: Record<string, unknown>;
    specGroups: SpecGroupRow[];
    reviews: ReviewItem[];
    benchmarks: BenchmarkItem[];
    rivals: ProductSummary[];
    scoringPresets: ScoringPreset[];
    activeScores: ComputedScores;
}

export interface BlogPostDetail extends BlogPostSummary {
    bodyMarkdown: string;
}

export interface BlogIndexPageProps extends SharedProps {
    posts: Paginated<BlogPostSummary>;
    blogCategories: BlogCategory[];
    blogTags: BlogTag[];
    activeCategory: BlogCategory | null;
    activeTag: BlogTag | null;
}

export interface BlogShowPageProps extends SharedProps {
    post: BlogPostDetail;
    relatedCategory: CategoryRef | null;
    relatedProducts: ProductSummary[];
    relatedComparison: ComparisonSummary | null;
}

export interface SearchResponse {
    products: ProductSummary[];
    categories: CategoryRef[];
}

export interface CompareCategory {
    id: number;
    slug: string;
    name: string;
    tagline: string;
    isComparable: boolean;
    scoringPresets: ScoringPreset[];
}

export interface CompareSlot {
    productId: number;
    slug: string;
    name: string;
    modelCode: string;
    brand: Brand;
    primaryImage: ProductImageItem | null;
    gallery: ProductImageItem[];
    variants: VariantDetail[];
    activeVariant: VariantDetail | null;
    effectiveSpecs: Record<string, unknown>;
    specProvenance: Record<string, string>;
    computedScores: ComputedScores;
    overallScore: number | null;
    dataCompleteness: number;
    benchmarks: BenchmarkItem[];
}

export interface CompareShowPageProps extends SharedProps {
    category: CompareCategory;
    specGroups: SpecGroupRow[];
    scoringPresets: ScoringPreset[];
    items: CompareSlot[];
    needsSlotTwo: boolean;
    capped: boolean;
    maxItems: number;
    itemsHash: string | null;
    shortSlug: string | null;
    viewsCount: number | null;
}

export interface CompareTrayItem {
    productSlug: string;
    productId?: number;
    name: string;
    brandName: string;
    brandLogoUrl?: string | null;
    categorySlug: string;
    variantSlug?: string | null;
    variantLabel?: string | null;
    imageUrl?: string | null;
    overallScore?: number | null;
    priceAmountMinor?: number | null;
    priceCurrency?: Currency | null;
    basePriceUsdCents?: number | null;
}

export type CompareTrayMap = Record<string, CompareTrayItem[]>;

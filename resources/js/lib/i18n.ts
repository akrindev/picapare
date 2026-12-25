import type { Currency, Direction, Locale, LocalizedText } from '@/types/picapare';

export const SUPPORTED_LOCALES: readonly Locale[] = ['id', 'en', 'ja', 'ar'] as const;
export const SUPPORTED_CURRENCIES: readonly Currency[] = ['IDR', 'EUR', 'USD', 'JPY', 'SAR', 'AED'] as const;

export interface LocaleMeta {
    code: Locale;
    shortLabel: string;
    nativeLabel: string;
    dir: Direction;
    intl: string;
}

export const LOCALE_META: Record<Locale, LocaleMeta> = {
    id: { code: 'id', shortLabel: 'ID', nativeLabel: 'Bahasa Indonesia', dir: 'ltr', intl: 'id-ID' },
    en: { code: 'en', shortLabel: 'EN', nativeLabel: 'English', dir: 'ltr', intl: 'en-US' },
    ja: { code: 'ja', shortLabel: 'JA', nativeLabel: '日本語', dir: 'ltr', intl: 'ja-JP' },
    ar: { code: 'ar', shortLabel: 'AR', nativeLabel: 'العربية', dir: 'rtl', intl: 'ar-u-nu-latn' },
};

export interface CurrencyMeta {
    code: Currency;
    symbol: string;
    decimals: 0 | 2;
    label: string;
}

export const CURRENCY_META: Record<Currency, CurrencyMeta> = {
    IDR: { code: 'IDR', symbol: 'Rp', decimals: 0, label: 'Indonesian Rupiah' },
    EUR: { code: 'EUR', symbol: '€', decimals: 2, label: 'Euro' },
    USD: { code: 'USD', symbol: '$', decimals: 2, label: 'US Dollar' },
    JPY: { code: 'JPY', symbol: '¥', decimals: 0, label: 'Japanese Yen' },
    SAR: { code: 'SAR', symbol: 'SAR', decimals: 2, label: 'Saudi Riyal' },
    AED: { code: 'AED', symbol: 'AED', decimals: 2, label: 'UAE Dirham' },
};

export function resolveLocalized(text: LocalizedText | string | null | undefined, locale: Locale): string {
    if (!text) return '';
    if (typeof text === 'string') return text;

    const order: Locale[] = [locale, 'en', 'id', 'ja', 'ar'];
    for (const candidate of order) {
        const value = text[candidate];
        if (typeof value === 'string' && value.trim().length > 0) {
            return value;
        }
    }
    return '';
}

export function localePath(locale: Locale, path = ''): string {
    const clean = path.replace(/^\/+/, '');
    return clean ? `/${locale}/${clean}` : `/${locale}`;
}

export interface Messages {
    common: {
        brandTagline: string;
        compare: string;
        blog: string;
        admin: string;
        search: string;
        searchPlaceholder: string;
        searchShortcut: string;
        language: string;
        currency: string;
        toggleTheme: string;
        menu: string;
        close: string;
        previous: string;
        next: string;
        clear: string;
        apply: string;
        reset: string;
        score: string;
        completeness: string;
        variants: string;
        regionalPrice: string;
        addToCompare: string;
        inCompare: string;
        compareFull: string;
        viewSpecs: string;
        openComparison: string;
        minRead: string;
        noPrice: string;
        results: string;
        categories: string;
        products: string;
        yes: string;
        no: string;
        any: string;
        min: string;
        max: string;
    };
    searchModal: {
        title: string;
        description: string;
        emptyPrompt: string;
        noResults: string;
        searching: string;
        categoriesHeading: string;
        productsHeading: string;
    };
    compareDock: {
        trayLabel: string;
        compareNow: string;
        clearTray: string;
        removeItem: string;
        moveEarlier: string;
        moveLater: string;
        addMoreHint: string;
        otherTrays: string;
        openTray: string;
        collapseTray: string;
        maxReached: string;
    };
    footer: {
        readoutLocale: string;
        readoutCurrency: string;
        readoutFxSync: string;
        fxUnavailable: string;
        colCategories: string;
        colNavigation: string;
        colSystem: string;
        home: string;
        editorial: string;
        adminConsole: string;
        blueprintNote: string;
        rights: string;
    };
    home: {
        eyebrow: string;
        heroTitleStart: string;
        heroTitleAccent: string;
        heroTitleEnd: string;
        heroSubtitle: string;
        primaryCta: string;
        secondaryCta: string;
        pauseAnimation: string;
        playAnimation: string;
        metricCategories: string;
        metricLocales: string;
        metricCurrencies: string;
        metricMaxSlots: string;
        categoriesEyebrow: string;
        categoriesTitle: string;
        hubBadge: string;
        leafBadge: string;
        subCategoriesCount: string;
        featuredEyebrow: string;
        featuredTitle: string;
        featuredEmpty: string;
        latestProductsEyebrow: string;
        latestProductsTitle: string;
        latestProductsEmpty: string;
        latestPostsEyebrow: string;
        latestPostsTitle: string;
        latestPostsEmpty: string;
        readAllPosts: string;
    };
    category: {
        homeBreadcrumb: string;
        hubEyebrow: string;
        leafEyebrow: string;
        subCategoriesTitle: string;
        subCategoriesEmpty: string;
        productsCount: string;
        filtersTitle: string;
        openFilters: string;
        activeFilters: string;
        searchInCategory: string;
        brandsLabel: string;
        filterBrandsPlaceholder: string;
        filterOptionsPlaceholder: string;
        showAll: string;
        showFewer: string;
        sortLabel: string;
        sortOptions: {
            newest: string;
            score_desc: string;
            price_asc: string;
            price_desc: string;
            completeness_desc: string;
            name_asc: string;
        };
        emptyTitle: string;
        emptyDescription: string;
        featuredTitle: string;
        guidesTitle: string;
        openMatrix: string;
        noPresets: string;
        scoringPresetsLabel: string;
    };
    product: {
        eyebrow: string;
        modelCode: string;
        gtin: string;
        sku: string;
        released: string;
        activeVariant: string;
        selectVariant: string;
        defaultBadge: string;
        overridesCount: string;
        regionalPriceNote: string;
        convertedPriceNote: string;
        compareDirect: string;
        galleryCount: string;
        imagePrev: string;
        imageNext: string;
        variantImageBadge: string;
        scoresTitle: string;
        scoresSubtitle: string;
        presetBalanced: string;
        presetValue: string;
        valueFormulaNote: string;
        valueReference: string;
        metricsAvailable: string;
        overallScore: string;
        groupScores: string;
        noScores: string;
        weightLabel: string;
        specsTitle: string;
        specsSubtitle: string;
        specColName: string;
        specColValue: string;
        specColProvenance: string;
        overrideBadge: string;
        provenanceLabels: {
            official: string;
            lab_tested: string;
            benchmark: string;
            estimated: string;
        };
        reviewsTitle: string;
        reviewsSubtitle: string;
        reviewsEmpty: string;
        playVideo: string;
        openExternal: string;
        platformLabels: {
            youtube: string;
            tiktok: string;
            instagram: string;
            article: string;
            other: string;
        };
        verdictLabel: string;
        benchmarksTitle: string;
        benchmarksEmpty: string;
        benchColSuite: string;
        benchColMetric: string;
        benchColScore: string;
        benchColSource: string;
        benchColDate: string;
        rivalsTitle: string;
        rivalsSubtitle: string;
        rivalsEmpty: string;
        compareWithRival: string;
        openCategory: string;
    };
    compare: {
        eyebrow: string;
        title: string;
        subtitle: string;
        slotsCount: string;
        sharedBadge: string;
        viewsLabel: string;
        cappedNotice: string;
        emptyTitle: string;
        emptyDescription: string;
        browseCategory: string;
        needsSlotTwoTitle: string;
        needsSlotTwoDescription: string;
        addProduct: string;
        addModalTitle: string;
        addModalDescription: string;
        presetLabel: string;
        diffOnly: string;
        autoWinner: string;
        deltaMode: string;
        searchSpecPlaceholder: string;
        expandAll: string;
        collapseAll: string;
        shareLink: string;
        sharing: string;
        copied: string;
        shareReady: string;
        shareError: string;
        baselineBadge: string;
        pinBaseline: string;
        unpinBaseline: string;
        winnerBadge: string;
        valueBadge: string;
        moveStart: string;
        moveEnd: string;
        removeSlot: string;
        variantLabel: string;
        priceRow: string;
        scoreRow: string;
        completenessRow: string;
        quickJump: string;
        scrollHint: string;
        keySpecsHeading: string;
        noMatchingSpecs: string;
        chartsEyebrow: string;
        chartsTitle: string;
        barChartTitle: string;
        barMetricOverall: string;
        radarTitle: string;
        heatmapTitle: string;
        viewRadar: string;
        viewHeatmap: string;
        spotlightRadar: string;
        spotlightHint: string;
        autoHeatmapNote: string;
        radarTooFewAxes: string;
        scatterTitle: string;
        axisX: string;
        axisY: string;
        axisPrice: string;
        axisScore: string;
        valueZone: string;
        scatterTooFewPoints: string;
        mobileTwoUp: string;
        mobileRanking: string;
        slotALabel: string;
        slotBLabel: string;
        lockSlotA: string;
        unlockSlotA: string;
        sameAsBaseline: string;
        baselineRef: string;
        legendSelectHint: string;
    };
    blog: {
        eyebrow: string;
        title: string;
        subtitle: string;
        allCategories: string;
        categoriesLabel: string;
        tagsLabel: string;
        clearFilter: string;
        activeCategoryPrefix: string;
        activeTagPrefix: string;
        emptyTitle: string;
        emptyDescription: string;
        backToBlog: string;
        publishedLabel: string;
        authorLabel: string;
        readingTimeLabel: string;
        relatedTitle: string;
        relatedCategoryLabel: string;
        relatedProductsTitle: string;
        relatedComparisonTitle: string;
        openComparison: string;
        browseCategory: string;
    };
}

const MESSAGES: Record<Locale, Messages> = {
    en: {
        common: {
            brandTagline: 'Specification & Comparison Index',
            compare: 'Compare',
            blog: 'Guides',
            admin: 'Admin',
            search: 'Search',
            searchPlaceholder: 'Search products, model codes, or categories...',
            searchShortcut: '⌘K',
            language: 'Language',
            currency: 'Currency',
            toggleTheme: 'Toggle color theme',
            menu: 'Menu',
            close: 'Close',
            previous: 'Prev',
            next: 'Next',
            clear: 'Clear',
            apply: 'Apply',
            reset: 'Reset all',
            score: 'Score',
            completeness: 'Data',
            variants: 'Variants',
            regionalPrice: 'REGIONAL',
            addToCompare: '+ Compare',
            inCompare: 'Added',
            compareFull: 'Tray full (10/10)',
            viewSpecs: 'Specs',
            openComparison: 'Open matrix',
            minRead: 'min read',
            noPrice: 'TBD',
            results: 'results',
            categories: 'Categories',
            products: 'Products',
            yes: 'Yes',
            no: 'No',
            any: 'Any',
            min: 'Min',
            max: 'Max',
        },
        searchModal: {
            title: 'Index Search',
            description: 'Jump directly to a comparable product or category leaf.',
            emptyPrompt: 'Type a product name, model code, or category slug.',
            noResults: 'No matching products or categories found.',
            searching: 'Querying index...',
            categoriesHeading: 'Categories',
            productsHeading: 'Products',
        },
        compareDock: {
            trayLabel: 'Compare Tray',
            compareNow: 'Compare',
            clearTray: 'Clear',
            removeItem: 'Remove',
            moveEarlier: 'Move earlier',
            moveLater: 'Move later',
            addMoreHint: 'Select 1 more item to run a matrix.',
            otherTrays: 'Other trays',
            openTray: 'Expand',
            collapseTray: 'Collapse',
            maxReached: 'Maximum 10 items per category.',
        },
        footer: {
            readoutLocale: 'LOCALE',
            readoutCurrency: 'FX BASE',
            readoutFxSync: 'FX SYNC',
            fxUnavailable: 'LOCAL CACHE',
            colCategories: 'Index Categories',
            colNavigation: 'Navigation',
            colSystem: 'System',
            home: 'Overview',
            editorial: 'Editorial Guides',
            adminConsole: 'Admin Console',
            blueprintNote: 'Multi-variant hardware & appliance spec ledger. Zero marketing bias.',
            rights: 'PICAPARE INDEX',
        },
        home: {
            eyebrow: 'INDEX // MULTI-CATEGORY HARDWARE & APPLIANCES',
            heroTitleStart: 'Compare specs with ',
            heroTitleAccent: 'precision',
            heroTitleEnd: ', never guesswork.',
            heroSubtitle:
                'Normalized 0–100 scoring, variant-level pricing across 6 currencies, and side-by-side matrices supporting up to 10 products.',
            primaryCta: 'Browse Categories',
            secondaryCta: 'Search Index',
            pauseAnimation: 'Pause animation',
            playAnimation: 'Play animation',
            metricCategories: 'Product categories',
            metricLocales: 'Languages',
            metricCurrencies: 'Currencies',
            metricMaxSlots: 'Comparison slots',
            categoriesEyebrow: '01 // TAXONOMY',
            categoriesTitle: 'Explore Category Index',
            hubBadge: 'HUB',
            leafBadge: 'COMPARE',
            subCategoriesCount: 'sub-categories',
            featuredEyebrow: '02 // CURATED MATRICES',
            featuredTitle: 'Featured Comparisons',
            featuredEmpty: 'No featured comparisons published yet.',
            latestProductsEyebrow: '03 // CATALOG FEED',
            latestProductsTitle: 'Recently Indexed Products',
            latestProductsEmpty: 'No published products indexed yet.',
            latestPostsEyebrow: '04 // METHODOLOGY & GUIDES',
            latestPostsTitle: 'Latest Editorial Notes',
            latestPostsEmpty: 'No editorial guides published yet.',
            readAllPosts: 'All guides',
        },
        category: {
            homeBreadcrumb: 'Index',
            hubEyebrow: 'CATEGORY HUB',
            leafEyebrow: 'COMPARABLE LEAF',
            subCategoriesTitle: 'Sub-Categories',
            subCategoriesEmpty: 'No child categories configured.',
            productsCount: 'items',
            filtersTitle: 'Specification Filters',
            openFilters: 'Filters',
            activeFilters: 'Active',
            searchInCategory: 'Filter by name or model code...',
            brandsLabel: 'Brand',
            filterBrandsPlaceholder: 'Filter brands...',
            filterOptionsPlaceholder: 'Filter options...',
            showAll: 'Show all',
            showFewer: 'Show fewer',
            sortLabel: 'Sort by',
            sortOptions: {
                newest: 'Newest indexed',
                score_desc: 'Highest score',
                price_asc: 'Price: Low to high',
                price_desc: 'Price: High to low',
                completeness_desc: 'Data completeness',
                name_asc: 'Name (A–Z)',
            },
            emptyTitle: 'No products match current filters',
            emptyDescription: 'Clear one or more specification facets or broaden your search query.',
            featuredTitle: 'Featured Comparisons',
            guidesTitle: 'Related Guides',
            openMatrix: 'Open matrix',
            noPresets: 'Balanced default weights',
            scoringPresetsLabel: 'Presets',
        },
        product: {
            eyebrow: 'PRODUCT SPECIFICATION SHEET',
            modelCode: 'MODEL',
            gtin: 'GTIN',
            sku: 'SKU',
            released: 'RELEASE',
            activeVariant: 'ACTIVE CONFIGURATION',
            selectVariant: 'Select Variant',
            defaultBadge: 'DEFAULT',
            overridesCount: 'overrides',
            regionalPriceNote: 'Regional price override',
            convertedPriceNote: 'Estimated from USD FX rate',
            compareDirect: 'Compare Direct',
            galleryCount: 'frames',
            imagePrev: 'Previous image',
            imageNext: 'Next image',
            variantImageBadge: 'VAR',
            scoresTitle: 'Score Breakdown',
            scoresSubtitle: 'Client-side preset weighting. Missing metrics are renormalized, never zeroed.',
            presetBalanced: 'Balanced',
            presetValue: 'Value',
            valueFormulaNote: 'Balanced score adjusted by log ratio of active currency price vs category median.',
            valueReference: 'Price vs median',
            metricsAvailable: 'metrics available',
            overallScore: 'Composite Score',
            groupScores: 'Dimension Sub-Scores',
            noScores: 'Normalized scores are not computed yet for this product.',
            weightLabel: 'w',
            specsTitle: 'Technical Specifications',
            specsSubtitle: 'Effective values merged with the active variant overrides.',
            specColName: 'Specification',
            specColValue: 'Value',
            specColProvenance: 'Source',
            overrideBadge: 'VAR',
            provenanceLabels: {
                official: 'Official manufacturer specification or regulatory registry.',
                lab_tested: 'Independent laboratory measurement.',
                benchmark: 'Standardized synthetic or real-world benchmark result.',
                estimated: 'Estimated or derived specification pending verification.',
            },
            reviewsTitle: 'External Reviews & Video Tests',
            reviewsSubtitle: 'Click-to-embed facades load zero third-party scripts until activated.',
            reviewsEmpty: 'No external reviews linked for this product yet.',
            playVideo: 'Load & Play Video',
            openExternal: 'Open Review',
            platformLabels: {
                youtube: 'YouTube',
                tiktok: 'TikTok',
                instagram: 'Instagram',
                article: 'Article',
                other: 'External',
            },
            verdictLabel: 'Verdict',
            benchmarksTitle: 'Recorded Benchmarks',
            benchmarksEmpty: 'No benchmark runs recorded for this configuration.',
            benchColSuite: 'Suite',
            benchColMetric: 'Metric',
            benchColScore: 'Score',
            benchColSource: 'Source',
            benchColDate: 'Tested',
            rivalsTitle: 'Nearest Rivals',
            rivalsSubtitle: 'Closest products in this category by score and price.',
            rivalsEmpty: 'No peer products available in this category yet.',
            compareWithRival: 'Compare vs',
            openCategory: 'View Category',
        },
        compare: {
            eyebrow: 'COMPARE MATRIX // SIDE-BY-SIDE',
            title: 'Compare',
            subtitle: 'Up to 10 products side-by-side with live preset weighting, adaptive charts, and delta analysis.',
            slotsCount: 'slots',
            sharedBadge: 'SHARED',
            viewsLabel: 'views',
            cappedNotice: 'Showing the first 10 products. Additional items were trimmed.',
            emptyTitle: 'Start a comparison matrix',
            emptyDescription: 'Select 2 to 10 products in this category to inspect specs, scores, and pricing.',
            browseCategory: 'Browse Category',
            needsSlotTwoTitle: 'Add one more product',
            needsSlotTwoDescription: 'Pick at least one rival in this category to unlock charts and delta scoring.',
            addProduct: 'Add Product',
            addModalTitle: 'Add Product to Matrix',
            addModalDescription: 'Search comparable products in this category to add to the comparison.',
            presetLabel: 'Use Case',
            diffOnly: 'Diff Only',
            autoWinner: 'Auto-Winner',
            deltaMode: 'Delta Mode',
            searchSpecPlaceholder: 'Filter specs...',
            expandAll: 'Expand All',
            collapseAll: 'Collapse All',
            shareLink: 'Share Link',
            sharing: 'Saving...',
            copied: 'Copied',
            shareReady: 'Link ready',
            shareError: 'Share failed',
            baselineBadge: 'BASE',
            pinBaseline: 'Pin Baseline',
            unpinBaseline: 'Pinned',
            winnerBadge: 'BEST',
            valueBadge: 'VALUE',
            moveStart: 'Move earlier',
            moveEnd: 'Move later',
            removeSlot: 'Remove item',
            variantLabel: 'Variant',
            priceRow: 'Active Price',
            scoreRow: 'Composite Score',
            completenessRow: 'Data Completeness',
            quickJump: 'Jump',
            scrollHint: 'Scroll horizontally to view all slots',
            keySpecsHeading: 'Summary',
            noMatchingSpecs: 'No specifications match your current filters.',
            chartsEyebrow: '01 // VISUAL ANALYSIS',
            chartsTitle: 'Adaptive Chart Suite',
            barChartTitle: 'Sorted Score Ranking',
            barMetricOverall: 'Overall',
            radarTitle: 'Dimension Radar',
            heatmapTitle: 'Score Heatmap Matrix',
            viewRadar: 'Radar',
            viewHeatmap: 'Heatmap',
            spotlightRadar: 'Spotlight',
            spotlightHint: 'Keeps baseline and hovered/selected items at 100%, others at 10%.',
            autoHeatmapNote: 'Auto-switched to heatmap for 5–10 items.',
            radarTooFewAxes: 'At least 3 scored groups are required for a radar overlay.',
            scatterTitle: 'Trade-Off Scatter',
            axisX: 'X Axis',
            axisY: 'Y Axis',
            axisPrice: 'Price',
            axisScore: 'Overall Score',
            valueZone: 'VALUE ZONE',
            scatterTooFewPoints: 'At least 2 items need valid values on both axes.',
            mobileTwoUp: '2-Up Focus',
            mobileRanking: 'Ranking Card',
            slotALabel: 'Slot A',
            slotBLabel: 'Slot B',
            lockSlotA: 'Lock Slot A',
            unlockSlotA: 'Slot A Locked',
            sameAsBaseline: 'SAME',
            baselineRef: 'vs baseline',
            legendSelectHint: 'Click or hover an item to spotlight',
        },
        blog: {
            eyebrow: 'EDITORIAL // METHODOLOGY & GUIDES',
            title: 'Guides & Analysis',
            subtitle: 'Deep dives, buying frameworks, and scoring notes linked directly to live catalog data.',
            allCategories: 'All',
            categoriesLabel: 'Category',
            tagsLabel: 'Tags',
            clearFilter: 'Clear filter',
            activeCategoryPrefix: 'Category',
            activeTagPrefix: 'Tag',
            emptyTitle: 'No guides published for this filter',
            emptyDescription: 'Clear the selected category or tag filter to browse all articles.',
            backToBlog: 'Back to Guides',
            publishedLabel: 'Published',
            authorLabel: 'Author',
            readingTimeLabel: 'Read time',
            relatedTitle: 'Linked Catalog Data',
            relatedCategoryLabel: 'Related Category',
            relatedProductsTitle: 'Referenced Products',
            relatedComparisonTitle: 'Featured Comparison',
            openComparison: 'Open Matrix',
            browseCategory: 'Browse Category',
        },
    },
    id: {
        common: {
            brandTagline: 'Indeks Spesifikasi & Perbandingan',
            compare: 'Bandingkan',
            blog: 'Panduan',
            admin: 'Admin',
            search: 'Cari',
            searchPlaceholder: 'Cari produk, kode model, atau kategori...',
            searchShortcut: '⌘K',
            language: 'Bahasa',
            currency: 'Mata Uang',
            toggleTheme: 'Ubah tema warna',
            menu: 'Menu',
            close: 'Tutup',
            previous: 'Sblm',
            next: 'Lanjut',
            clear: 'Hapus',
            apply: 'Terapkan',
            reset: 'Reset semua',
            score: 'Skor',
            completeness: 'Data',
            variants: 'Varian',
            regionalPrice: 'REGIONAL',
            addToCompare: '+ Banding',
            inCompare: 'Dipilih',
            compareFull: 'Penuh (10/10)',
            viewSpecs: 'Spek',
            openComparison: 'Buka matriks',
            minRead: 'mnt baca',
            noPrice: 'TBD',
            results: 'hasil',
            categories: 'Kategori',
            products: 'Produk',
            yes: 'Ya',
            no: 'Tidak',
            any: 'Semua',
            min: 'Min',
            max: 'Maks',
        },
        searchModal: {
            title: 'Pencarian Indeks',
            description: 'Lompat langsung ke produk atau kategori perbandingan.',
            emptyPrompt: 'Ketik nama produk, kode model, atau slug kategori.',
            noResults: 'Produk atau kategori yang cocok tidak ditemukan.',
            searching: 'Mencari di indeks...',
            categoriesHeading: 'Kategori',
            productsHeading: 'Produk',
        },
        compareDock: {
            trayLabel: 'Baki Banding',
            compareNow: 'Bandingkan',
            clearTray: 'Kosongkan',
            removeItem: 'Hapus',
            moveEarlier: 'Geser awal',
            moveLater: 'Geser akhir',
            addMoreHint: 'Pilih 1 produk lagi untuk membuka matriks.',
            otherTrays: 'Baki lain',
            openTray: 'Buka',
            collapseTray: 'Ringkas',
            maxReached: 'Maksimal 10 item per kategori.',
        },
        footer: {
            readoutLocale: 'BAHASA',
            readoutCurrency: 'MATA UANG',
            readoutFxSync: 'SINKRON FX',
            fxUnavailable: 'CACHE LOKAL',
            colCategories: 'Kategori Indeks',
            colNavigation: 'Navigasi',
            colSystem: 'Sistem',
            home: 'Ringkasan',
            editorial: 'Panduan Editorial',
            adminConsole: 'Konsol Admin',
            blueprintNote: 'Buku besar spesifikasi perangkat keras & rumah tangga multi-varian.',
            rights: 'INDEKS PICAPARE',
        },
        home: {
            eyebrow: 'INDEKS // HARDWARE & PERALATAN RUMAH TANGGA',
            heroTitleStart: 'Bandingkan spesifikasi dengan ',
            heroTitleAccent: 'presisi',
            heroTitleEnd: ', bukan tebakan.',
            heroSubtitle:
                'Skor ternormalisasi 0–100, harga varian dalam 6 mata uang, dan matriks perbandingan hingga 10 produk.',
            primaryCta: 'Jelajahi Kategori',
            secondaryCta: 'Cari Indeks',
            pauseAnimation: 'Jeda animasi',
            playAnimation: 'Putar animasi',
            metricCategories: 'Node Kategori',
            metricLocales: 'Bahasa UI',
            metricCurrencies: 'Mata Uang FX',
            metricMaxSlots: 'Slot Maksimal',
            categoriesEyebrow: '01 // TAKSONOMI',
            categoriesTitle: 'Jelajahi Indeks Kategori',
            hubBadge: 'HUB',
            leafBadge: 'BANDING',
            subCategoriesCount: 'sub-kategori',
            featuredEyebrow: '02 // MATRIKS PILIHAN',
            featuredTitle: 'Perbandingan Unggulan',
            featuredEmpty: 'Belum ada perbandingan unggulan.',
            latestProductsEyebrow: '03 // KATALOG TERBARU',
            latestProductsTitle: 'Produk Baru Diindeks',
            latestProductsEmpty: 'Belum ada produk terpublikasi.',
            latestPostsEyebrow: '04 // METODOLOGI & PANDUAN',
            latestPostsTitle: 'Catatan Editorial Terbaru',
            latestPostsEmpty: 'Belum ada panduan terpublikasi.',
            readAllPosts: 'Semua panduan',
        },
        category: {
            homeBreadcrumb: 'Indeks',
            hubEyebrow: 'HUB KATEGORI',
            leafEyebrow: 'KATEGORI BANDING',
            subCategoriesTitle: 'Sub-Kategori',
            subCategoriesEmpty: 'Belum ada sub-kategori.',
            productsCount: 'item',
            filtersTitle: 'Filter Spesifikasi',
            openFilters: 'Filter',
            activeFilters: 'Aktif',
            searchInCategory: 'Filter nama atau kode model...',
            brandsLabel: 'Merek',
            filterBrandsPlaceholder: 'Cari merek...',
            filterOptionsPlaceholder: 'Cari opsi...',
            showAll: 'Lihat semua',
            showFewer: 'Ringkas',
            sortLabel: 'Urutkan',
            sortOptions: {
                newest: 'Terbaru',
                score_desc: 'Skor tertinggi',
                price_asc: 'Harga: Rendah ke tinggi',
                price_desc: 'Harga: Tinggi ke rendah',
                completeness_desc: 'Kelengkapan data',
                name_asc: 'Nama (A–Z)',
            },
            emptyTitle: 'Tidak ada produk sesuai filter',
            emptyDescription: 'Hapus beberapa filter spesifikasi atau perluas kata kunci pencarian.',
            featuredTitle: 'Perbandingan Unggulan',
            guidesTitle: 'Panduan Terkait',
            openMatrix: 'Buka matriks',
            noPresets: 'Bobot default seimbang',
            scoringPresetsLabel: 'Preset',
        },
        product: {
            eyebrow: 'LEMBAR SPESIFIKASI PRODUK',
            modelCode: 'MODEL',
            gtin: 'GTIN',
            sku: 'SKU',
            released: 'RILIS',
            activeVariant: 'KONFIGURASI AKTIF',
            selectVariant: 'Pilih Varian',
            defaultBadge: 'DEFAULT',
            overridesCount: 'override',
            regionalPriceNote: 'Harga override regional',
            convertedPriceNote: 'Estimasi dari kurs USD',
            compareDirect: 'Bandingkan Langsung',
            galleryCount: 'foto',
            imagePrev: 'Gambar sebelumnya',
            imageNext: 'Gambar berikutnya',
            variantImageBadge: 'VAR',
            scoresTitle: 'Rincian Skor',
            scoresSubtitle: 'Pembobotan preset di klien. Metrik kosong dinormalisasi ulang, bukan diberi nol.',
            presetBalanced: 'Seimbang',
            presetValue: 'Value',
            valueFormulaNote: 'Skor seimbang disesuaikan rasio logaritma harga aktif terhadap median kategori.',
            valueReference: 'Harga vs median',
            metricsAvailable: 'metrik tersedia',
            overallScore: 'Skor Gabungan',
            groupScores: 'Sub-Skor Dimensi',
            noScores: 'Skor ternormalisasi belum dihitung untuk produk ini.',
            weightLabel: 'b',
            specsTitle: 'Spesifikasi Teknis',
            specsSubtitle: 'Nilai efektif hasil penggabungan override varian aktif.',
            specColName: 'Spesifikasi',
            specColValue: 'Nilai',
            specColProvenance: 'Sumber',
            overrideBadge: 'VAR',
            provenanceLabels: {
                official: 'Spesifikasi resmi pabrikan atau registri regulasi.',
                lab_tested: 'Pengukuran laboratorium independen.',
                benchmark: 'Hasil benchmark sintetis atau uji standar.',
                estimated: 'Spesifikasi estimasi yang menunggu verifikasi.',
            },
            reviewsTitle: 'Ulasan Eksternal & Video',
            reviewsSubtitle: 'Facade klik-untuk-putar tidak memuat skrip pihak ketiga sebelum diklik.',
            reviewsEmpty: 'Belum ada tautan ulasan eksternal untuk produk ini.',
            playVideo: 'Muat & Putar Video',
            openExternal: 'Buka Ulasan',
            platformLabels: {
                youtube: 'YouTube',
                tiktok: 'TikTok',
                instagram: 'Instagram',
                article: 'Artikel',
                other: 'Eksternal',
            },
            verdictLabel: 'Ringkasan',
            benchmarksTitle: 'Data Benchmark',
            benchmarksEmpty: 'Belum ada data benchmark untuk konfigurasi ini.',
            benchColSuite: 'Suite',
            benchColMetric: 'Metrik',
            benchColScore: 'Skor',
            benchColSource: 'Sumber',
            benchColDate: 'Tanggal Uji',
            rivalsTitle: 'Pesaing Terdekat',
            rivalsSubtitle: 'Produk terdekat di kategori ini berdasarkan skor dan harga.',
            rivalsEmpty: 'Belum ada produk pembanding di kategori ini.',
            compareWithRival: 'Bandingkan vs',
            openCategory: 'Lihat Kategori',
        },
        compare: {
            eyebrow: 'MATRIKS BANDING // BERDAMPINGAN',
            title: 'Bandingkan',
            subtitle:
                'Hingga 10 produk berdampingan dengan pembobotan preset langsung, grafik adaptif, dan analisis delta.',
            slotsCount: 'slot',
            sharedBadge: 'DIBAGIKAN',
            viewsLabel: 'tayangan',
            cappedNotice: 'Menampilkan 10 produk pertama. Item tambahan dipangkas.',
            emptyTitle: 'Mulai matriks perbandingan',
            emptyDescription: 'Pilih 2 sampai 10 produk di kategori ini untuk meninjau spek, skor, dan harga.',
            browseCategory: 'Lihat Kategori',
            needsSlotTwoTitle: 'Tambahkan 1 produk lagi',
            needsSlotTwoDescription: 'Pilih minimal satu pesaing di kategori ini untuk membuka grafik dan skor delta.',
            addProduct: 'Tambah Produk',
            addModalTitle: 'Tambah Produk ke Matriks',
            addModalDescription: 'Cari produk sebanding di kategori ini untuk ditambahkan ke perbandingan.',
            presetLabel: 'Preset',
            diffOnly: 'Hanya Beda',
            autoWinner: 'Pemenang',
            deltaMode: 'Mode Delta',
            searchSpecPlaceholder: 'Filter spek...',
            expandAll: 'Buka Semua',
            collapseAll: 'Tutup Semua',
            shareLink: 'Bagikan Tautan',
            sharing: 'Menyimpan...',
            copied: 'Tersalin',
            shareReady: 'Tautan siap',
            shareError: 'Gagal',
            baselineBadge: 'ACUAN',
            pinBaseline: 'Jadikan Acuan',
            unpinBaseline: 'Acuan',
            winnerBadge: 'TERBAIK',
            valueBadge: 'VALUE',
            moveStart: 'Geser awal',
            moveEnd: 'Geser akhir',
            removeSlot: 'Hapus item',
            variantLabel: 'Varian',
            priceRow: 'Harga Aktif',
            scoreRow: 'Skor Gabungan',
            completenessRow: 'Kelengkapan Data',
            quickJump: 'Lompat',
            scrollHint: 'Geser horizontal untuk melihat semua slot',
            keySpecsHeading: 'Ringkasan',
            noMatchingSpecs: 'Tidak ada spesifikasi sesuai filter saat ini.',
            chartsEyebrow: '01 // ANALISIS VISUAL',
            chartsTitle: 'Grafik Adaptif',
            barChartTitle: 'Peringkat Skor',
            barMetricOverall: 'Keseluruhan',
            radarTitle: 'Radar Dimensi',
            heatmapTitle: 'Matriks Heatmap Skor',
            viewRadar: 'Radar',
            viewHeatmap: 'Heatmap',
            spotlightRadar: 'Sorot',
            spotlightHint: 'Acuan & item aktif tampil 100%, lainnya 10%.',
            autoHeatmapNote: 'Otomatis beralih ke heatmap untuk 5–10 item.',
            radarTooFewAxes: 'Diperlukan minimal 3 kelompok skor untuk grafik radar.',
            scatterTitle: 'Peta Trade-Off',
            axisX: 'Sumbu X',
            axisY: 'Sumbu Y',
            axisPrice: 'Harga',
            axisScore: 'Skor Total',
            valueZone: 'ZONA VALUE',
            scatterTooFewPoints: 'Minimal 2 produk harus memiliki nilai valid di kedua sumbu.',
            mobileTwoUp: 'Fokus 2',
            mobileRanking: 'Kartu Peringkat',
            slotALabel: 'Slot A',
            slotBLabel: 'Slot B',
            lockSlotA: 'Kunci Slot A',
            unlockSlotA: 'Slot A Dikunci',
            sameAsBaseline: 'SAMA',
            baselineRef: 'vs acuan',
            legendSelectHint: 'Klik atau arahkan ke item untuk menyorot',
        },
        blog: {
            eyebrow: 'EDITORIAL // METODOLOGI & PANDUAN',
            title: 'Panduan & Analisis',
            subtitle: 'Ulasan mendalam, kerangka memilih produk, dan catatan skor yang tertaut ke katalog aktif.',
            allCategories: 'Semua',
            categoriesLabel: 'Kategori',
            tagsLabel: 'Tag',
            clearFilter: 'Hapus filter',
            activeCategoryPrefix: 'Kategori',
            activeTagPrefix: 'Tag',
            emptyTitle: 'Tidak ada panduan untuk filter ini',
            emptyDescription: 'Hapus filter kategori atau tag untuk melihat seluruh artikel.',
            backToBlog: 'Kembali ke Panduan',
            publishedLabel: 'Terbit',
            authorLabel: 'Penulis',
            readingTimeLabel: 'Waktu baca',
            relatedTitle: 'Data Katalog Terkait',
            relatedCategoryLabel: 'Kategori Terkait',
            relatedProductsTitle: 'Produk yang Dibahas',
            relatedComparisonTitle: 'Perbandingan Pilihan',
            openComparison: 'Buka Matriks',
            browseCategory: 'Jelajahi Kategori',
        },
    },
    ja: {
        common: {
            brandTagline: '仕様・比較インデックス',
            compare: '比較',
            blog: 'ガイド',
            admin: '管理',
            search: '検索',
            searchPlaceholder: '製品名・型番・カテゴリを検索...',
            searchShortcut: '⌘K',
            language: '言語',
            currency: '通貨',
            toggleTheme: 'テーマ切替',
            menu: 'メニュー',
            close: '閉じる',
            previous: '前へ',
            next: '次へ',
            clear: '解除',
            apply: '適用',
            reset: 'すべてリセット',
            score: 'スコア',
            completeness: '充実度',
            variants: '構成',
            regionalPrice: '地域価格',
            addToCompare: '+ 比較',
            inCompare: '追加済',
            compareFull: '上限 (10/10)',
            viewSpecs: '仕様',
            openComparison: '比較表を開く',
            minRead: '分',
            noPrice: '未定',
            results: '件',
            categories: 'カテゴリ',
            products: '製品',
            yes: 'あり',
            no: 'なし',
            any: '指定なし',
            min: '最小',
            max: '最大',
        },
        searchModal: {
            title: 'インデックス検索',
            description: '製品または比較カテゴリへ直接移動します。',
            emptyPrompt: '製品名・型番・カテゴリスラッグを入力してください。',
            noResults: '一致する製品やカテゴリが見つかりません。',
            searching: '検索中...',
            categoriesHeading: 'カテゴリ',
            productsHeading: '製品',
        },
        compareDock: {
            trayLabel: '比較トレイ',
            compareNow: '比較する',
            clearTray: 'クリア',
            removeItem: '削除',
            moveEarlier: '前へ移動',
            moveLater: '後ろへ移動',
            addMoreHint: 'あと1製品選ぶと比較表を開けます。',
            otherTrays: '他のトレイ',
            openTray: '展開',
            collapseTray: '折りたたむ',
            maxReached: 'カテゴリごとに最大10件までです。',
        },
        footer: {
            readoutLocale: '言語',
            readoutCurrency: '通貨',
            readoutFxSync: '為替同期',
            fxUnavailable: 'ローカル',
            colCategories: 'カテゴリ',
            colNavigation: 'ナビゲーション',
            colSystem: 'システム',
            home: '概要',
            editorial: '解説ガイド',
            adminConsole: '管理画面',
            blueprintNote: '複数構成対応のハードウェア・家電仕様データベース。',
            rights: 'PICAPARE INDEX',
        },
        home: {
            eyebrow: 'INDEX // ハードウェア・家電仕様データベース',
            heroTitleStart: '仕様比較を',
            heroTitleAccent: '精密',
            heroTitleEnd: 'に、推測なしで。',
            heroSubtitle: '0〜100の正規化スコア、6通貨のバリアント別価格、最大10製品の横並び比較マトリクス。',
            primaryCta: 'カテゴリを見る',
            secondaryCta: '検索する',
            pauseAnimation: 'アニメーションを一時停止',
            playAnimation: 'アニメーションを再生',
            metricCategories: 'カテゴリ数',
            metricLocales: '対応言語',
            metricCurrencies: '対応通貨',
            metricMaxSlots: '最大比較数',
            categoriesEyebrow: '01 // タクソノミー',
            categoriesTitle: 'カテゴリインデックス',
            hubBadge: 'ハブ',
            leafBadge: '比較',
            subCategoriesCount: 'サブカテゴリ',
            featuredEyebrow: '02 // 注目比較',
            featuredTitle: '注目の比較マトリクス',
            featuredEmpty: '公開された注目比較はまだありません。',
            latestProductsEyebrow: '03 // 新着カタログ',
            latestProductsTitle: '最近追加された製品',
            latestProductsEmpty: '公開された製品はまだありません。',
            latestPostsEyebrow: '04 // 手法とガイド',
            latestPostsTitle: '最新の解説記事',
            latestPostsEmpty: '公開された記事はまだありません。',
            readAllPosts: 'すべての記事',
        },
        category: {
            homeBreadcrumb: 'インデックス',
            hubEyebrow: 'カテゴリハブ',
            leafEyebrow: '比較カテゴリ',
            subCategoriesTitle: 'サブカテゴリ',
            subCategoriesEmpty: 'サブカテゴリが設定されていません。',
            productsCount: '件',
            filtersTitle: '仕様フィルタ',
            openFilters: 'フィルタ',
            activeFilters: '適用中',
            searchInCategory: '製品名や型番で絞り込み...',
            brandsLabel: 'ブランド',
            filterBrandsPlaceholder: 'ブランドを検索...',
            filterOptionsPlaceholder: 'オプションを検索...',
            showAll: 'すべて表示',
            showFewer: '折りたたむ',
            sortLabel: '並び替え',
            sortOptions: {
                newest: '新着順',
                score_desc: 'スコア順',
                price_asc: '価格の安い順',
                price_desc: '価格の高い順',
                completeness_desc: 'データ充実度順',
                name_asc: '名前 (A–Z)',
            },
            emptyTitle: '条件に一致する製品がありません',
            emptyDescription: 'フィルタ条件を解除するか、検索語を広げてください。',
            featuredTitle: '注目の比較',
            guidesTitle: '関連ガイド',
            openMatrix: '比較表を開く',
            noPresets: '標準バランス配分',
            scoringPresetsLabel: 'プリセット',
        },
        product: {
            eyebrow: '製品仕様シート',
            modelCode: '型番',
            gtin: 'GTIN',
            sku: 'SKU',
            released: '発売',
            activeVariant: '選択中の構成',
            selectVariant: 'バリエーション選択',
            defaultBadge: '標準',
            overridesCount: '差分項目',
            regionalPriceNote: '地域別設定価格',
            convertedPriceNote: 'USD為替換算（目安）',
            compareDirect: '直接比較',
            galleryCount: '枚',
            imagePrev: '前の画像',
            imageNext: '次の画像',
            variantImageBadge: '構成',
            scoresTitle: 'スコア内訳',
            scoresSubtitle: 'プリセット重み付けをクライアント側で再計算。欠損値は0ではなく再正規化します。',
            presetBalanced: 'バランス',
            presetValue: 'コスパ',
            valueFormulaNote: '選択通貨での価格とカテゴリ中央値の対数比でバランススコアを補正。',
            valueReference: '中央値比',
            metricsAvailable: '項目を評価',
            overallScore: '総合スコア',
            groupScores: '部門別サブスコア',
            noScores: 'この製品の正規化スコアはまだ計算されていません。',
            weightLabel: '重み',
            specsTitle: '技術仕様',
            specsSubtitle: '選択中のバリエーション差分を統合した有効スペック。',
            specColName: '仕様項目',
            specColValue: '値',
            specColProvenance: '出典',
            overrideBadge: '構成差分',
            provenanceLabels: {
                official: 'メーカー公式仕様または公的登録情報。',
                lab_tested: '独立ラボによる実測データ。',
                benchmark: '標準化ベンチマークの計測結果。',
                estimated: '検証待ちの推定値。',
            },
            reviewsTitle: '外部レビュー・動画',
            reviewsSubtitle: 'クリック再生方式のため、再生前に外部スクリプトは読み込みません。',
            reviewsEmpty: 'この製品の外部レビューはまだ登録されていません。',
            playVideo: '動画を読み込んで再生',
            openExternal: 'レビューを開く',
            platformLabels: {
                youtube: 'YouTube',
                tiktok: 'TikTok',
                instagram: 'Instagram',
                article: '記事',
                other: '外部',
            },
            verdictLabel: '要約',
            benchmarksTitle: 'ベンチマーク記録',
            benchmarksEmpty: 'この構成のベンチマーク記録はありません。',
            benchColSuite: 'スイート',
            benchColMetric: '指標',
            benchColScore: 'スコア',
            benchColSource: '出典',
            benchColDate: '計測日',
            rivalsTitle: '近い競合製品',
            rivalsSubtitle: '同カテゴリ内でスコア・価格が近い製品。',
            rivalsEmpty: '同カテゴリの競合製品はまだありません。',
            compareWithRival: '比較:',
            openCategory: 'カテゴリを見る',
        },
        compare: {
            eyebrow: '比較マトリクス // 横並び分析',
            title: '比較',
            subtitle: '最大10製品を横並びで比較。プリセット重み付け・適応チャート・基準差分を即座に計算。',
            slotsCount: '件',
            sharedBadge: '共有リンク',
            viewsLabel: '閲覧',
            cappedNotice: '先頭10製品のみ表示しています。超過分は除外されました。',
            emptyTitle: '比較マトリクスを作成',
            emptyDescription: 'このカテゴリから2〜10製品を選んで仕様・スコア・価格を比較しましょう。',
            browseCategory: 'カテゴリを見る',
            needsSlotTwoTitle: 'もう1製品を追加',
            needsSlotTwoDescription: 'チャートと差分比較を有効にするため、同カテゴリの製品を追加してください。',
            addProduct: '製品を追加',
            addModalTitle: '比較表に製品を追加',
            addModalDescription: 'このカテゴリの製品を検索してマトリクスに追加します。',
            presetLabel: '用途',
            diffOnly: '差分のみ',
            autoWinner: '勝者強調',
            deltaMode: '差分表示',
            searchSpecPlaceholder: '仕様を検索...',
            expandAll: 'すべて展開',
            collapseAll: 'すべて折畳',
            shareLink: 'リンク共有',
            sharing: '保存中...',
            copied: 'コピー済',
            shareReady: 'リンク作成済',
            shareError: '失敗',
            baselineBadge: '基準',
            pinBaseline: '基準に固定',
            unpinBaseline: '固定中',
            winnerBadge: '最良',
            valueBadge: 'コスパ',
            moveStart: '前へ移動',
            moveEnd: '後へ移動',
            removeSlot: '削除',
            variantLabel: '構成',
            priceRow: '表示価格',
            scoreRow: '総合スコア',
            completenessRow: 'データ充実度',
            quickJump: '移動',
            scrollHint: '横スクロールで全スロットを表示',
            keySpecsHeading: 'サマリー',
            noMatchingSpecs: '条件に一致する仕様項目がありません。',
            chartsEyebrow: '01 // ビジュアル分析',
            chartsTitle: '適応型チャート',
            barChartTitle: 'スコア順位',
            barMetricOverall: '総合',
            radarTitle: '部門レーダー',
            heatmapTitle: 'スコアヒートマップ',
            viewRadar: 'レーダー',
            viewHeatmap: 'ヒートマップ',
            spotlightRadar: 'スポットライト',
            spotlightHint: '基準と選択中の項目を100%、その他を10%で表示。',
            autoHeatmapNote: '5〜10製品のためヒートマップへ自動切替。',
            radarTooFewAxes: 'レーダー表示には3つ以上のスコア部門が必要です。',
            scatterTitle: 'トレードオフ散布図',
            axisX: 'X軸',
            axisY: 'Y軸',
            axisPrice: '価格',
            axisScore: '総合スコア',
            valueZone: 'コスパ帯',
            scatterTooFewPoints: '両軸に有効値がある製品が2件以上必要です。',
            mobileTwoUp: '2製品集中',
            mobileRanking: '順位カード',
            slotALabel: '枠 A',
            slotBLabel: '枠 B',
            lockSlotA: '枠Aを固定',
            unlockSlotA: '枠A固定中',
            sameAsBaseline: '同一',
            baselineRef: '基準比',
            legendSelectHint: 'クリックまたはホバーで強調表示',
        },
        blog: {
            eyebrow: '編集部 // 評価手法・ガイド',
            title: 'ガイドと解説',
            subtitle: 'カタログデータと連動した製品比較の考え方と評価メモ。',
            allCategories: 'すべて',
            categoriesLabel: 'カテゴリ',
            tagsLabel: 'タグ',
            clearFilter: '絞り込み解除',
            activeCategoryPrefix: 'カテゴリ',
            activeTagPrefix: 'タグ',
            emptyTitle: '条件に一致する記事がありません',
            emptyDescription: 'カテゴリまたはタグの絞り込みを解除して全記事を表示してください。',
            backToBlog: 'ガイド一覧へ',
            publishedLabel: '公開日',
            authorLabel: '著者',
            readingTimeLabel: '読了目安',
            relatedTitle: '関連カタログデータ',
            relatedCategoryLabel: '関連カテゴリ',
            relatedProductsTitle: '紹介製品',
            relatedComparisonTitle: '関連比較マトリクス',
            openComparison: '比較表を開く',
            browseCategory: 'カテゴリを見る',
        },
    },
    ar: {
        common: {
            brandTagline: 'فهرس المواصفات والمقارنات',
            compare: 'قارن',
            blog: 'الأدلة',
            admin: 'الإدارة',
            search: 'بحث',
            searchPlaceholder: 'ابحث عن منتج أو رمز طراز أو فئة...',
            searchShortcut: '⌘K',
            language: 'اللغة',
            currency: 'العملة',
            toggleTheme: 'تبديل المظهر',
            menu: 'القائمة',
            close: 'إغلاق',
            previous: 'السابق',
            next: 'التالي',
            clear: 'مسح',
            apply: 'تطبيق',
            reset: 'إعادة ضبط',
            score: 'التقييم',
            completeness: 'البيانات',
            variants: 'الإصدارات',
            regionalPrice: 'إقليمي',
            addToCompare: '+ مقارنة',
            inCompare: 'مُضاف',
            compareFull: 'ممتلئ (10/10)',
            viewSpecs: 'المواصفات',
            openComparison: 'فتح المصفوفة',
            minRead: 'د قراءة',
            noPrice: 'غير محدد',
            results: 'نتائج',
            categories: 'الفئات',
            products: 'المنتجات',
            yes: 'نعم',
            no: 'لا',
            any: 'الكل',
            min: 'الحد الأدنى',
            max: 'الحد الأقصى',
        },
        searchModal: {
            title: 'بحث الفهرس',
            description: 'انتقل مباشرة إلى منتج أو فئة قابلة للمقارنة.',
            emptyPrompt: 'اكتب اسم المنتج أو رمز الطراز أو معرّف الفئة.',
            noResults: 'لا توجد منتجات أو فئات مطابقة.',
            searching: 'جارٍ البحث...',
            categoriesHeading: 'الفئات',
            productsHeading: 'المنتجات',
        },
        compareDock: {
            trayLabel: 'سلة المقارنة',
            compareNow: 'قارن الآن',
            clearTray: 'مسح',
            removeItem: 'إزالة',
            moveEarlier: 'تقديم',
            moveLater: 'تأخير',
            addMoreHint: 'أضف منتجًا واحدًا آخر لفتح مصفوفة المقارنة.',
            otherTrays: 'سلال أخرى',
            openTray: 'توسيع',
            collapseTray: 'طي',
            maxReached: 'الحد الأقصى 10 منتجات لكل فئة.',
        },
        footer: {
            readoutLocale: 'اللغة',
            readoutCurrency: 'العملة',
            readoutFxSync: 'تحديث الصرف',
            fxUnavailable: 'ذاكرة محلية',
            colCategories: 'فئات الفهرس',
            colNavigation: 'التنقل',
            colSystem: 'النظام',
            home: 'نظرة عامة',
            editorial: 'الأدلة التحريرية',
            adminConsole: 'لوحة الإدارة',
            blueprintNote: 'سجل مواصفات للأجهزة والإلكترونيات متعددة الإصدارات بلا تحيّز.',
            rights: 'فهرس PICAPARE',
        },
        home: {
            eyebrow: 'الفهرس // الأجهزة والعتاد المنزلي',
            heroTitleStart: 'قارن المواصفات ',
            heroTitleAccent: 'بدقة',
            heroTitleEnd: '، دون تخمين.',
            heroSubtitle: 'تقييمات موحّدة من 0 إلى 100، أسعار الإصدارات بـ 6 عملات، ومصفوفة مقارنة حتى 10 منتجات.',
            primaryCta: 'تصفّح الفئات',
            secondaryCta: 'ابحث في الفهرس',
            pauseAnimation: 'إيقاف الحركة مؤقتًا',
            playAnimation: 'تشغيل الحركة',
            metricCategories: 'عُقد الفئات',
            metricLocales: 'لغات الواجهة',
            metricCurrencies: 'عملات الصرف',
            metricMaxSlots: 'أقصى عدد للمقارنة',
            categoriesEyebrow: '01 // التصنيف',
            categoriesTitle: 'استكشف فهرس الفئات',
            hubBadge: 'مركز',
            leafBadge: 'مقارنة',
            subCategoriesCount: 'فئات فرعية',
            featuredEyebrow: '02 // مصفوفات مختارة',
            featuredTitle: 'المقارنات المميزة',
            featuredEmpty: 'لا توجد مقارنات مميزة منشورة بعد.',
            latestProductsEyebrow: '03 // أحدث الإضافات',
            latestProductsTitle: 'منتجات أُضيفت مؤخرًا',
            latestProductsEmpty: 'لا توجد منتجات منشورة بعد.',
            latestPostsEyebrow: '04 // المنهجية والأدلة',
            latestPostsTitle: 'أحدث المقالات التقنية',
            latestPostsEmpty: 'لا توجد أدلة منشورة بعد.',
            readAllPosts: 'جميع الأدلة',
        },
        category: {
            homeBreadcrumb: 'الفهرس',
            hubEyebrow: 'مركز فئة',
            leafEyebrow: 'فئة مقارنة',
            subCategoriesTitle: 'الفئات الفرعية',
            subCategoriesEmpty: 'لا توجد فئات فرعية مضافة.',
            productsCount: 'عناصر',
            filtersTitle: 'مرشّحات المواصفات',
            openFilters: 'المرشّحات',
            activeFilters: 'نشط',
            searchInCategory: 'تصفية بالاسم أو رمز الطراز...',
            brandsLabel: 'العلامة التجارية',
            filterBrandsPlaceholder: 'ابحث عن علامة...',
            filterOptionsPlaceholder: 'ابحث في الخيارات...',
            showAll: 'عرض الكل',
            showFewer: 'عرض أقل',
            sortLabel: 'الترتيب',
            sortOptions: {
                newest: 'الأحدث',
                score_desc: 'الأعلى تقييمًا',
                price_asc: 'السعر: من الأقل للأعلى',
                price_desc: 'السعر: من الأعلى للأقل',
                completeness_desc: 'اكتمال البيانات',
                name_asc: 'الاسم (A–Z)',
            },
            emptyTitle: 'لا توجد منتجات تطابق المرشّحات الحالية',
            emptyDescription: 'قم بإزالة بعض مرشّحات المواصفات أو توسيع عبارة البحث.',
            featuredTitle: 'المقارنات المميزة',
            guidesTitle: 'أدلة ذات صلة',
            openMatrix: 'فتح المصفوفة',
            noPresets: 'أوزان متوازنة افتراضية',
            scoringPresetsLabel: 'الإعدادات',
        },
        product: {
            eyebrow: 'ورقة مواصفات المنتج',
            modelCode: 'الطراز',
            gtin: 'GTIN',
            sku: 'SKU',
            released: 'الإصدار',
            activeVariant: 'التهيئة النشطة',
            selectVariant: 'اختر الإصدار',
            defaultBadge: 'افتراضي',
            overridesCount: 'فروقات',
            regionalPriceNote: 'سعر إقليمي مخصص',
            convertedPriceNote: 'سعر تقديري محول من الدولار',
            compareDirect: 'مقارنة مباشرة',
            galleryCount: 'صور',
            imagePrev: 'الصورة السابقة',
            imageNext: 'الصورة التالية',
            variantImageBadge: 'إصدار',
            scoresTitle: 'تفصيل التقييم',
            scoresSubtitle: 'حساب فوري لأوزان الاستخدام على المتصفح؛ القيم المفقودة لا تُحتسب صفرًا.',
            presetBalanced: 'متوازن',
            presetValue: 'القيمة',
            valueFormulaNote: 'تعديل التقييم المتوازن بنسبة لوغاريتم السعر النشط مقارنة بوسيط الفئة.',
            valueReference: 'السعر مقابل الوسيط',
            metricsAvailable: 'معيار متاح',
            overallScore: 'التقييم الإجمالي',
            groupScores: 'تقييمات المحاور',
            noScores: 'لم تُحسب التقييمات الموحّدة لهذا المنتج بعد.',
            weightLabel: 'وزن',
            specsTitle: 'المواصفات التقنية',
            specsSubtitle: 'القيم الفعلية المدمجة مع تعديلات الإصدار النشط.',
            specColName: 'المواصفة',
            specColValue: 'القيمة',
            specColProvenance: 'المصدر',
            overrideBadge: 'إصدار',
            provenanceLabels: {
                official: 'مواصفة رسمية من الشركة المصنّعة أو سجل تنظيمي.',
                lab_tested: 'قياس مخبري مستقل.',
                benchmark: 'نتيجة اختبار أداء قياسي.',
                estimated: 'قيمة تقديرية بانتظار التحقق.',
            },
            reviewsTitle: 'المراجعات الخارجية والفيديوهات',
            reviewsSubtitle: 'بطاقات تشغيل عند النقر لا تحمّل أي نصوص برمجية خارجية مسبقًا.',
            reviewsEmpty: 'لا توجد مراجعات خارجية مرتبطة بهذا المنتج بعد.',
            playVideo: 'تحميل وتشغيل الفيديو',
            openExternal: 'فتح المراجعة',
            platformLabels: {
                youtube: 'يوتيوب',
                tiktok: 'تيك توك',
                instagram: 'إنستغرام',
                article: 'مقال',
                other: 'رابط خارجي',
            },
            verdictLabel: 'الخلاصة',
            benchmarksTitle: 'نتائج اختبارات الأداء',
            benchmarksEmpty: 'لا توجد نتائج اختبارات مسجلة لهذا الإصدار.',
            benchColSuite: 'الحزمة',
            benchColMetric: 'المؤشر',
            benchColScore: 'النتيجة',
            benchColSource: 'المصدر',
            benchColDate: 'تاريخ الاختبار',
            rivalsTitle: 'أقرب المنافسين',
            rivalsSubtitle: 'المنتجات الأقرب في هذه الفئة من حيث التقييم والسعر.',
            rivalsEmpty: 'لا توجد منتجات منافسة في هذه الفئة بعد.',
            compareWithRival: 'قارن مع',
            openCategory: 'عرض الفئة',
        },
        compare: {
            eyebrow: 'مصفوفة المقارنة // جنبًا إلى جنب',
            title: 'مقارنة',
            subtitle: 'قارن حتى 10 منتجات جنبًا إلى جنب مع أوزان الاستخدام الفورية والرسوم التكيفية وفروقات المرجع.',
            slotsCount: 'عناصر',
            sharedBadge: 'مشتركة',
            viewsLabel: 'مشاهدة',
            cappedNotice: 'يُعرض أول 10 منتجات فقط؛ تم استبعاد العناصر الزائدة.',
            emptyTitle: 'ابدأ مصفوفة مقارنة',
            emptyDescription: 'اختر من 2 إلى 10 منتجات في هذه الفئة لاستعراض المواصفات والتقييمات والأسعار.',
            browseCategory: 'تصفّح الفئة',
            needsSlotTwoTitle: 'أضف منتجًا ثانيًا',
            needsSlotTwoDescription: 'اختر منافسًا واحدًا على الأقل في هذه الفئة لتفعيل الرسوم ومقارنة الفروقات.',
            addProduct: 'إضافة منتج',
            addModalTitle: 'إضافة منتج إلى المصفوفة',
            addModalDescription: 'ابحث عن منتجات قابلة للمقارنة في هذه الفئة لإضافتها فورًا.',
            presetLabel: 'الاستخدام',
            diffOnly: 'الفروقات فقط',
            autoWinner: 'الأفضل تلقائيًا',
            deltaMode: 'وضع الفرق',
            searchSpecPlaceholder: 'ابحث في المواصفات...',
            expandAll: 'توسيع الكل',
            collapseAll: 'طي الكل',
            shareLink: 'مشاركة الرابط',
            sharing: 'جارٍ الحفظ...',
            copied: 'تم النسخ',
            shareReady: 'الرابط جاهز',
            shareError: 'فشلت المشاركة',
            baselineBadge: 'مرجع',
            pinBaseline: 'تثبيت كمرجع',
            unpinBaseline: 'مثبّت',
            winnerBadge: 'الأفضل',
            valueBadge: 'القيمة',
            moveStart: 'تقديم',
            moveEnd: 'تأخير',
            removeSlot: 'إزالة العنصر',
            variantLabel: 'الإصدار',
            priceRow: 'السعر النشط',
            scoreRow: 'التقييم الإجمالي',
            completenessRow: 'اكتمال البيانات',
            quickJump: 'انتقال',
            scrollHint: 'مرّر أفقيًا لاستعراض جميع العناصر',
            keySpecsHeading: 'ملخص',
            noMatchingSpecs: 'لا توجد مواصفات تطابق البحث أو التصفية الحالية.',
            chartsEyebrow: '01 // التحليل البصري',
            chartsTitle: 'مجموعة الرسوم التكيفية',
            barChartTitle: 'ترتيب التقييمات',
            barMetricOverall: 'الإجمالي',
            radarTitle: 'رادار المحاور',
            heatmapTitle: 'خريطة حرارة التقييم',
            viewRadar: 'رادار',
            viewHeatmap: 'خريطة حرارة',
            spotlightRadar: 'تسليط الضوء',
            spotlightHint: 'يعرض المرجع والعنصر المحدد بنسبة 100% والبقية بنسبة 10%.',
            autoHeatmapNote: 'تم التحويل تلقائيًا إلى خريطة الحرارة لوجود 5–10 عناصر.',
            radarTooFewAxes: 'يتطلب الرادار 3 محاور مقيّمة على الأقل.',
            scatterTitle: 'مخطط المفاضلة',
            axisX: 'المحور X',
            axisY: 'المحور Y',
            axisPrice: 'السعر',
            axisScore: 'التقييم الإجمالي',
            valueZone: 'منطقة القيمة',
            scatterTooFewPoints: 'يتطلب المخطط عنصرين على الأقل بقيم صالحة في كلا المحورين.',
            mobileTwoUp: 'تركيز 2',
            mobileRanking: 'بطاقات الترتيب',
            slotALabel: 'الخيار A',
            slotBLabel: 'الخيار B',
            lockSlotA: 'قفل الخيار A',
            unlockSlotA: 'الخيار A مقفل',
            sameAsBaseline: 'مطابق',
            baselineRef: 'مقابل المرجع',
            legendSelectHint: 'انقر أو مرّر المؤشر لتسليط الضوء',
        },
        blog: {
            eyebrow: 'التحرير // المنهجية والأدلة',
            title: 'الأدلة والتحليلات',
            subtitle: 'شروحات متعمقة وإطارات اختيار وملاحظات تقييم مرتبطة ببيانات الفهرس.',
            allCategories: 'الكل',
            categoriesLabel: 'الفئة',
            tagsLabel: 'الوسوم',
            clearFilter: 'مسح التصفية',
            activeCategoryPrefix: 'الفئة',
            activeTagPrefix: 'الوسم',
            emptyTitle: 'لا توجد أدلة مطابقة لهذه التصفية',
            emptyDescription: 'أزل تصفية الفئة أو الوسم لاستعراض جميع المقالات.',
            backToBlog: 'العودة إلى الأدلة',
            publishedLabel: 'تاريخ النشر',
            authorLabel: 'الكاتب',
            readingTimeLabel: 'مدة القراءة',
            relatedTitle: 'بيانات الفهرس المرتبطة',
            relatedCategoryLabel: 'الفئة المرتبطة',
            relatedProductsTitle: 'المنتجات المذكورة',
            relatedComparisonTitle: 'المقارنة المميزة',
            openComparison: 'فتح المصفوفة',
            browseCategory: 'تصفح الفئة',
        },
    },
};

export function getMessages(locale: Locale): Messages {
    return MESSAGES[locale] ?? MESSAGES.en;
}

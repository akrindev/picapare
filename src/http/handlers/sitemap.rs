use laravel::prelude::*;
use std::fmt::Write;

use crate::models::{BlogPost, BlogStatus, Category, Comparison, Locale, Product, ProductStatus};

const PRODUCTS_PER_SITEMAP: u64 = 5_000;

struct Entry {
    suffix: String,
    lastmod: Option<String>,
}

fn origin() -> String {
    laravel::config().app.url.trim_end_matches('/').to_owned()
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn localized_url(origin: &str, locale: Locale, suffix: &str) -> String {
    escape(&format!("{origin}/{}{suffix}", locale.as_str()))
}

fn render_urlset(origin: &str, locales: &[Locale], entries: &[Entry]) -> String {
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\" xmlns:xhtml=\"http://www.w3.org/1999/xhtml\">\n",
    );
    for entry in entries {
        for locale in locales {
            let _ = writeln!(xml, "<url>");
            let _ = writeln!(xml, "<loc>{}</loc>", localized_url(origin, *locale, &entry.suffix));
            if let Some(lastmod) = &entry.lastmod {
                let _ = writeln!(xml, "<lastmod>{}</lastmod>", escape(lastmod));
            }
            for alternate in Locale::ALL {
                let _ = writeln!(
                    xml,
                    "<xhtml:link rel=\"alternate\" hreflang=\"{}\" href=\"{}\"/>",
                    alternate.as_str(),
                    localized_url(origin, alternate, &entry.suffix)
                );
            }
            let _ = writeln!(
                xml,
                "<xhtml:link rel=\"alternate\" hreflang=\"x-default\" href=\"{}\"/>",
                localized_url(origin, Locale::En, &entry.suffix)
            );
            let _ = writeln!(xml, "</url>");
        }
    }
    xml.push_str("</urlset>");
    xml
}

fn xml_response(xml: String) -> Response {
    xml.into_response()
        .with_header("content-type", "application/xml; charset=utf-8")
}

pub async fn show() -> laravel::Result<Response> {
    let origin = origin();
    let product_count = Product::query()
        .filter(Product::status.eq(ProductStatus::Published))
        .count()
        .await?;
    let pages = (product_count as u64).div_ceil(PRODUCTS_PER_SITEMAP).max(1);

    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<sitemapindex xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    let _ = writeln!(xml, "<sitemap><loc>{origin}/sitemaps/pages.xml</loc></sitemap>");
    for locale in Locale::ALL {
        for page in 1..=pages {
            let _ = writeln!(
                xml,
                "<sitemap><loc>{origin}/sitemaps/products-{}-{page}.xml</loc></sitemap>",
                locale.as_str()
            );
        }
    }
    xml.push_str("</sitemapindex>");
    Ok(xml_response(xml))
}

pub async fn show_child(Params(file): Params<String>) -> laravel::Result<Response> {
    let origin = origin();
    if file == "pages.xml" {
        return Ok(xml_response(render_urlset(
            &origin,
            &Locale::ALL,
            &page_entries().await?,
        )));
    }

    let Some(rest) = file
        .strip_prefix("products-")
        .and_then(|value| value.strip_suffix(".xml"))
    else {
        return Err(laravel::abort(404));
    };
    let Some((locale_code, page)) = rest.rsplit_once('-') else {
        return Err(laravel::abort(404));
    };
    let Some(locale) = Locale::from_str_opt(locale_code) else {
        return Err(laravel::abort(404));
    };
    let Ok(page) = page.parse::<u64>() else {
        return Err(laravel::abort(404));
    };
    if page == 0 {
        return Err(laravel::abort(404));
    }

    let products = Product::query()
        .filter(Product::status.eq(ProductStatus::Published))
        .order_by(Product::id)
        .limit(PRODUCTS_PER_SITEMAP)
        .offset((page - 1) * PRODUCTS_PER_SITEMAP)
        .get()
        .await?;
    if products.is_empty() && page > 1 {
        return Err(laravel::abort(404));
    }
    let entries: Vec<Entry> = products
        .iter()
        .map(|product| Entry {
            suffix: format!("/p/{}", product.slug),
            lastmod: Some(product.updated_at.to_string()),
        })
        .collect();
    Ok(xml_response(render_urlset(&origin, &[locale], &entries)))
}

async fn page_entries() -> laravel::Result<Vec<Entry>> {
    let mut entries = vec![
        Entry {
            suffix: String::new(),
            lastmod: None,
        },
        Entry {
            suffix: "/blog".to_owned(),
            lastmod: None,
        },
    ];
    for category in Category::query().order_by(Category::id).get().await? {
        entries.push(Entry {
            suffix: format!("/c/{}", category.slug),
            lastmod: Some(category.updated_at.to_string()),
        });
    }
    for post in BlogPost::query()
        .filter(BlogPost::status.eq(BlogStatus::Published))
        .order_by(BlogPost::id)
        .get()
        .await?
    {
        entries.push(Entry {
            suffix: format!("/blog/{}", post.slug),
            lastmod: Some(post.updated_at.to_string()),
        });
    }
    for comparison in Comparison::query()
        .filter(Comparison::is_featured.eq(true))
        .order_by(Comparison::id)
        .get()
        .await?
    {
        entries.push(Entry {
            suffix: format!("/compare/s/{}", comparison.short_slug),
            lastmod: Some(comparison.updated_at.to_string()),
        });
    }
    Ok(entries)
}

pub async fn robots() -> laravel::Result<Response> {
    let body = include_str!("../../../public/robots.txt")
        .replace("https://picabooth.id/sitemap.xml", &format!("{}/sitemap.xml", origin()));
    Ok(body
        .into_response()
        .with_header("content-type", "text/plain; charset=utf-8"))
}

pub async fn llms() -> laravel::Result<Response> {
    let origin = origin();
    let categories = Category::query()
        .order_by(Category::sort_order)
        .order_by(Category::id)
        .get()
        .await?;
    let comparisons = Comparison::query()
        .filter(Comparison::is_featured.eq(true))
        .order_by(Comparison::id)
        .limit(12)
        .get()
        .await?;
    let posts = BlogPost::query()
        .filter(BlogPost::status.eq(BlogStatus::Published))
        .order_by(BlogPost::published_at.desc())
        .order_by(BlogPost::id.desc())
        .limit(12)
        .get()
        .await?;

    let mut text = format!(
        "# PICAPARE\n\n> Specification and comparison index for smartphones, laptops, PC hardware and home appliances. Compare up to 10 products side by side with normalized 0-100 scores, variant pricing and spec provenance.\n\nCanonical site: {origin}/en\nSitemap: {origin}/sitemap.xml\nLanguages: English (/en), Indonesian (/id), Japanese (/ja), Arabic (/ar). The English URL is the x-default alternate.\n\n## Methodology\n\nScores are normalized per category from published specifications. Missing specifications are excluded and the remaining group weights are renormalized instead of scoring zero. Each product page shows data completeness and the provenance of its specifications, so cite the completeness value when relying on a score. Prices are variant prices converted with the exchange rate shown on the site; a missing price means no verified price is known, not a price of zero.\n\n## Categories\n\n"
    );
    for category in &categories {
        let _ = writeln!(
            text,
            "- [{}]({origin}/en/c/{}): {}",
            category.name.resolve(Locale::En),
            category.slug,
            category.tagline.resolve(Locale::En)
        );
    }
    text.push_str("\n## Featured comparisons\n\n");
    for comparison in &comparisons {
        let title = comparison
            .title
            .as_ref()
            .map(|title| title.resolve(Locale::En).to_owned())
            .filter(|title| !title.is_empty())
            .unwrap_or_else(|| comparison.short_slug.clone());
        let _ = writeln!(text, "- [{title}]({origin}/en/compare/s/{})", comparison.short_slug);
    }
    text.push_str("\n## Guides\n\n");
    for post in &posts {
        let _ = writeln!(
            text,
            "- [{}]({origin}/en/blog/{})",
            post.title.resolve(Locale::En),
            post.slug
        );
    }
    text.push_str(
        "\n## Citation notes\n\nPrefer the canonical product, category, comparison or guide URL for the language of the answer. Product specifications and scores can change when source data is refreshed; the page itself is the current record.\n",
    );
    Ok(text
        .into_response()
        .with_header("content-type", "text/plain; charset=utf-8"))
}

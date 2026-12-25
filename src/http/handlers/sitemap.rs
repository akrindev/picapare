use laravel::prelude::*;
use std::fmt::Write;
use url::Url;

use crate::models::{BlogPost, BlogStatus, Category, Locale, Product, ProductStatus};

pub async fn show() -> laravel::Result<Response> {
    let mut url = Url::parse(&laravel::config().app.url).map_err(|_| laravel::abort(500))?;
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    let mut include = |parts: &[&str]| -> laravel::Result<()> {
        for locale in Locale::ALL {
            url.path_segments_mut()
                .map_err(|_| laravel::abort(500))?
                .clear()
                .push(locale.as_str())
                .extend(parts);
            let location = url.as_str().replace('&', "&amp;").replace('\'', "&apos;");
            writeln!(xml, "<url><loc>{location}</loc></url>").unwrap();
        }
        Ok(())
    };
    include(&[])?;
    include(&["blog"])?;
    for slug in Category::query().order_by(Category::id).pluck(Category::slug).await? {
        include(&["c", &slug])?;
    }
    for slug in Product::query()
        .filter(Product::status.eq(ProductStatus::Published))
        .order_by(Product::id)
        .pluck(Product::slug)
        .await?
    {
        include(&["p", &slug])?;
    }
    for slug in BlogPost::query()
        .filter(BlogPost::status.eq(BlogStatus::Published))
        .order_by(BlogPost::id)
        .pluck(BlogPost::slug)
        .await?
    {
        include(&["blog", &slug])?;
    }
    xml.push_str("</urlset>");
    Ok(xml
        .into_response()
        .with_header("content-type", "application/xml; charset=utf-8"))
}

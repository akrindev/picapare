use laravel::http::{Middleware, Next, Request, Response, header};

use crate::actions::localization::resolve_from_request;
use crate::config::picapare::Picapare;

pub struct ResolveLocaleAndCurrency;

impl Middleware for ResolveLocaleAndCurrency {
    async fn handle(&self, mut request: Request, next: Next) -> laravel::Result<Response> {
        let app_config = laravel::config();
        let config = app_config.section::<Picapare>();
        let prefs = resolve_from_request(&request, config);
        request.extensions_mut().insert(prefs);

        let response = next.run(request).await;
        let vary = merge_vary_header(&response, config);

        Ok(response.with_header(header::VARY, vary))
    }
}

fn merge_vary_header(response: &Response, config: &Picapare) -> String {
    let mut tokens: Vec<String> = Vec::new();

    for value in response.headers().get_all(header::VARY) {
        if let Ok(text) = value.to_str() {
            for token in text.split(',').map(str::trim).filter(|token| !token.is_empty()) {
                push_unique_token(&mut tokens, token);
            }
        }
    }

    for header in &config.geo_ip_headers {
        push_unique_token(&mut tokens, header);
    }
    push_unique_token(&mut tokens, "Accept-Language");
    push_unique_token(&mut tokens, "Cookie");

    tokens.join(", ")
}

fn push_unique_token(tokens: &mut Vec<String>, candidate: &str) {
    if !tokens.iter().any(|existing| existing.eq_ignore_ascii_case(candidate)) {
        tokens.push(candidate.to_owned());
    }
}

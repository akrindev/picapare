use laravel::model::{create, update};
use laravel::time::Timestamp;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::models::{AdminApiToken, User};

pub const TOKEN_PREFIX: &str = "pcp_";
const TOKEN_RANDOM_LEN: usize = 40;
const LAST_USED_DEBOUNCE_SECS: i64 = 60;

pub fn hash_token(token: &str) -> String {
    hex::encode(Sha256::digest(token.as_bytes()))
}

pub async fn create_token(
    user_id: u64,
    name: &str,
    expires_at: Option<Timestamp>,
) -> laravel::Result<(AdminApiToken, String)> {
    let name = name.trim();
    if name.is_empty() {
        return Err(laravel::Error::msg("token name cannot be empty"));
    }

    let plaintext = format!("{TOKEN_PREFIX}{}", laravel::str::random(TOKEN_RANDOM_LEN));
    let token_hash = hash_token(&plaintext);

    let record = create!(AdminApiToken {
        user_id,
        name,
        token_hash,
        abilities: json!(["mcp:admin"]),
        expires_at,
    })
    .await?;

    Ok((record, plaintext))
}

pub async fn lookup_active_token(token: &str) -> laravel::Result<Option<(User, AdminApiToken)>> {
    let token = token.trim();
    if token.is_empty() {
        return Ok(None);
    }

    let hash = hash_token(token);
    let Some(record) = AdminApiToken::query()
        .filter(AdminApiToken::token_hash.eq(&hash))
        .first()
        .await?
    else {
        return Ok(None);
    };

    let now = laravel::now().timestamp();
    if let Some(expires_at) = record.expires_at
        && expires_at <= now
    {
        return Ok(None);
    }

    let Some(user) = User::find(record.user_id).await? else {
        return Ok(None);
    };

    Ok(Some((user, record)))
}

pub async fn mark_token_used(token: &mut AdminApiToken) -> laravel::Result<()> {
    let now = laravel::now().timestamp();
    if let Some(last_used_at) = token.last_used_at
        && now.as_second() < last_used_at.as_second().saturating_add(LAST_USED_DEBOUNCE_SECS)
    {
        return Ok(());
    }

    update!(token {
        last_used_at: Some(now),
    })
    .await?;
    Ok(())
}

pub async fn verify_bearer(token: &str) -> laravel::Result<Option<(User, AdminApiToken)>> {
    let Some((user, mut record)) = lookup_active_token(token).await? else {
        return Ok(None);
    };

    if !user.is_admin() {
        return Ok(None);
    }

    mark_token_used(&mut record).await?;
    Ok(Some((user, record)))
}

pub fn harness_snippets(endpoint_url: &str, token_placeholder: &str) -> Value {
    let bearer = format!("Bearer {token_placeholder}");
    let stdio_args = json!(["mcp:serve", "--email=admin@picapare.com"]);

    json!({
        "muse": {
            "transport": "streamable_http",
            "config": {
                "mcpServers": {
                    "picapare": {
                        "url": endpoint_url,
                        "headers": {
                            "Authorization": bearer,
                            "Accept": "application/json, text/event-stream"
                        }
                    }
                }
            }
        },
        "grok_bot": {
            "transport": "streamable_http",
            "config": {
                "name": "picapare",
                "type": "http",
                "url": endpoint_url,
                "headers": {
                    "Authorization": bearer
                }
            }
        },
        "openclaw": {
            "transport": "streamable_http",
            "config": {
                "mcp": {
                    "servers": {
                        "picapare": {
                            "transport": "http",
                            "url": endpoint_url,
                            "headers": {
                                "Authorization": bearer
                            }
                        }
                    }
                }
            }
        },
        "hermes": {
            "transport": "streamable_http",
            "config": {
                "mcp_servers": {
                    "picapare": {
                        "url": endpoint_url,
                        "headers": {
                            "Authorization": bearer
                        }
                    }
                }
            },
            "stdio": {
                "command": "laravel",
                "args": stdio_args
            }
        },
        "claude_desktop": {
            "transport": "stdio",
            "config": {
                "mcpServers": {
                    "picapare": {
                        "command": "laravel",
                        "args": stdio_args
                    }
                }
            },
            "http_alternative": {
                "url": endpoint_url,
                "headers": {
                    "Authorization": bearer
                }
            }
        },
        "claude_code": {
            "transport": "streamable_http",
            "cli": format!(
                "claude mcp add --transport http picapare {endpoint_url} --header \"Authorization: {bearer}\""
            ),
            "config": {
                "mcpServers": {
                    "picapare": {
                        "type": "http",
                        "url": endpoint_url,
                        "headers": {
                            "Authorization": bearer
                        }
                    }
                }
            },
            "stdio": {
                "command": "laravel",
                "args": stdio_args
            }
        },
        "cursor": {
            "transport": "streamable_http",
            "config": {
                "mcpServers": {
                    "picapare": {
                        "url": endpoint_url,
                        "headers": {
                            "Authorization": bearer
                        }
                    }
                }
            },
            "stdio": {
                "command": "laravel",
                "args": stdio_args
            }
        }
    })
}

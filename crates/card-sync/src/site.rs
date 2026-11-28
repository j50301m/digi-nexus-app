//! Per-language source config: how to fetch cards (scrape HTML vs JSON API),
//! base URL, set-page URLs, and image URL resolution.

use crate::parser::{self, ParserKind};
use domain::Language;

/// How a language's cards are obtained.
pub enum Source {
    /// Server-rendered HTML scraped per set (en / ja / zh-Hant).
    Html(ParserKind),
    /// Paginated JSON API at `digimoncard.cn` (zh-Hans).
    CnApi,
}

pub struct Site {
    pub lang: Language,
    base: &'static str,
    pub source: Source,
}

impl Site {
    pub fn for_lang(lang: Language) -> Self {
        match lang {
            Language::En => Site {
                lang,
                base: "https://world.digimoncard.com",
                source: Source::Html(ParserKind::PopupCol(parser::EN)),
            },
            Language::Ja => Site {
                lang,
                base: "https://digimoncard.com",
                source: Source::Html(ParserKind::PopupCol(parser::JA)),
            },
            Language::ZhHant => Site {
                lang,
                base: "https://hk.digimoncard.com",
                source: Source::Html(ParserKind::CardDetail),
            },
            Language::ZhHans => Site {
                lang,
                base: "https://digimoncard.cn",
                source: Source::CnApi,
            },
        }
    }

    pub fn lang_code(&self) -> &'static str {
        self.lang.code()
    }

    /// Landing page; redirects to a default set page carrying `#snaviList`.
    /// (HTML sources only.)
    pub fn set_list_url(&self) -> String {
        format!("{}/cardlist/", self.base)
    }

    /// A set's card list (whole set in one response). (HTML sources only.)
    pub fn set_url(&self, category: i64) -> String {
        match self.lang {
            Language::ZhHant => {
                format!("{}/cardlist/?search=true&category={}", self.base, category)
            }
            _ => format!("{}/cards/?search=true&category={}", self.base, category),
        }
    }

    /// Resolve a relative `img src` to an absolute URL on this site's host.
    /// Absolute URLs (e.g. the zh-Hans CDN) are returned unchanged.
    pub fn resolve_image(&self, src: &str) -> String {
        let s = src.trim();
        if s.starts_with("http://") || s.starts_with("https://") {
            return s.to_string();
        }
        let cleaned = s.trim_start_matches(['.', '/']);
        format!("{}/{}", self.base, cleaned)
    }
}

/// File name for a resolved image URL, without the cache-busting query.
pub fn image_filename(url: &str) -> Option<String> {
    let path = url.split('?').next().unwrap_or(url);
    path.rsplit('/')
        .next()
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_relative_image_per_site() {
        let en = Site::for_lang(Language::En);
        assert_eq!(
            en.resolve_image("../images/cardlist/card/BT18-001.png?260424"),
            "https://world.digimoncard.com/images/cardlist/card/BT18-001.png?260424"
        );
    }

    #[test]
    fn absolute_image_unchanged() {
        let cn = Site::for_lang(Language::ZhHans);
        let url = "https://source.windoent.com/DTCG/BT1-001R.png";
        assert_eq!(cn.resolve_image(url), url);
    }

    #[test]
    fn filename_drops_query() {
        let url = "https://world.digimoncard.com/images/cardlist/card/BT18-001_P1.png?260424";
        assert_eq!(image_filename(url).as_deref(), Some("BT18-001_P1.png"));
    }
}

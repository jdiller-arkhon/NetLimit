//! Token templates such as `{mdate:yyyy-MM-dd}_{source}_{name}.{ext}`.
//!
//! Tokens: `{name}` (original stem), `{title}` (best title; the stem until
//! content extraction lands), `{ext}`, `{category}` (rule name), `{source}`
//! (download host or `unknown`), `{date:FMT}` / `{mdate:FMT}` (modified),
//! `{cdate:FMT}` (created, falls back to modified), `{now:FMT}`.
//! FMT uses yyyy, yy, MM, dd, HH, mm, ss. `{{` and `}}` are literal braces.

use crate::error::{Error, Result};
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, PartialEq)]
enum Seg {
    Lit(String),
    Name,
    Title,
    Ext,
    Category,
    Source,
    Date(DateKind, String),
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum DateKind {
    Modified,
    Created,
    Now,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Template {
    segs: Vec<Seg>,
}

pub struct Vars<'a> {
    pub name: &'a str,
    pub title: &'a str,
    pub ext: &'a str,
    pub category: &'a str,
    pub source: Option<&'a str>,
    pub modified: DateTime<Utc>,
    pub created: Option<DateTime<Utc>>,
    pub now: DateTime<Utc>,
}

fn to_chrono(fmt: &str) -> Result<String> {
    let mut out = String::new();
    let mut rest = fmt;
    const MAP: &[(&str, &str)] =
        &[("yyyy", "%Y"), ("yy", "%y"), ("MM", "%m"), ("dd", "%d"), ("HH", "%H"), ("mm", "%M"), ("ss", "%S")];
    'outer: while !rest.is_empty() {
        for (k, v) in MAP {
            if let Some(r) = rest.strip_prefix(k) {
                out.push_str(v);
                rest = r;
                continue 'outer;
            }
        }
        let c = rest.chars().next().unwrap();
        if c.is_ascii_alphabetic() {
            return Err(Error::Template(format!("unknown date pattern near '{rest}' (use yyyy, yy, MM, dd, HH, mm, ss)")));
        }
        if c == '%' {
            out.push_str("%%");
        } else {
            out.push(c);
        }
        rest = &rest[c.len_utf8()..];
    }
    Ok(out)
}

impl Template {
    pub fn parse(src: &str) -> Result<Self> {
        let mut segs = Vec::new();
        let mut lit = String::new();
        let mut chars = src.char_indices().peekable();
        while let Some((i, c)) = chars.next() {
            match c {
                '{' if matches!(chars.peek(), Some((_, '{'))) => {
                    chars.next();
                    lit.push('{');
                }
                '}' if matches!(chars.peek(), Some((_, '}'))) => {
                    chars.next();
                    lit.push('}');
                }
                '{' => {
                    let end = src[i..].find('}').ok_or_else(|| Error::Template(format!("unclosed '{{' in '{src}'")))?;
                    let tok = &src[i + 1..i + end];
                    while let Some((j, _)) = chars.peek() {
                        if *j <= i + end { chars.next(); } else { break; }
                    }
                    if !lit.is_empty() {
                        segs.push(Seg::Lit(std::mem::take(&mut lit)));
                    }
                    let (key, arg) = match tok.split_once(':') {
                        Some((k, a)) => (k, Some(a)),
                        None => (tok, None),
                    };
                    let date = |kind| -> Result<Seg> { Ok(Seg::Date(kind, to_chrono(arg.unwrap_or("yyyy-MM-dd"))?)) };
                    segs.push(match key {
                        "name" => Seg::Name,
                        "title" => Seg::Title,
                        "ext" => Seg::Ext,
                        "category" => Seg::Category,
                        "source" => Seg::Source,
                        "date" | "mdate" => date(DateKind::Modified)?,
                        "cdate" => date(DateKind::Created)?,
                        "now" => date(DateKind::Now)?,
                        other => return Err(Error::Template(format!("unknown token '{{{other}}}'"))),
                    });
                }
                '}' => return Err(Error::Template(format!("unmatched '}}' in '{src}'"))),
                c => lit.push(c),
            }
        }
        if !lit.is_empty() {
            segs.push(Seg::Lit(lit));
        }
        Ok(Template { segs })
    }

    pub fn render(&self, v: &Vars) -> String {
        let mut out = String::new();
        for s in &self.segs {
            match s {
                Seg::Lit(l) => out.push_str(l),
                Seg::Name => out.push_str(v.name),
                Seg::Title => out.push_str(v.title),
                Seg::Ext => out.push_str(v.ext),
                Seg::Category => out.push_str(v.category),
                Seg::Source => out.push_str(v.source.unwrap_or("unknown")),
                Seg::Date(k, f) => {
                    let d = match k {
                        DateKind::Modified => v.modified,
                        DateKind::Created => v.created.unwrap_or(v.modified),
                        DateKind::Now => v.now,
                    };
                    out.push_str(&d.format(f).to_string());
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn vars() -> Vars<'static> {
        Vars {
            name: "report", title: "report", ext: "pdf", category: "Docs", source: Some("github.com"),
            modified: Utc.with_ymd_and_hms(2026, 3, 9, 14, 5, 7).unwrap(), created: None,
            now: Utc.with_ymd_and_hms(2026, 11, 2, 0, 0, 0).unwrap(),
        }
    }

    #[test]
    fn renders_tokens() {
        let t = Template::parse("{date:yyyy-MM-dd}_{source}_{title}.{ext}").unwrap();
        assert_eq!(t.render(&vars()), "2026-03-09_github.com_report.pdf");
        let t = Template::parse("{category}/{cdate:yyyy}/{mdate:HHmmss}").unwrap();
        assert_eq!(t.render(&vars()), "Docs/2026/140507");
    }

    #[test]
    fn literal_braces_and_errors() {
        assert_eq!(Template::parse("{{x}}").unwrap().render(&vars()), "{x}");
        assert!(Template::parse("{nope}").is_err());
        assert!(Template::parse("{date:qq}").is_err());
        assert!(Template::parse("{name").is_err());
        assert!(Template::parse("name}").is_err());
    }
}

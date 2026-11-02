use crate::{
    error::{Error, Result},
    model::{Candidate, Rule},
    template::Template,
};
use chrono::{DateTime, Utc};
use regex::Regex;

/// A validated rule with its regex and templates pre-compiled.
#[derive(Debug, Clone)]
pub struct CompiledRule {
    pub rule: Rule,
    name_re: Option<Regex>,
    extensions: Vec<String>,
    pub dest_dir: Template,
    pub rename: Option<Template>,
}

impl CompiledRule {
    pub fn compile(rule: Rule) -> Result<Self> {
        let name_re = match &rule.conditions.name_regex {
            Some(r) if !r.is_empty() => {
                Some(Regex::new(r).map_err(|e| Error::Rule(format!("rule '{}': bad regex: {e}", rule.name)))?)
            }
            _ => None,
        };
        if rule.action.dest_dir.trim().is_empty() {
            return Err(Error::Rule(format!("rule '{}': destination is empty", rule.name)));
        }
        if let (Some(a), Some(b)) = (rule.conditions.min_size, rule.conditions.max_size) {
            if a > b {
                return Err(Error::Rule(format!("rule '{}': min_size > max_size", rule.name)));
            }
        }
        let dest_dir = Template::parse(&rule.action.dest_dir)?;
        let rename = rule.action.rename.as_deref().filter(|s| !s.trim().is_empty()).map(Template::parse).transpose()?;
        let extensions = rule
            .conditions
            .extensions
            .iter()
            .map(|e| e.trim().trim_start_matches('.').to_ascii_lowercase())
            .filter(|e| !e.is_empty())
            .collect();
        Ok(Self { rule, name_re, extensions, dest_dir, rename })
    }

    pub fn matches(&self, c: &Candidate, now: DateTime<Utc>) -> bool {
        let r = &self.rule;
        if !r.enabled || r.folder_id.is_some_and(|f| f != c.folder_id) {
            return false;
        }
        let file = c.path.file_name().map(|s| s.to_string_lossy()).unwrap_or_default();
        if !self.extensions.is_empty() {
            let ext = crate::sanitize::split_name(&file).1.to_ascii_lowercase();
            if !self.extensions.contains(&ext) {
                return false;
            }
        }
        if let Some(re) = &self.name_re {
            if !re.is_match(&file) {
                return false;
            }
        }
        let k = &r.conditions;
        if k.min_size.is_some_and(|m| c.size < m) || k.max_size.is_some_and(|m| c.size > m) {
            return false;
        }
        if let Some(age) = k.min_age_secs {
            if (now - c.modified).num_seconds() < age as i64 {
                return false;
            }
        }
        if let Some(needle) = k.source_contains.as_deref().filter(|s| !s.is_empty()) {
            match &c.source {
                Some(s) if s.to_ascii_lowercase().contains(&needle.to_ascii_lowercase()) => {}
                _ => return false,
            }
        }
        true
    }
}

/// Compile rules sorted by priority (then id for stability).
pub fn compile_all(mut rules: Vec<Rule>) -> Result<Vec<CompiledRule>> {
    rules.sort_by_key(|r| (r.priority, r.id));
    rules.into_iter().map(CompiledRule::compile).collect()
}

pub fn first_match<'a>(rules: &'a [CompiledRule], c: &Candidate, now: DateTime<Utc>) -> Option<&'a CompiledRule> {
    rules.iter().find(|r| r.matches(c, now))
}

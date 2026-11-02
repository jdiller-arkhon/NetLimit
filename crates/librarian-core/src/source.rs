//! Download source from the NTFS `Zone.Identifier` alternate data stream.

use std::path::Path;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ZoneInfo {
    pub zone_id: Option<u32>,
    pub host_url: Option<String>,
    pub referrer_url: Option<String>,
}

impl ZoneInfo {
    pub fn host(&self) -> Option<String> {
        let url = self.host_url.as_deref().or(self.referrer_url.as_deref())?;
        host_of(url)
    }
}

pub fn host_of(url: &str) -> Option<String> {
    let rest = url.split_once("://")?.1;
    let host = rest.split(['/', '?', '#']).next()?;
    let host = host.rsplit('@').next()?.split(':').next()?.to_ascii_lowercase();
    let host = host.strip_prefix("www.").unwrap_or(&host).to_string();
    (!host.is_empty()).then_some(host)
}

pub fn parse(text: &str) -> ZoneInfo {
    let mut z = ZoneInfo::default();
    for line in text.lines() {
        if let Some((k, v)) = line.trim().split_once('=') {
            match k.trim() {
                "ZoneId" => z.zone_id = v.trim().parse().ok(),
                "HostUrl" => z.host_url = Some(v.trim().to_string()),
                "ReferrerUrl" => z.referrer_url = Some(v.trim().to_string()),
                _ => {}
            }
        }
    }
    z
}

/// Read the stream. Only NTFS on Windows has it; elsewhere returns None.
pub fn read_zone(path: &Path) -> Option<ZoneInfo> {
    #[cfg(windows)]
    {
        let mut s = path.as_os_str().to_owned();
        s.push(":Zone.Identifier");
        let bytes = std::fs::read(std::path::PathBuf::from(s)).ok()?;
        Some(parse(&String::from_utf8_lossy(&bytes)))
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_zone() {
        let z = parse("[ZoneTransfer]\r\nZoneId=3\r\nReferrerUrl=https://github.com/x\r\nHostUrl=https://objects.githubusercontent.com:443/a/b?c\r\n");
        assert_eq!(z.zone_id, Some(3));
        assert_eq!(z.host().as_deref(), Some("objects.githubusercontent.com"));
        assert_eq!(host_of("https://www.chase.com/x").as_deref(), Some("chase.com"));
        assert_eq!(host_of("about:internet"), None);
    }
}

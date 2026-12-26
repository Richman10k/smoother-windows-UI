//! New versions: what GitHub says about the newest one, and what is remembered from one run to the next.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::cmp::Ordering;
use std::fmt;

/// Release checksum manifest filename.
pub const SUMS_FILE: &str = "SHA256SUMS.txt";
/// Nothing this program has a reason to be bigger than.
pub const LARGEST: u64 = 64 << 20;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
    /// Optional SemVer prerelease suffix (e.g. `"custom.1"` for `1.0.0-custom.1`).
    pub pre: Option<String>,
}

impl Version {
    pub fn new(major: u32, minor: u32, patch: u32, pre: Option<&str>) -> Version {
        Version { major, minor, patch, pre: pre.filter(|s| !s.is_empty()).map(str::to_string) }
    }
    /// Parse `1.0.0`, `v1.0.0`, or `v1.0.0-custom.1`.
    pub fn parse(s: &str) -> Option<Version> {
        let s = s.trim().trim_start_matches('v');
        let (core, pre) = match s.split_once('-') {
            Some((c, p)) => {
                let valid = !p.is_empty() && p.split('.').all(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'));
                if !valid {
                    return None;
                }
                (c, Some(p.to_string()))
            }
            None => (s, None),
        };
        let mut n = core.split('.').map(|p| p.parse::<u32>().ok().filter(|_| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit())));
        let (major, minor, patch) = (n.next()??, n.next()??, n.next()??);
        n.next().is_none().then_some(Version { major, minor, patch, pre })
    }
    /// The version of the running build.
    pub fn own() -> Version {
        Version::parse(env!("CARGO_PKG_VERSION")).unwrap_or_default()
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.major, self.minor, self.patch).cmp(&(other.major, other.minor, other.patch)).then_with(|| match (&self.pre, &other.pre) {
            (None, None) => Ordering::Equal,
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (Some(a), Some(b)) => {
                for (x, y) in a.split('.').zip(b.split('.')) {
                    let ord = match (x.parse::<u64>(), y.parse::<u64>()) {
                        (Ok(nx), Ok(ny)) => nx.cmp(&ny),
                        (Ok(_), Err(_)) => Ordering::Less,
                        (Err(_), Ok(_)) => Ordering::Greater,
                        (Err(_), Err(_)) => x.cmp(y),
                    };
                    if ord != Ordering::Equal {
                        return ord;
                    }
                }
                a.split('.').count().cmp(&b.split('.').count())
            }
        })
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match &self.pre {
            Some(pre) => write!(f, "{}.{}.{}-{pre}", self.major, self.minor, self.patch),
            None => write!(f, "{}.{}.{}", self.major, self.minor, self.patch),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Note {
    Head(String),
    Item(String),
    Text(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    pub version: Version,
    pub asset: String,
    pub notes: Vec<Note>,
    /// Where the program can be fetched directly.
    pub url: String,
    pub api: String,
    pub size: u64,
    /// SHA-256 in lowercase hex (from GitHub asset digest when available).
    pub sum: String,
    /// Optional `SHA256SUMS.txt` asset download URL from the same release.
    pub sums_url: Option<String>,
    pub page: String,
}

/// Parse a `SHA256SUMS.txt` file and return the lowercase 64-hex SHA-256 for `asset`.
pub fn checksum_for(sums_text: &str, asset: &str) -> Option<String> {
    for line in sums_text.lines() {
        let mut parts = line.split_whitespace();
        let Some(hash) = parts.next() else { continue };
        let Some(name) = parts.next() else { continue };
        let name = name.trim_start_matches('*');
        if name.eq_ignore_ascii_case(asset) && hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

/// Parse `/repos/{repo}/releases/latest` for target architecture `arch` (`"x64"` or `"arm64"`).
/// Accepts releases with a verified download URL from `repo` and either a GitHub SHA-256 digest
/// or a `SHA256SUMS.txt` asset in the same release.
pub fn read_from(json: &str, repo: &str, arch: &str) -> Option<Release> {
    let v: Value = serde_json::from_str(json).ok()?;
    let text = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    if v.get("draft").and_then(Value::as_bool).unwrap_or(false) {
        return None;
    }
    let version = Version::parse(&text(&v, "tag_name"))?;
    // Ignore GitHub prereleases unless the tag itself is a custom build tag.
    if v.get("prerelease").and_then(Value::as_bool).unwrap_or(false) && version.pre.is_none() {
        return None;
    }
    let assets = v.get("assets")?.as_array()?;
    let candidates = [
        format!("SmootherUI-v{version}-{arch}.exe"),
        format!("smoother-ui-v{version}-{arch}.exe"),
        format!("SmootherUI-{arch}.exe"),
        format!("smoother-ui-{arch}.exe"),
        "smoother-ui.exe".to_string(),
        format!("smooth-v{version}-{arch}.exe"),
        format!("smooth-{arch}.exe"),
        format!("smooth-v{version}.exe"),
        "smooth.exe".to_string(),
    ];
    let file = candidates.iter().find_map(|want| assets.iter().find(|a| text(a, "name").eq_ignore_ascii_case(want)))?;
    let asset = text(file, "name");
    let digest = text(file, "digest").to_ascii_lowercase();
    let sum = digest.strip_prefix("sha256:").filter(|h| h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit())).unwrap_or("").to_string();

    let download_prefix = format!("https://github.com/{repo}/releases/download/");
    let api_prefix = format!("https://api.github.com/repos/{repo}/releases/assets/");
    let page_prefix = format!("https://github.com/{repo}/releases/");

    let sums_url = assets.iter().find(|a| text(a, "name").eq_ignore_ascii_case(SUMS_FILE)).map(|a| text(a, "browser_download_url")).filter(|u| u.starts_with(&download_prefix));

    let r = Release {
        version,
        asset,
        notes: notes(&text(&v, "body")),
        url: text(file, "browser_download_url"),
        api: text(file, "url"),
        size: file.get("size")?.as_u64()?,
        sum,
        sums_url,
        page: text(&v, "html_url"),
    };
    let ours = r.url.starts_with(&download_prefix) && r.api.starts_with(&api_prefix) && r.page.starts_with(&page_prefix);
    let verifiable = !r.sum.is_empty() || r.sums_url.is_some();
    let whole = (1..=LARGEST).contains(&r.size) && verifiable;
    (ours && whole).then_some(r)
}

/// The Markdown of a release as plain lines.
fn notes(md: &str) -> Vec<Note> {
    let mut v: Vec<Note> = vec![];
    // Whether the next line still belongs to the last one.
    let mut on = false;
    for l in md.lines().map(str::trim) {
        if l.is_empty() || l.starts_with("<!--") {
            on = false;
        } else if l.starts_with('#') {
            v.push(Note::Head(plain(l.trim_start_matches('#'))));
            on = false;
        } else if let Some(t) = l.strip_prefix("- ").or(l.strip_prefix("* ")) {
            v.push(Note::Item(plain(t)));
            on = true;
        } else if let (true, Some(Note::Item(t) | Note::Text(t))) = (on, v.last_mut()) {
            *t = format!("{t} {}", plain(l));
        } else {
            v.push(Note::Text(plain(l)));
            on = true;
        }
    }
    v.retain(|n| !matches!(n, Note::Head(t) | Note::Item(t) | Note::Text(t) if t.is_empty()));
    v.truncate(60);
    v
}
/// Without the signs that make words bold, and with links reduced to their words.
fn plain(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(a) = rest.find('[') {
        let Some((b, c)) = rest[a..].find("](").and_then(|b| Some((a + b, a + b + rest[a + b..].find(')')?))) else { break };
        out += &rest[..a];
        out += &rest[a + 1..b];
        rest = &rest[c + 1..];
    }
    out += rest;
    out.replace("**", "").replace('`', "").trim().chars().take(400).collect()
}

/// Kept in `update.json`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Memory {
    /// The version that ran last.
    pub ran: String,
    /// The newest one the user was told about.
    pub told: String,
    /// One that did not start and was taken back.
    pub failed: String,
}
#[derive(Clone, Debug, PartialEq)]
pub enum News {
    Updated,
    Failed(String),
}
impl Memory {
    /// Called once at every start: is there something to say about the version now running?
    pub fn begin(&mut self, own: &Version) -> Option<News> {
        let was = Version::parse(&std::mem::replace(&mut self.ran, own.to_string()));
        match std::mem::take(&mut self.failed) {
            f if !f.is_empty() => Some(News::Failed(f)),
            _ => was.filter(|w| w < own).map(|_| News::Updated),
        }
    }
    /// Whether this version is still news. It is only once.
    pub fn tell(&mut self, v: &Version) -> bool {
        let new = Version::parse(&self.told).is_none_or(|t| &t < v);
        if new {
            self.told = v.to_string();
        }
        new
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_REPO: &str = "Richman10k/smoother-windows-UI";

    fn answer(change: impl Fn(&mut Value)) -> Option<Release> {
        let mut v = serde_json::json!({
            "tag_name": "v1.0.0-custom.2", "draft": false, "prerelease": false,
            "html_url": format!("https://github.com/{TEST_REPO}/releases/tag/v1.0.0-custom.2"),
            "body": "## New\r\n\r\n- **Updates** from the [program](https://x.y/z) itself,\r\n  with `notes`\r\n* Second\r\n\r\nThanks!\r\n",
            "assets": [{
                "name": "smooth-v1.0.0-custom.2-arm64.exe", "size": 3000000,
                "digest": "sha256:BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD",
                "url": format!("https://api.github.com/repos/{TEST_REPO}/releases/assets/1"),
                "browser_download_url": format!("https://github.com/{TEST_REPO}/releases/download/v1.0.0-custom.2/smooth-v1.0.0-custom.2-arm64.exe"),
            }, {
                "name": "SHA256SUMS.txt", "size": 120,
                "url": format!("https://api.github.com/repos/{TEST_REPO}/releases/assets/2"),
                "browser_download_url": format!("https://github.com/{TEST_REPO}/releases/download/v1.0.0-custom.2/SHA256SUMS.txt"),
            }],
        });
        change(&mut v);
        read_from(&v.to_string(), TEST_REPO, "arm64")
    }

    #[test]
    fn versions() {
        let v = Version::parse;
        assert_eq!(v("v0.2.10"), Some(Version::new(0, 2, 10, None)));
        assert_eq!(v("v1.0.0-custom.1"), Some(Version::new(1, 0, 0, Some("custom.1"))));
        assert!(v("0.2.10") > v("0.2.9") && v("1.0.0") > v("0.99.99"));
        assert!(v("1.0.0-custom.2") > v("1.0.0-custom.1"));
        assert!(v("1.0.0-custom.10") > v("1.0.0-custom.2"));
        assert!(v("1.0.0") > v("1.0.0-custom.99"));
        for bad in ["", "v", "1.2", "1.2.3.4", "1.0.0-", "1.0.0-a..b", "1.+2.3", "1.2.99999999999"] {
            assert_eq!(v(bad), None, "{bad}");
        }
        assert_eq!(Version::own().to_string(), env!("CARGO_PKG_VERSION"));
    }
    #[test]
    fn a_release() {
        let r = answer(|_| {}).unwrap();
        assert_eq!((r.version, r.size, r.asset.as_str()), (Version::new(1, 0, 0, Some("custom.2")), 3_000_000, "smooth-v1.0.0-custom.2-arm64.exe"));
        assert!(r.sum.starts_with("ba7816bf"));
        assert!(r.sums_url.is_some());
        assert_eq!(r.notes, [Note::Head("New".into()), Note::Item("Updates from the program itself, with notes".into()), Note::Item("Second".into()), Note::Text("Thanks!".into())]);
    }
    #[test]
    fn checksum_file_parsing() {
        let txt = "BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD  smooth-v1.0.0-custom.2-arm64.exe\n";
        assert_eq!(checksum_for(txt, "smooth-v1.0.0-custom.2-arm64.exe").as_deref(), Some("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"));
        assert_eq!(checksum_for(txt, "other.exe"), None);
    }
    /// Whatever cannot be checked, or comes from somewhere else, is not offered.
    #[test]
    fn not_a_release() {
        assert_eq!(answer(|v| v["draft"] = true.into()), None);
        assert_eq!(answer(|v| v["assets"][0]["name"] = "smooth-x64.exe".into()), None);
        assert_eq!(
            answer(|v| {
                v["assets"][0]["digest"] = Value::Null;
                v["assets"].as_array_mut().unwrap().truncate(1);
            }),
            None
        );
        assert_eq!(answer(|v| v["assets"][0]["size"] = (1u64 << 40).into()), None);
        assert_eq!(answer(|v| v["assets"][0]["browser_download_url"] = "https://github.com/other/repo/releases/download/v1.0.0/smooth-arm64.exe".into()), None);
        assert_eq!(answer(|v| v["assets"][0]["browser_download_url"] = "http://github.com/Richman10k/smoother-windows-UI/releases/download/v1.0.0/smooth-arm64.exe".into()), None);
        assert_eq!(read_from(r#"{"message": "Not Found"}"#, TEST_REPO, "arm64"), None);
    }
    #[test]
    fn told_once() {
        let mut m = Memory::default();
        let v1 = Version::new(1, 0, 0, Some("custom.1"));
        let v2 = Version::new(1, 0, 0, Some("custom.2"));
        assert!(m.tell(&v1) && !m.tell(&v1) && m.tell(&v2) && !m.tell(&v1));
    }
    #[test]
    fn after_an_update() {
        let mut m = Memory::default();
        let v1 = Version::new(1, 0, 0, Some("custom.1"));
        let v2 = Version::new(1, 0, 0, Some("custom.2"));
        // The very first start is no update.
        assert_eq!(m.begin(&v1), None);
        assert_eq!(m.begin(&v2), Some(News::Updated));
        assert_eq!(m.begin(&v2), None);
        // Back to an old one by hand.
        assert_eq!(m.begin(&v1), None);
        m.failed = "1.0.0-custom.3".into();
        assert_eq!(m.begin(&v1), Some(News::Failed("1.0.0-custom.3".into())));
        assert_eq!(m.begin(&v1), None);
    }
}

use std::fmt::Write;

use anyhow::Context;
use percent_encoding::percent_decode_str;
use url::Url;

#[derive(Debug)]
pub struct Resource {
    pub name: String,
    pub domain: String,
}

impl Resource {
    pub fn parse_handle(handle: &str, local_domain: &Url) -> anyhow::Result<Self> {
        match handle.split_once('@') {
            Some((name, domain)) => Ok(Resource {
                name: name.to_string(),
                domain: domain.to_string(),
            }),
            // Assume the handle is only a username, and assume it's located on
            // the local domain
            None => Self::from_name_and_url(handle.to_string(), local_domain),
        }
    }

    pub fn from_name_and_url(name: String, url: &Url) -> anyhow::Result<Self> {
        let mut domain = url
            .host_str()
            .context("Missing host for webfinger resource URL")?
            .to_string();
        if let Some(port) = url.port() {
            write!(domain, ":{port}")?;
        }
        Ok(Resource { name, domain })
    }

    /// Take an URL pointing to a ties user and extract their username to get a
    /// webfinger resource without sending a request.
    pub fn from_ties_url(url: &Url) -> anyhow::Result<Self> {
        let username = url
            .path_segments()
            .context("No path segments in URL")?
            .rfind(|segment| !segment.is_empty())
            .context("No final path segment")?;

        let username = percent_decode_str(username).decode_utf8()?;

        Resource::from_name_and_url(username.into_owned(), url)
    }
}

#[cfg(test)]
mod tests {
    use url::Url;

    use super::Resource;

    fn resolve(url: &str) -> Option<(String, String)> {
        let resource = Resource::from_ties_url(&Url::parse(url).unwrap()).ok()?;
        Some((resource.name, resource.domain))
    }

    #[test]
    fn resolves_profile_url() {
        assert_eq!(
            resolve("https://ties.pub/user/alice"),
            Some(("alice".to_string(), "ties.pub".to_string()))
        );
    }

    #[test]
    fn ignores_trailing_slash_and_query() {
        assert_eq!(
            resolve("https://ties.pub/user/alice/?tab=bookmarks"),
            Some(("alice".to_string(), "ties.pub".to_string()))
        );
    }

    #[test]
    fn resolves_ip_hosts() {
        assert_eq!(
            resolve("http://127.0.0.1:4443/user/alice"),
            Some(("alice".to_string(), "127.0.0.1:4443".to_string()))
        );
    }

    #[test]
    fn decodes_percent_encoded_usernames() {
        assert_eq!(
            resolve("https://ties.pub/user/al%20ice"),
            Some(("al ice".to_string(), "ties.pub".to_string()))
        );
    }

    #[test]
    fn rejects_urls_without_path_segments() {
        assert_eq!(resolve("https://ties.pub/"), None);
        assert_eq!(resolve("mailto:alice@ties.pub"), None);
    }
}

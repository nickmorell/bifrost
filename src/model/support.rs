//! Sites people use to support someone: tips, memberships, shops and fundraisers.
//! A profile link to one of them is shown as a support button, as Bluesky shows it.

/// A support site: its name and where its pages are.
struct Site {
    name: &'static str,
    /// The domain or the exact host. Its subdomains count too, but lookalikes
    /// such as `ko-fi.com.example.net` don't.
    domain: &'static str,
    /// For sites that share their domain with pages that aren't for support.
    path: Option<&'static str>,
}

const fn site(name: &'static str, domain: &'static str) -> Site {
    Site {
        name,
        domain,
        path: None,
    }
}

const fn under(name: &'static str, domain: &'static str, path: &'static str) -> Site {
    Site {
        name,
        domain,
        path: Some(path),
    }
}

/// The same sites the Bluesky app recognises (adult sites are left out there too).
const SITES: &[Site] = &[
    site("BackerKit", "backerkit.com"),
    site("Big Cartel", "bigcartel.com"),
    site("Boosty", "boosty.to"),
    site("BOOTH", "booth.pm"),
    site("Buy Me a Coffee", "buymeacoffee.com"),
    site("Cash App", "cash.app"),
    under("Chuffed", "chuffed.org", "/campaign/"),
    under("Chuffed", "chuffed.org", "/project/"),
    site("Crowdfundr", "crowdfundr.com"),
    site("Donorbox", "donorbox.org"),
    site("Etsy", "etsy.com"),
    site("Fourthwall", "fourthwall.com"),
    site("Givebutter", "givebutter.com"),
    site("GiveSendGo", "givesendgo.com"),
    site("GoFundMe", "gofundme.com"),
    under("GitHub Sponsors", "github.com", "/sponsors/"),
    site("Gumroad", "gumroad.com"),
    site("Indiegogo", "indiegogo.com"),
    under("INPRNT", "inprnt.com", "/gallery/"),
    site("itch.io", "itch.io"),
    site("JustGiving", "justgiving.com"),
    site("Kickstarter", "kickstarter.com"),
    site("Ko-fi", "ko-fi.com"),
    site("Liberapay", "liberapay.com"),
    site("Open Collective", "opencollective.com"),
    site("Patreon", "patreon.com"),
    under("PayPal", "paypal.com", "/paypalme/"),
    site("PayPal", "paypal.me"),
    site("pixivFANBOX", "fanbox.cc"),
    site("Redbubble", "redbubble.com"),
    site("Skeb", "skeb.jp"),
    site("Stripe", "buy.stripe.com"),
    site("Stripe", "donate.stripe.com"),
    site("Substack", "substack.com"),
    site("Throne", "throne.com"),
    site("Venmo", "venmo.com"),
    site("VGen", "vgen.co"),
    site("Zeffy", "zeffy.com"),
];

/// The support site a link goes to, such as "Ko-fi". Only a link to someone's own
/// page counts: a site's home page is just a link.
pub(super) fn support_site(url: &str) -> Option<&'static str> {
    let url = url::Url::parse(url).ok()?;
    if url.scheme() != "https" {
        return None;
    }
    let host = url.host_str()?.to_ascii_lowercase();
    let path = url.path().to_ascii_lowercase();
    let path = path.trim_end_matches('/');
    SITES
        .iter()
        .find(|s| {
            let on_site = host == s.domain || host.ends_with(&format!(".{}", s.domain));
            let subdomain = host != s.domain && host != format!("www.{}", s.domain);
            let own_page = s.path.map_or(subdomain || !path.is_empty(), |prefix| {
                path.starts_with(prefix)
            });
            on_site && own_page
        })
        .map(|s| s.name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_on_a_support_site_is_a_support_link() {
        assert_eq!(support_site("https://ko-fi.com/someone"), Some("Ko-fi"));
        assert_eq!(
            support_site("https://www.patreon.com/someone/"),
            Some("Patreon")
        );
        assert_eq!(support_site("https://someone.itch.io"), Some("itch.io"));
        assert_eq!(
            support_site("https://github.com/sponsors/someone"),
            Some("GitHub Sponsors")
        );
    }

    #[test]
    fn home_pages_lookalikes_and_other_pages_are_plain_links() {
        assert_eq!(support_site("https://ko-fi.com/"), None);
        assert_eq!(support_site("https://www.patreon.com"), None);
        assert_eq!(support_site("https://ko-fi.com.example.net/someone"), None);
        assert_eq!(support_site("https://notko-fi.com/someone"), None);
        assert_eq!(support_site("https://github.com/someone"), None);
        assert_eq!(support_site("http://ko-fi.com/someone"), None);
        assert_eq!(support_site("not a link"), None);
    }
}

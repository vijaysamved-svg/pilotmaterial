//! Where the Help menu's links go: the DeskPilot website, the Craft wiki and this app's repository

/// Help menu ids and the pages they open
/// DeskPilot Studio: PilotMaterial works offline, so it opens no web pages (upstream docs, community, news).
pub(crate) const HELP_LINKS: &[(&str, &str)] = &[];

/// The page a Help menu id opens
pub(crate) fn url(id: &str) -> Option<&'static str> {
    HELP_LINKS.iter().find(|(link, _)| *link == id).map(|(_, url)| *url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deskpilot_build_opens_no_web_pages() {
        assert!(HELP_LINKS.is_empty());
        assert_eq!(url("ui.help.docs"), None);
        assert_eq!(url("ui.about"), None);
    }
}

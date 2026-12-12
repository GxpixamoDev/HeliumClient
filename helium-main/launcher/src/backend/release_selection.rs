//! Resolve a version only from the Helium release catalog.
use super::Release;

pub(super) fn by_tag<'a>(releases: &'a [Release], tag: &str) -> Option<&'a Release> {
    releases.iter().find(|release| release.tag == tag)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::game_releases_with;
    use serde_json::json;

    #[test]
    fn only_helium_game_tags_with_their_own_download_path_are_offered() {
        let asset = "helium-linux-x86_64.tar.gz";
        let tags = ["nightly", "v0.2.97", "snapshot-2026-11-12-aaaaaaa", "helium-local",
                    "helium-../26.4", "helium-26.4", "helium-26.4.1"];
        let list: Vec<_> = tags.iter().map(|tag| json!({
            "tag_name": tag, "name": tag, "prerelease": true,
            "assets": [{"name": asset, "size": 5, "browser_download_url": "https://example.org/file"}],
        })).collect();
        let releases = game_releases_with(&json!(list), Some(asset), None);
        assert_eq!(releases.len(), 2);
        for tag in &tags[..5] {
            assert!(by_tag(&releases, tag).is_none());
        }
        for tag in &tags[5..] {
            let release = by_tag(&releases, tag).unwrap();
            assert_eq!(release.asset, Some((crate::signed::asset_url(tag, asset), 5)));
        }
        assert!(crate::backend::compare_versions("helium-26.10", "helium-26.4").is_gt());
        assert_eq!(crate::nightly::stable_builds(&releases).len(), 2);
    }
}

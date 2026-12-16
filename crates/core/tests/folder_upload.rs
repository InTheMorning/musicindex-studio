//! The public folder path keeps each subfolder.

use studio_core::collection::Collection;
use studio_core::connector::LocalFolder;
use studio_core::inventory::Hosts;

#[test]
fn a_public_folder_path_keeps_each_subfolder() {
    let target = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target");
    let folder = tempfile::tempdir_in(target).unwrap();
    let mut collection = Collection::open(&folder.path().join("collection.sqlite")).unwrap();
    let connector = LocalFolder::new(
        folder.path().join("site"),
        Some("https://example.com/music/".into()),
    );
    let id = collection
        .add_connector("local", "Site", &connector.config(), None)
        .unwrap();
    let feed = collection
        .add_feed(
            Some("https://example.com/music/a/a.xml"),
            Some((id, "a/a.xml")),
        )
        .unwrap();
    let mut hosts = Hosts::new();
    hosts.insert(id, Box::new(connector));
    let destination = studio_core::manual_upload::folder_destination(&collection, &hosts, feed)
        .unwrap()
        .unwrap();
    assert_eq!(destination.path, "a/a.xml");
    assert_eq!(destination.address, "https://example.com/music/a/a.xml");
}

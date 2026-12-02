//! Mock Host acceptance tests for the connector template.
//!
//! These tests run on the host (`cargo test`) against the real, freshly built
//! Wasm Component via the SDK Test API. `relune-plugin test` wires
//! `RELUNE_PLUGIN_COMPONENT` automatically; run this file directly only after a
//! build with that variable exported.

use relune_plugin_sdk::testing::connector::{
    ConnectorError, ContentReadRequest, HostErrorCode, OriginalTarget, ScanMode, ScanProgress,
    ScanRequest,
};
use relune_plugin_sdk::testing::{
    ComponentUnderTest, DirectoryCall, DirectoryEntry, DirectoryOrigin, MockHost, PluginLogEntry,
    PluginLogLevel, PluginTestRuntime,
};

fn runtime_and_connector() -> (
    PluginTestRuntime,
    relune_plugin_sdk::testing::ConnectorComponent,
) {
    let runtime = PluginTestRuntime::new().expect("test runtime");
    let component = ComponentUnderTest::from_env().expect("RELUNE_PLUGIN_COMPONENT");
    let connector = runtime.load_connector(&component).expect("load connector");
    (runtime, connector)
}

fn scan_request(config: &str, resume_cursor: Option<String>) -> ScanRequest {
    ScanRequest {
        config_json: config.to_owned(),
        last_successful_at_epoch_ms: None,
        successful_sync_token: None,
        resume_cursor,
    }
}

fn read_request(carrier_uri: &str, max_bytes: u64) -> ContentReadRequest {
    ContentReadRequest {
        config_json: "{}".to_owned(),
        carrier_uri: carrier_uri.to_owned(),
        max_bytes,
    }
}

fn three_files() -> DirectoryOrigin {
    DirectoryOrigin::new()
        .with_entry(DirectoryEntry::file("a.txt", "a.txt", b"alpha".to_vec()))
        .with_entry(DirectoryEntry::file("b.txt", "b.txt", b"beta".to_vec()))
        .with_entry(DirectoryEntry::directory("sub", "sub"))
}

#[test]
fn fingerprint_is_deterministic_over_the_real_component() {
    let (_runtime, connector) = runtime_and_connector();
    let host = MockHost::new();
    let first = connector
        .implementation_fingerprint(&host)
        .expect("call")
        .expect("fingerprint");
    let second = connector
        .implementation_fingerprint(&host)
        .expect("call")
        .expect("fingerprint");
    assert_eq!(first, second);
}

#[test]
fn scan_pages_a_large_directory_through_the_host_cursor() {
    let (_runtime, connector) = runtime_and_connector();
    let host = MockHost::new();
    // 65 entries with the template's SCAN_PAGE_SIZE (64) force real pagination.
    let mut origin = DirectoryOrigin::new();
    for index in 0..65 {
        let id = format!("f{index:03}");
        origin = origin.with_entry(DirectoryEntry::file(&id, &id, b"x".to_vec()));
    }
    host.register_directory_origin("source", origin);

    let page = connector
        .scan(&host, &scan_request("{}", None))
        .expect("call")
        .expect("first page");
    assert_eq!(page.entries.len(), 64);
    assert_eq!(page.entries[0].uri, "source://f000");
    assert_eq!(page.entries[0].name, "f000");
    assert!(!page.entries[0].is_directory);
    assert!(matches!(page.mode, ScanMode::Snapshot));
    let ScanProgress::More(cursor) = page.progress else {
        panic!("first page must carry a cursor for the next scan")
    };
    assert!(matches!(
        host.logs().first(),
        Some(PluginLogEntry {
            level: PluginLogLevel::Debug,
            ..
        })
    ));

    let final_page = connector
        .scan(&host, &scan_request("{}", Some(cursor)))
        .expect("call")
        .expect("final page");
    assert_eq!(final_page.entries.len(), 1);
    assert_eq!(final_page.entries[0].uri, "source://f064");
    assert!(matches!(final_page.mode, ScanMode::Snapshot));
    assert!(
        matches!(final_page.progress, ScanProgress::Complete),
        "second page must complete the scan"
    );

    let calls = host.directory_calls();
    assert_eq!(
        calls.first(),
        Some(&DirectoryCall::Open {
            source_id: "source".to_owned(),
        })
    );
    let list_calls = calls
        .iter()
        .filter(|call| matches!(call, DirectoryCall::ListEntries { .. }))
        .count();
    assert_eq!(list_calls, 2, "one host page per scan call");
}

#[test]
fn read_content_streams_the_whole_file_in_bounded_directory_reads() {
    let (_runtime, connector) = runtime_and_connector();
    let host = MockHost::new();
    let limit = relune_plugin_sdk::testing::MAX_DIRECTORY_CHUNK_BYTES;
    let bytes: Vec<u8> = (0..limit + 17).map(|i| (i % 251) as u8).collect();
    host.register_directory_origin(
        "source",
        DirectoryOrigin::new().with_entry(DirectoryEntry::file("file", "file", bytes.clone())),
    );
    let result = connector
        .read_content(&host, &read_request("source://file", bytes.len() as u64))
        .expect("call")
        .expect("full file at exact budget");
    assert_eq!(result, bytes);
    let reads: Vec<_> = host
        .directory_calls()
        .into_iter()
        .filter_map(|call| match call {
            DirectoryCall::Read {
                offset, max_bytes, ..
            } => Some((offset, max_bytes)),
            _ => None,
        })
        .collect();
    assert_eq!(reads, [(0, limit), (u64::from(limit), 17)]);
    assert!(matches!(
        connector
            .read_content(&host, &read_request("source://file", u64::from(limit)))
            .expect("call"),
        Err(ConnectorError::ResourceLimit)
    ));
}

#[test]
fn zero_budget_accepts_only_an_empty_file() {
    let (_runtime, connector) = runtime_and_connector();
    let host = MockHost::new();
    host.register_directory_origin(
        "source",
        three_files().with_entry(DirectoryEntry::file("empty", "empty", Vec::new())),
    );
    assert!(
        connector
            .read_content(&host, &read_request("source://empty", 0))
            .expect("call")
            .expect("empty file")
            .is_empty()
    );
    assert!(matches!(
        connector
            .read_content(&host, &read_request("source://a.txt", 0))
            .expect("call"),
        Err(ConnectorError::ResourceLimit)
    ));
}

#[test]
fn rescan_with_a_baseline_remains_an_authoritative_snapshot() {
    let (_runtime, connector) = runtime_and_connector();
    let host = MockHost::new();
    host.register_directory_origin("source", three_files());
    let first = connector
        .scan(&host, &scan_request("{}", None))
        .expect("call")
        .expect("initial snapshot");
    assert_eq!(first.entries.len(), 3);

    host.register_directory_origin(
        "source",
        DirectoryOrigin::new().with_entry(DirectoryEntry::file(
            "a.txt",
            "a.txt",
            b"alpha".to_vec(),
        )),
    );
    let mut request = scan_request("{}", None);
    request.last_successful_at_epoch_ms = Some(1);
    request.successful_sync_token = Some("previous-baseline".to_owned());
    let rescan = connector
        .scan(&host, &request)
        .expect("call")
        .expect("rescan");
    assert!(matches!(rescan.mode, ScanMode::Snapshot));
    assert!(matches!(rescan.progress, ScanProgress::Complete));
    assert_eq!(rescan.entries.len(), 1);
    assert_eq!(rescan.entries[0].uri, "source://a.txt");
    assert_eq!(rescan.entries[0].fingerprint, first.entries[0].fingerprint);
}

#[test]
fn entry_fingerprints_track_metadata_changes() {
    let (_runtime, connector) = runtime_and_connector();
    let host = MockHost::new();
    host.register_directory_origin("source", three_files());
    let before = connector
        .scan(&host, &scan_request("{}", None))
        .expect("call")
        .expect("snapshot");
    host.register_directory_origin(
        "source",
        DirectoryOrigin::new().with_entry(DirectoryEntry::file(
            "a.txt",
            "a.txt",
            b"longer".to_vec(),
        )),
    );
    let after = connector
        .scan(&host, &scan_request("{}", None))
        .expect("call")
        .expect("snapshot");
    assert_ne!(before.entries[0].fingerprint, after.entries[0].fingerprint);
}

#[test]
fn unauthorized_and_malformed_reads_fail_structurally() {
    let (_runtime, connector) = runtime_and_connector();

    // No origin registered: the Mock Host denies the capability up front.
    let denied = MockHost::new();
    match connector
        .scan(&denied, &scan_request("{}", None))
        .expect("call")
        .expect_err("unconfigured origin must be denied")
    {
        ConnectorError::Host(error) => {
            assert_eq!(error.code, HostErrorCode::Denied);
            assert!(!error.retryable);
        }
        other => panic!("expected structured denied, got {other:?}"),
    }

    // Registered origin, but a carrier URI without the plugin's prefix.
    let host = MockHost::new();
    host.register_directory_origin("source", three_files());
    for uri in ["wrong://a.txt", "source://"] {
        match connector
            .read_content(&host, &read_request(uri, 10))
            .expect("call")
            .expect_err("foreign or empty carrier URI must be invalid config")
        {
            ConnectorError::InvalidConfig => {}
            other => panic!("expected InvalidConfig, got {other:?}"),
        }
    }
}

#[test]
fn resolve_original_target_maps_plugin_carrier_uris() {
    let (_runtime, connector) = runtime_and_connector();

    let resolved = connector
        .resolve_original_target("{}", "source://a.txt", None)
        .expect("call")
        .expect("target");
    match resolved {
        Some(OriginalTarget::File(file)) => {
            assert_eq!(file.uri, "source://a.txt");
            assert_eq!(file.mime_type, None);
        }
        other => panic!("expected a file target, got {other:?}"),
    }

    let outside = connector
        .resolve_original_target("{}", "https://example.com/doc", None)
        .expect("call")
        .expect("no target");
    assert!(outside.is_none());

    let empty = connector
        .resolve_original_target("{}", "source://", None)
        .expect("call")
        .expect("no target");
    assert!(empty.is_none());
}

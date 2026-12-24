use super::*;
use std::error::Error;

#[path = "../../../../../fixtures/phase1/untrusted_markdown.rs"]
mod markdown;

const CHILD: &str = "worker::tests::untrusted::encrypted_markdown_child";
const GUARD: &str = "RADISHMEMORY_SF18_CHILD";

pub(super) fn check_isolated_worker() {
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            CHILD,
            "--ignored",
            "--nocapture",
            "--color",
            "never",
            "--test-threads=1",
        ])
        .env(GUARD, "1")
        .output()
        .unwrap();
    // A renamed or filtered-out child also exits successfully. Require its
    // named completion and only the expected libtest output, never echo bytes.
    assert!(output.status.success(), "isolated worker failed");
    assert!(output.stderr.is_empty(), "unexpected worker stderr");
    let stdout = std::str::from_utf8(&output.stdout).expect("non-text worker output");
    let mut lines = stdout.lines().filter(|line| !line.is_empty());
    assert!(lines.next() == Some("running 1 test"));
    assert!(lines.next() == Some(format!("test {CHILD} ... ok").as_str()));
    let summary = lines
        .next()
        .unwrap()
        .strip_prefix("test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; ")
        .unwrap();
    let (filtered, elapsed) = summary.split_once(" filtered out; finished in ").unwrap();
    assert!(filtered.parse::<usize>().is_ok());
    assert!(
        elapsed
            .strip_suffix('s')
            .unwrap()
            .parse::<f64>()
            .unwrap()
            .is_finite()
    );
    assert!(lines.next().is_none(), "unexpected worker stdout");
}

#[test]
#[ignore = "isolated logging policy, invoked only by the SF18 parent"]
fn encrypted_markdown_child() {
    assert_eq!(std::env::var(GUARD).as_deref(), Ok("1"));
    crate::logging::install().unwrap();
    let fixture = Fixture::new();
    let sample = markdown::Sample::new();
    let check = |text: &str| sample.assert_redacted(&fixture.root, text);
    let mut engine = fixture.engine();
    ready(&mut engine);
    let imported = ok(engine.execute(Command::Import(
        fixture.named_input(markdown::NAME, &sample.body),
    )));
    assert!(imported.encrypted && imported.refresh_error.is_none());
    check(imported.message.as_deref().unwrap());
    let view = imported.view.unwrap();
    assert_eq!(view.sources().len(), 1);
    let source = view.selected_source_id().unwrap();
    assert!(view.question().is_none());
    sample.assert_no_connection();
    drop(engine);

    fs::remove_file(fixture.root.join("input").join(markdown::NAME)).unwrap();
    let mut engine = fixture.engine();
    let reopened = ok(engine.execute(Command::OpenEncrypted));
    assert!(reopened.view.unwrap().selected_source_id() == Some(source));
    let searched = ok(engine.execute(Command::Search(markdown::QUERY.into())));
    let results = searched.view.unwrap();
    assert!(results.question().is_none());
    let [hit] = results.search_results() else {
        panic!("expected one source")
    };
    assert!(hit.source_id() == source && hit.content().as_str() == sample.body);
    check(&format!("{hit:?}"));
    let read = ok(engine.execute(Command::ReadOriginal { edit: false }));
    assert!(read.original.unwrap().params().content.as_str() == sample.body);
    sample.assert_no_connection();

    fixture
        .provider
        .fail_key_access(Some(SourceVaultErrorCode::KeyStoreDenied));
    let denied = engine.execute(Command::ReadOriginal { edit: false });
    assert!(denied.original.is_none() && denied.view.is_none());
    let error = denied.error.unwrap();
    assert!(error.source().is_none());
    assert!(error.to_string() == "local library operation failed");
    let failure = error.application_failure().unwrap();
    assert_eq!(failure.operation(), ApplicationOperation::GetSource);
    assert_eq!(
        failure.vault_code(),
        Some(SourceVaultErrorCode::KeyStoreDenied)
    );
    let debug = format!("{error:?}");
    check(&debug);
    assert!(
        debug
            == concat!(
                "DesktopError { code: LocalLibrary, reason: ApplicationFailed, retryable: false, ",
                "os_error_code: None, application: Some(ApplicationFailureSummary { operation: GetSource, ",
                "code: SourceVault, reason: SourceVaultFailure, retryable: false, vault_code: Some(KeyStoreDenied) }), ",
                "vault_database: None, plaintext_database: None }"
            )
    );
    sample.assert_no_connection();

    fixture.provider.fail_key_access(None);
    let refresh = ok(engine.execute(Command::Refresh));
    assert!(refresh.view.unwrap().selected_source_id() == Some(source));
    let deleted = ok(engine.execute(Command::Delete));
    assert!(deleted.refresh_error.is_none() && deleted.view.unwrap().sources().is_empty());
    if let Some(message) = deleted.message {
        check(&message);
    }
    let evidence = deleted.last_deletion.unwrap();
    evidence.verify_digest().unwrap();
    assert_eq!(
        evidence.params().overall_status,
        DeletionOverallStatus::Completed
    );
    check(&format!("{evidence:?}"));
    drop(engine);
    let mut engine = fixture.engine();
    let final_view = ok(engine.execute(Command::OpenEncrypted));
    assert!(
        final_view.deletion_requests.is_empty() && final_view.view.unwrap().sources().is_empty()
    );
    let Library::Encrypted { library, .. } = engine.controller().unwrap().backend() else {
        panic!("expected encrypted library");
    };
    let stored = library
        .get_deletion_evidence(&evidence.params().deletion_evidence_id)
        .unwrap();
    assert!(stored.as_ref() == Some(&evidence));
    check(&format!("{stored:?}"));
    assert_eq!(fixture.provider.key_creations(), 1);
    drop(engine);
    sample.assert_no_connection();
}

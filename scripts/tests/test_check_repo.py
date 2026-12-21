from __future__ import annotations

import importlib.util
import json
import tempfile
import unittest
from pathlib import Path


SCRIPT_PATH = Path(__file__).resolve().parents[1] / "check-repo.py"
SPEC = importlib.util.spec_from_file_location("check_repo", SCRIPT_PATH)
if SPEC is None or SPEC.loader is None:
    raise RuntimeError("unable to load check-repo.py")
CHECK_REPO = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(CHECK_REPO)


class DocumentationModeTests(unittest.TestCase):
    def test_docs_only_does_not_run_full_gate_or_accept_pr_range(self) -> None:
        import contextlib
        import io
        from unittest.mock import patch

        with patch("sys.argv", ["check-repo.py", "--docs-only", "--base-ref", "HEAD"]):
            with contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit) as exc:
                CHECK_REPO.parse_args()
            self.assertEqual(2, exc.exception.code)

        with (
            patch("sys.argv", ["check-repo.py", "--docs-only"]),
            patch.object(CHECK_REPO, "run_checker_tests") as full,
            patch.object(CHECK_REPO, "run_m0_fixture_check") as fixtures,
            patch.object(CHECK_REPO, "check_diff") as diff,
            patch.object(CHECK_REPO, "check_agent_contract") as guides,
            patch.object(
                CHECK_REPO,
                "check_doc_frontmatter",
                wraps=CHECK_REPO.check_doc_frontmatter,
            ) as frontmatter,
            contextlib.redirect_stdout(io.StringIO()) as output,
        ):
            self.assertEqual(0, CHECK_REPO.main())
            self.assertIn("documentation only", output.getvalue())
            guides.assert_called_once()
            frontmatter.assert_called_once()
            diff.assert_called_once()
            full.assert_not_called()
            fixtures.assert_not_called()


class ArchitectureMapChecks(unittest.TestCase):
    def test_rejects_broken_tree_dependency_and_evidence_links(self) -> None:
        with tempfile.TemporaryDirectory() as temp_dir:
            root = Path(temp_dir)
            path = root / CHECK_REPO.ARCHITECTURE_MAP
            path.parent.mkdir(parents=True)
            (path.parent / "evidence.md").write_text("# Evidence\n", encoding="utf-8")
            base = dict(title="Local", stage="M0", note="Local test", state="built", refs=["doc"], up=[])
            for changes, href, expected in (
                ({"parent": "child"}, "evidence.md", "cyclic parent"),
                ({"up": ["missing"]}, "evidence.md", "upstream references"),
                ({"refs": ["missing"]}, "evidence.md", "unknown evidence"),
                ({}, "missing.md", "broken repository evidence"),
            ):
                with self.subTest(expected=expected):
                    child = dict(base, id="child", parent="root")
                    child.update(changes)
                    data = dict(reviewed="2026-11-29", states={"built": ["已实现", "代码已落地"]},
                                nodes=[dict(base, id="root", parent=None), child],
                                sources={"doc": ["Evidence", href]})
                    path.write_text(
                        '<script type="application/json" id="map-data">' + json.dumps(data) + '</script>',
                        encoding="utf-8",
                    )
                    errors: list[str] = []
                    CHECK_REPO.check_architecture_map(root, errors)
                    self.assertEqual(1, len(errors))
                    self.assertIn(expected, errors[0])


class MarkdownLinkChecks(unittest.TestCase):
    def test_accepts_existing_relative_and_external_links(self) -> None:
        with tempfile.TemporaryDirectory() as temp_dir:
            root = Path(temp_dir)
            target = root / "target.md"
            source = root / "README.md"
            target.write_text("# Target\n", encoding="utf-8")
            source.write_text(
                "[local](target.md) [external](https://example.com)\n",
                encoding="utf-8",
            )
            errors: list[str] = []

            CHECK_REPO.check_markdown_links(root, [source, target], errors)

            self.assertEqual([], errors)

    def test_rejects_missing_relative_link(self) -> None:
        with tempfile.TemporaryDirectory() as temp_dir:
            root = Path(temp_dir)
            source = root / "README.md"
            source.write_text("[missing](docs/missing.md)\n", encoding="utf-8")
            errors: list[str] = []

            CHECK_REPO.check_markdown_links(root, [source], errors)

            self.assertEqual(
                ["broken relative link: README.md -> docs/missing.md"],
                errors,
            )

    def test_rejects_link_escaping_repository(self) -> None:
        with tempfile.TemporaryDirectory() as temp_dir:
            root = Path(temp_dir)
            source = root / "README.md"
            source.write_text("[outside](../outside.md)\n", encoding="utf-8")
            errors: list[str] = []

            CHECK_REPO.check_markdown_links(root, [source], errors)

            self.assertEqual(
                ["relative link escapes repository: README.md -> ../outside.md"],
                errors,
            )


class TextAndDataSafetyChecks(unittest.TestCase):
    def test_rejects_crlf_and_trailing_whitespace(self) -> None:
        with tempfile.TemporaryDirectory() as temp_dir:
            root = Path(temp_dir)
            source = root / "sample.py"
            source.write_bytes(b"value = 1 \r\n")
            errors: list[str] = []

            CHECK_REPO.check_text_files(root, [source], errors)

            self.assertIn("text file must use LF line endings: sample.py", errors)
            self.assertIn("trailing whitespace: sample.py:1", errors)

    def test_rejects_blank_line_at_eof(self) -> None:
        with tempfile.TemporaryDirectory() as temp_dir:
            root = Path(temp_dir)
            source = root / "sample.md"
            source.write_text("content\n\n", encoding="utf-8")
            errors: list[str] = []

            CHECK_REPO.check_text_files(root, [source], errors)

            self.assertEqual(
                ["text file has a blank line at EOF: sample.md"],
                errors,
            )

    def test_rejects_personal_memory_root(self) -> None:
        with tempfile.TemporaryDirectory() as temp_dir:
            root = Path(temp_dir)
            source = root / "vault" / "profile.json"
            source.parent.mkdir()
            source.write_text("{}\n", encoding="utf-8")
            errors: list[str] = []

            CHECK_REPO.check_paths_sizes_and_safety(root, [source], errors)

            self.assertEqual(
                ["personal-memory or local-data path must not be committed: vault/profile.json"],
                errors,
            )

    def test_allows_environment_example(self) -> None:
        with tempfile.TemporaryDirectory() as temp_dir:
            root = Path(temp_dir)
            source = root / ".env.example"
            source.write_text("PROVIDER_KEY=replace-me\n", encoding="utf-8")
            errors: list[str] = []

            CHECK_REPO.check_paths_sizes_and_safety(root, [source], errors)

            self.assertEqual([], errors)

    def test_rejects_key_file_even_outside_ignored_path(self) -> None:
        with tempfile.TemporaryDirectory() as temp_dir:
            root = Path(temp_dir)
            source = root / "fixtures" / "device.key"
            source.parent.mkdir()
            source.write_text("synthetic\n", encoding="utf-8")
            errors: list[str] = []

            CHECK_REPO.check_paths_sizes_and_safety(root, [source], errors)

            self.assertEqual(
                ["sensitive key or local database file must not be committed: fixtures/device.key"],
                errors,
            )

    def test_rejects_database_sidecar_when_forced_into_git(self) -> None:
        with tempfile.TemporaryDirectory() as temp_dir:
            root = Path(temp_dir)
            source = root / "fixtures" / "memory.db-wal"
            source.parent.mkdir()
            source.write_bytes(b"synthetic")
            errors: list[str] = []

            CHECK_REPO.check_paths_sizes_and_safety(root, [source], errors)

            self.assertEqual(
                ["sensitive key or local database file must not be committed: fixtures/memory.db-wal"],
                errors,
            )


class GovernanceContractChecks(unittest.TestCase):
    def test_commit_subject_contract(self) -> None:
        self.assertTrue(CHECK_REPO.is_allowed_commit_subject("docs(memory): clarify states"))
        self.assertTrue(
            CHECK_REPO.is_allowed_commit_subject("Merge pull request #12 from proposal")
        )
        self.assertFalse(CHECK_REPO.is_allowed_commit_subject("update policy"))

    def test_required_file_contract_reports_missing_file(self) -> None:
        with tempfile.TemporaryDirectory() as temp_dir:
            errors: list[str] = []

            CHECK_REPO.check_required_files(Path(temp_dir), errors)

            self.assertIn("missing required file: SECURITY.md", errors)
            self.assertIn("missing required file: docs/STANDARDS.md", errors)

    def test_rust_workspace_contract_rejects_an_unreviewed_package(self) -> None:
        with tempfile.TemporaryDirectory() as temp_dir:
            root = Path(temp_dir)
            target = root / "crates/extra/Cargo.toml"
            target.parent.mkdir(parents=True)
            target.write_text(
                '[package]\nname = "extra"\nversion = "0.1.0"\n',
                encoding="utf-8",
            )
            errors: list[str] = []

            CHECK_REPO.check_rust_workspace_contract(root, errors)

            self.assertTrue(
                any(
                    error.startswith(
                        "Rust workspace must contain only the reviewed root, M0, Phase 1 library, application, and desktop manifests"
                    )
                    for error in errors
                )
            )

    def test_rust_workspace_contract_rejects_default_acceptance_timing(self) -> None:
        for name in (
            "crates/radishmemory-sqlite/Cargo.toml",
            "crates/radishmemory-source-vault/Cargo.toml",
        ):
            with self.subTest(manifest=name), tempfile.TemporaryDirectory() as temp_dir:
                root = Path(temp_dir)
                target = root / name
                target.parent.mkdir(parents=True)
                target.write_text(
                    CHECK_REPO.EXPECTED_CARGO_MANIFESTS[name].replace(
                        "[features]\n",
                        '[features]\ndefault = ["acceptance-test-support"]\n',
                    ),
                    encoding="utf-8",
                )
                errors: list[str] = []

                CHECK_REPO.check_rust_workspace_contract(root, errors)

                self.assertIn(
                    f"Rust workspace manifest differs from the reviewed implementation contract: {name}",
                    errors,
                )

    def test_rust_workspace_contract_rejects_a_floating_toolchain(self) -> None:
        with tempfile.TemporaryDirectory() as temp_dir:
            root = Path(temp_dir)
            target = root / "rust-toolchain.toml"
            target.write_text(
                '[toolchain]\nchannel = "stable"\n',
                encoding="utf-8",
            )
            errors: list[str] = []

            CHECK_REPO.check_rust_workspace_contract(root, errors)

            self.assertIn(
                "rust-toolchain.toml must pin Rust 1.96.0 with the minimal profile, clippy, and rustfmt",
                errors,
            )

    def test_rust_workspace_contract_rejects_unreviewed_lock_package(self) -> None:
        with tempfile.TemporaryDirectory() as temp_dir:
            root = Path(temp_dir)
            for name, content in CHECK_REPO.EXPECTED_CARGO_MANIFESTS.items():
                target = root / name
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_text(content, encoding="utf-8")
            lock_text = (CHECK_REPO.REPO_ROOT / "Cargo.lock").read_text(encoding="utf-8")
            (root / "Cargo.lock").write_text(
                lock_text
                + '\n[[package]]\nname = "unreviewed"\nversion = "1.0.0"\n'
                + f'source = "{CHECK_REPO.CRATES_IO_SOURCE}"\n'
                + 'checksum = "'
                + "0" * 64
                + '"\n',
                encoding="utf-8",
            )
            errors: list[str] = []

            CHECK_REPO.check_rust_workspace_contract(root, errors)

            self.assertIn(
                "Cargo.lock differs from the reviewed dependency set",
                errors,
            )

    def test_rust_workspace_contract_rejects_reviewed_package_checksum_drift(self) -> None:
        with tempfile.TemporaryDirectory() as temp_dir:
            root = Path(temp_dir)
            for name, content in CHECK_REPO.EXPECTED_CARGO_MANIFESTS.items():
                target = root / name
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_text(content, encoding="utf-8")
            lock_text = (CHECK_REPO.REPO_ROOT / "Cargo.lock").read_text(encoding="utf-8")
            prefix = 'checksum = "'
            start = lock_text.index(prefix) + len(prefix)
            end = lock_text.index('"', start)
            replacement = "0" * (end - start)
            self.assertNotEqual(lock_text[start:end], replacement)
            (root / "Cargo.lock").write_text(
                lock_text[:start] + replacement + lock_text[end:],
                encoding="utf-8",
            )
            errors: list[str] = []

            CHECK_REPO.check_rust_workspace_contract(root, errors)

            self.assertIn(
                "Cargo.lock differs from the reviewed dependency set",
                errors,
            )

    def test_claude_entry_must_be_standard_pointer(self) -> None:
        with tempfile.TemporaryDirectory() as temp_dir:
            root = Path(temp_dir)
            (root / "AGENTS.md").write_text("one\n", encoding="utf-8")
            (root / "CLAUDE.md").write_text("two\n", encoding="utf-8")
            errors: list[str] = []

            CHECK_REPO.check_agent_contract(root, errors)

            self.assertIn(
                "CLAUDE.md must match the standard 3-line pointer to AGENTS.md",
                errors,
            )
            self.assertTrue(
                all(
                    not error.startswith("CLAUDE.md is missing startup contract")
                    for error in errors
                )
            )

    def test_agent_entry_budget_enforces_lines_and_bytes(self) -> None:
        with tempfile.TemporaryDirectory() as temp_dir:
            root = Path(temp_dir)
            agents = root / "AGENTS.md"
            agents.write_text("line\n" * CHECK_REPO.MAX_AGENT_LINES, encoding="utf-8")
            errors: list[str] = []
            CHECK_REPO.check_document_budgets(root, errors)
            self.assertEqual([], errors)

            agents.write_text("line\n" * (CHECK_REPO.MAX_AGENT_LINES + 1), encoding="utf-8")
            errors = []
            CHECK_REPO.check_document_budgets(root, errors)
            self.assertIn(
                f"AGENTS.md exceeds {CHECK_REPO.MAX_AGENT_LINES} line startup-entry limit",
                errors,
            )

            agents.write_text(("a" * 2049 + "\n") * 10, encoding="utf-8")
            errors = []
            CHECK_REPO.check_document_budgets(root, errors)
            self.assertIn(
                f"AGENTS.md exceeds {CHECK_REPO.MAX_AGENT_BYTES} byte startup-entry limit",
                errors,
            )

    def test_ruleset_requires_extra_approval_for_unattributed_changes(self) -> None:
        source = CHECK_REPO.REPO_ROOT / ".github/rulesets/master-protection.json"
        ruleset = json.loads(source.read_text(encoding="utf-8"))
        pull_request = next(
            rule for rule in ruleset["rules"] if rule["type"] == "pull_request"
        )
        pull_request["parameters"][
            "require_extra_approval_for_unattributed_changes"
        ] = False

        with tempfile.TemporaryDirectory() as temp_dir:
            root = Path(temp_dir)
            target = root / ".github/rulesets/master-protection.json"
            target.parent.mkdir(parents=True)
            target.write_text(json.dumps(ruleset), encoding="utf-8")
            errors: list[str] = []

            CHECK_REPO.check_ruleset_contract(root, errors)

            self.assertIn(
                "unattributed Copilot changes must require extra approval",
                errors,
            )

    def test_workflow_contract_requires_windows_rust_quality(self) -> None:
        source = CHECK_REPO.REPO_ROOT / ".github/workflows/pr-check.yml"
        workflow = source.read_text(encoding="utf-8").replace(
            "          - platform: Windows\n            os: windows-latest\n",
            "",
        )

        with tempfile.TemporaryDirectory() as temp_dir:
            root = Path(temp_dir)
            target = root / ".github/workflows/pr-check.yml"
            target.parent.mkdir(parents=True)
            target.write_text(workflow, encoding="utf-8")
            errors: list[str] = []

            CHECK_REPO.check_workflow_contract(root, errors)

            self.assertIn(
                "PR workflow is missing contract fragment: - platform: Windows\n            os: windows-latest",
                errors,
            )

    def test_workflow_contract_keeps_all_test_partitions(self) -> None:
        source = CHECK_REPO.REPO_ROOT / ".github/workflows/pr-check.yml"
        original = source.read_text(encoding="utf-8")
        fragments = (
            "        platform: [Linux, Windows]",
            "        test_scope: [remaining-workspace, application-and-vault]",
            "          - platform: Windows\n            test_scope: desktop\n            os: windows-latest",
            "exclude_args=(--exclude radishmemory-application --exclude radishmemory-source-vault)",
            'if [[ "${RUNNER_OS}" == "Windows" ]]; then',
            "exclude_args+=(--exclude radishmemory-desktop)",
            'cargo test --workspace "${exclude_args[@]}" --all-targets --all-features --locked',
            "cargo test --package radishmemory-application --package radishmemory-source-vault --all-targets --all-features --locked",
            "cargo test --package radishmemory-desktop --all-targets --all-features --locked",
        )
        for fragment in fragments:
            with self.subTest(fragment=fragment), tempfile.TemporaryDirectory() as temp_dir:
                self.assertIn(fragment, original)
                root = Path(temp_dir)
                target = root / ".github/workflows/pr-check.yml"
                target.parent.mkdir(parents=True)
                target.write_text(original.replace(fragment, ""), encoding="utf-8")
                errors: list[str] = []
                CHECK_REPO.check_workflow_contract(root, errors)
                self.assertTrue(any("missing contract fragment" in error for error in errors))

    def test_m0_contract_reports_missing_fragment(self) -> None:
        with tempfile.TemporaryDirectory() as temp_dir:
            root = Path(temp_dir)
            target = root / "docs/adr/0002-m0-local-memory-loop.md"
            target.parent.mkdir(parents=True)
            target.write_text("# M0 Local Memory Loop\n", encoding="utf-8")
            errors: list[str] = []

            CHECK_REPO.check_m0_contract(root, errors)

            self.assertIn(
                "docs/adr/0002-m0-local-memory-loop.md is missing M0 contract fragment: SourceArtifact",
                errors,
            )

    def test_m0_schema_contract_reports_missing_fragment(self) -> None:
        with tempfile.TemporaryDirectory() as temp_dir:
            root = Path(temp_dir)
            target = root / "docs/schema/m0-canonical-schema.md"
            target.parent.mkdir(parents=True)
            target.write_text("# M0 Canonical Schema\n", encoding="utf-8")
            errors: list[str] = []

            CHECK_REPO.check_m0_schema_contract(root, errors)

            self.assertIn(
                "docs/schema/m0-canonical-schema.md is missing M0 schema contract fragment: radishmemory.m0/1",
                errors,
            )

    def test_m0_fixture_contract_reports_missing_fragment(self) -> None:
        with tempfile.TemporaryDirectory() as temp_dir:
            root = Path(temp_dir)
            target = root / "docs/evaluation/m0-fixture-contract.md"
            target.parent.mkdir(parents=True)
            target.write_text("# M0 Fixture Contract\n", encoding="utf-8")
            errors: list[str] = []

            CHECK_REPO.check_m0_fixture_contract(root, errors)

            self.assertIn(
                "docs/evaluation/m0-fixture-contract.md is missing M0 fixture contract fragment: radishmemory.m0-fixture/1",
                errors,
            )

    def test_sync_trust_contract_reports_missing_fragment(self) -> None:
        with tempfile.TemporaryDirectory() as temp_dir:
            root = Path(temp_dir)
            target = root / "docs/adr/0003-zero-knowledge-sync-first.md"
            target.parent.mkdir(parents=True)
            target.write_text("# Sync trust\n", encoding="utf-8")
            errors: list[str] = []

            CHECK_REPO.check_sync_trust_contract(root, errors)

            self.assertIn(
                "docs/adr/0003-zero-knowledge-sync-first.md is missing sync trust contract fragment: 模式 B：零知识同步服务",
                errors,
            )

    def test_radishmind_entry_contract_reports_missing_fragment(self) -> None:
        with tempfile.TemporaryDirectory() as temp_dir:
            root = Path(temp_dir)
            target = root / "docs/adr/0004-radishmind-optional-gateway-entry.md"
            target.parent.mkdir(parents=True)
            target.write_text("# Gateway entry\n", encoding="utf-8")
            errors: list[str] = []

            CHECK_REPO.check_radishmind_entry_contract(root, errors)

            self.assertIn(
                "docs/adr/0004-radishmind-optional-gateway-entry.md is missing RadishMind entry contract fragment: 首次接入只使用模型网关能力",
                errors,
            )

    def test_implementation_stack_contract_reports_missing_fragment(self) -> None:
        with tempfile.TemporaryDirectory() as temp_dir:
            root = Path(temp_dir)
            target = root / "docs/adr/0005-m0-implementation-stack.md"
            target.parent.mkdir(parents=True)
            target.write_text("# M0 stack\n", encoding="utf-8")
            errors: list[str] = []

            CHECK_REPO.check_implementation_stack_contract(root, errors)

            self.assertIn(
                "docs/adr/0005-m0-implementation-stack.md is missing implementation stack contract fragment: Rust 2024 edition",
                errors,
            )

    def test_implementation_history_is_checked_in_archive(self) -> None:
        with tempfile.TemporaryDirectory() as temp_dir:
            root = Path(temp_dir)
            for name in (
                "README.md",
                "docs/status/current.md",
                "docs/status/2026-09-03-baseline.md",
            ):
                target = root / name
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_bytes((CHECK_REPO.REPO_ROOT / name).read_bytes())
            errors: list[str] = []
            CHECK_REPO.check_implementation_stack_contract(root, errors)
            self.assertEqual([], errors)

            archive = root / "docs/status/2026-09-03-baseline.md"
            fragment = "`M0-I01` 已建立且仅建立上述三个可编译 package"
            archive.write_text(
                archive.read_text(encoding="utf-8").replace(fragment, ""),
                encoding="utf-8",
            )
            CHECK_REPO.check_implementation_stack_contract(root, errors)
            self.assertIn(
                "docs/status/2026-09-03-baseline.md is missing implementation "
                f"stack contract fragment: {fragment}",
                errors,
            )

    def test_live_contract_accepts_rewording_but_requires_evidence_and_storage(self) -> None:
        with tempfile.TemporaryDirectory() as temp_dir:
            root = Path(temp_dir)
            current = root / "docs/status/current.md"
            current.parent.mkdir(parents=True)
            baseline = "docs/status/2026-09-03-baseline.md"
            (root / baseline).write_bytes((CHECK_REPO.REPO_ROOT / baseline).read_bytes())
            original = (CHECK_REPO.REPO_ROOT / "docs/status/current.md").read_text(encoding="utf-8")
            current.write_text(original.replace("M0 字段级 canonical schema", "字段结构"), encoding="utf-8")
            errors: list[str] = []
            CHECK_REPO.check_current_status(root, errors)
            CHECK_REPO.check_m0_contract(root, errors)
            self.assertEqual([], errors)

            for old, new, expected in (
                ("../adr/0008-phase1-encrypted-source-vault.md", "wrong.md", "evidence link"),
                ("## 当前停止线", "## 其他", "populated section"),
                ("`SQLite v6 inline plaintext body`", "已加密", "默认桌面正文"),
                ("| FTS | 保存", "| FTS | 不保存", "FTS"),
                ("| FTS | 保存", "| FTS | 保存完整可读正文 |\n| FTS | 保存", "FTS"),
                ("| 跨 provenance 物理去重 | 禁止", "| 跨 provenance 物理去重 | 允许", "物理去重"),
                ("| 零知识同步 | 未实现 |", "<!-- | 零知识同步 | 未实现 | -->", "零知识同步"),
                ("仅可关闭的 Model Gateway", "默认接通", "RadishMind 首次接入"),
                ("、业务写回 |", " |", "首次接入排除项"),
                ("| 显式对象加密范围 |", "| 旧范围 |", "显式对象加密范围"),
            ):
                with self.subTest(old=old):
                    current.write_text(original.replace(old, new), encoding="utf-8")
                    errors = []
                    CHECK_REPO.check_current_status(root, errors)
                    self.assertTrue(any(expected in error for error in errors), errors)

    def test_phase1_file_entry_contract_reports_missing_fragment(self) -> None:
        with tempfile.TemporaryDirectory() as temp_dir:
            root = Path(temp_dir)
            target = root / "docs/adr/0006-phase1-text-markdown-file-entry.md"
            target.parent.mkdir(parents=True)
            target.write_text("# Phase 1 file entry\n", encoding="utf-8")
            errors: list[str] = []

            CHECK_REPO.check_phase1_file_entry_contract(root, errors)

            self.assertIn(
                "docs/adr/0006-phase1-text-markdown-file-entry.md is missing Phase 1 file entry contract fragment: radishmemory.phase1-file-entry/1",
                errors,
            )



class HostLoggingPolicyChecks(unittest.TestCase):
    def test_exact_policy_only_and_other_sources_still_reject_sinks(self) -> None:
        with tempfile.TemporaryDirectory() as temp_dir:
            root = Path(temp_dir)
            source = root / "apps/radishmemory-desktop/src/logging.rs"
            source.parent.mkdir(parents=True)
            source.write_bytes((SCRIPT_PATH.parent.parent / "apps/radishmemory-desktop/src/logging.rs").read_bytes())
            errors: list[str] = []
            CHECK_REPO.check_phase1_file_entry_contract(root, errors)
            self.assertEqual([], errors)
            source.write_text(source.read_text() + 'fn leak() { log::error!("unreviewed"); }\n')
            CHECK_REPO.check_phase1_file_entry_contract(root, errors)
            self.assertIn("desktop logging policy differs from the reviewed sink-free implementation", errors)
            other = source.with_name("unreviewed.rs")
            other.write_text('fn leak() { log::error!("unreviewed"); }\n')
            CHECK_REPO.check_phase1_file_entry_contract(root, errors)
            self.assertIn("Phase 1 source introduces an unreviewed diagnostic sink: apps/radishmemory-desktop/src/unreviewed.rs", errors)

class KeyReadObservationPolicyChecks(unittest.TestCase):
    def test_exact_reviewed_sources_pass(self) -> None:
        errors: list[str] = []
        CHECK_REPO.check_key_read_observation_policy(SCRIPT_PATH.parent.parent, errors)
        self.assertEqual([], errors)

    def test_each_changed_or_missing_source_is_rejected(self) -> None:
        names = CHECK_REPO.KEY_READ_OBSERVATION_SHA256
        for changed in names:
            for missing in (False, True):
                with self.subTest(changed=changed, missing=missing):
                    with tempfile.TemporaryDirectory() as temp_dir:
                        root = Path(temp_dir)
                        for name in names:
                            if name == changed and missing:
                                continue
                            target = root / name
                            target.parent.mkdir(parents=True, exist_ok=True)
                            source = (SCRIPT_PATH.parent.parent / name).read_bytes()
                            target.write_bytes(source + (b"// unreviewed change\n" if name == changed else b""))
                        errors: list[str] = []
                        CHECK_REPO.check_key_read_observation_policy(root, errors)
                        self.assertEqual(len(errors), 1)
                        self.assertIn(changed, errors[0])


class DocFrontmatterChecks(unittest.TestCase):
    def test_validates_controlled_frontmatter_and_ignores_unrelated_docs(self) -> None:
        with tempfile.TemporaryDirectory() as temp_dir:
            root = Path(temp_dir)
            docs_dir = root / "docs"
            docs_dir.mkdir(parents=True)

            valid_files = {
                docs_dir / "standards.md": "---\nmaintenance: normative\n---\n\n# Standards\n",
                docs_dir / "plan.md": "---\nmaintenance: living\nstatus: partial\nstatusNote: 等待上游确认\nauthority: reference\n---\n\n# Plan\n",
                docs_dir / "vitepress.md": "---\nlayout: home\ntitle: Demo\n---\n\n# Home\n",
                docs_dir / "plain.md": "# Plain\n",
                root / "README.md": "---\nmaintenance: invalid-outside-docs\n---\n\n# Root\n",
            }
            for path, content in valid_files.items():
                path.write_text(content, encoding="utf-8")

            errors: list[str] = []
            CHECK_REPO.check_doc_frontmatter(root, list(valid_files.keys()), errors)
            self.assertEqual([], errors)

            sample = docs_dir / "sample.md"
            for content, expected in (
                ("---\nmaintenance: active\n---\n", "invalid frontmatter maintenance"),
                ("---\nstatus: wip\n---\n", "invalid frontmatter status"),
                ("---\nstatus: partial\n---\n", "requires non-empty statusNote"),
                ("---\nstatus: blocked\nstatusNote: \"\"\n---\n", "requires non-empty statusNote"),
                ("---\nstatusNote: 缺少状态\n---\n", "statusNote requires status"),
                ("---\nauthority: canonical\n---\n", "invalid frontmatter authority"),
            ):
                with self.subTest(expected=expected):
                    sample.write_text(content, encoding="utf-8")
                    errors = []
                    CHECK_REPO.check_doc_frontmatter(root, [sample], errors)
                    self.assertTrue(
                        any(expected in error for error in errors),
                        errors,
                    )


if __name__ == "__main__":
    unittest.main()

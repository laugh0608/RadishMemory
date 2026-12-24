import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]


class AssetPrePushTests(unittest.TestCase):
    def setUp(self) -> None:
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.repo = Path(temp.name) / "work"
        self.repo.mkdir()
        self.remote = str(Path(temp.name) / "remote.git")
        self.git_env = {key: value for key, value in os.environ.items() if not key.startswith("GIT_")}
        self.git_env.update(GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_NOSYSTEM="1")
        self.git("init", "--bare", self.remote)
        self.git("init", "-b", "master")
        self.git("config", "user.name", "Fixture")
        self.git("config", "user.email", "fixture@example.invalid")
        self.git("config", "core.hooksPath", ".githooks")
        self.git("commit", "--allow-empty", "-m", "Initial master")
        self.git("switch", "-c", "dev")
        self.font = self.repo / "existing.otf"
        self.font.write_bytes(bytes(5 * 1024 * 1024 + 1))
        self.git("add", "existing.otf")
        self.git("commit", "-m", "Font predates the asset policy")
        self.git("push", self.remote, "dev")

        baseline = self.git("rev-parse", "HEAD").stdout.strip()
        assets = self.repo / ".radish-assets"
        assets.mkdir()
        shutil.copy2(ROOT / ".radish-assets/check.sh", assets)
        (assets / "policy.tsv").write_bytes(f"version\t1.0.1\nbaseline\t{baseline}\n".encode())
        sizes = self.repo / ".radish-size"
        sizes.mkdir()
        shutil.copy2(ROOT / ".radish-size/check.sh", sizes)
        (sizes / "policy.tsv").write_bytes(f"version\t1.0.0\nbaseline\t{baseline}\n".encode())
        hooks = self.repo / ".githooks"
        hooks.mkdir()
        shutil.copy2(ROOT / ".githooks/pre-push", hooks)

    def git(self, *args: str, check: bool = True) -> subprocess.CompletedProcess[str]:
        result = subprocess.run(
            ["git", *args], cwd=self.repo, capture_output=True, text=True,
            env=self.git_env,
        )
        if check:
            self.assertEqual(0, result.returncode, result.stderr)
        return result

    def test_fast_forward_dev_to_merge_inheriting_font_from_dev(self) -> None:
        self.git("switch", "master")
        (self.repo / "release.txt").write_text("Stable release\n", encoding="utf-8")
        self.git("add", "release.txt")
        self.git("commit", "-m", "Master also has an independent change")
        self.git("merge", "--no-ff", "dev", "-m", "Merge dev into master")
        self.git("switch", "dev")
        self.git("merge", "--ff-only", "master")
        self.git("push", self.remote, "dev")
        self.assertEqual(
            self.git("rev-parse", "master").stdout,
            self.git("--git-dir", self.remote, "rev-parse", "dev").stdout,
        )

    def test_rejects_new_content_and_new_path_in_merge_result(self) -> None:
        self.git("switch", "master")
        self.git("merge", "--no-ff", "--no-commit", "dev")
        shutil.copyfile(self.font, self.repo / "copied.otf")
        with self.font.open("ab") as font:
            font.write(b"changed")
        self.git("add", "existing.otf", "copied.otf")
        self.git("commit", "-m", "Change font and add copy while merging")
        push = self.git("push", self.remote, "HEAD:refs/heads/dev", check=False)
        self.assertNotEqual(push.returncode, 0)
        for path in ("existing.otf", "copied.otf"):
            self.assertIn(f"Binary needs an exception {path}", push.stderr)

    def test_rejects_new_asset_even_if_removed_before_merge(self) -> None:
        self.git("switch", "-c", "topic")
        shutil.copyfile(self.font, self.repo / "temporary.otf")
        self.git("add", "temporary.otf")
        self.git("commit", "-m", "Introduce oversized asset")
        self.git("rm", "temporary.otf")
        self.git("commit", "-m", "Remove asset")
        self.git("switch", "dev")
        self.git("merge", "--no-ff", "topic", "-m", "Merge topic into dev")
        push = self.git("push", self.remote, "dev", check=False)
        self.assertNotEqual(push.returncode, 0)
        self.assertIn("Binary needs an exception temporary.otf", push.stderr)

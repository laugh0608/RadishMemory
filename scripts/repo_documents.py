"""Static checks for repository links, indexes and documented test selectors."""

from __future__ import annotations

import html
import re
import tomllib
import unicodedata
from collections.abc import Iterable, Iterator
from pathlib import Path
from urllib.parse import unquote


MARKDOWN_LINK = re.compile(r"!?\[[^\]\n]*\]\(([^)\s]+)(?:\s+['\"][^'\"]*['\"])?\)")
FENCE = re.compile(r"^ {0,3}(`{3,}|~{3,})(.*)$")
INLINE_CODE = re.compile(r"(?<!`)(`+)(?!`)(.+?)(?<!`)\1(?!`)")
EXPLICIT_ID = re.compile(
    r"""<(?:a|span|h[1-6])\b[^>]*?\s(?:id|name)\s*=\s*["']([^"']+)["']""",
    re.IGNORECASE,
)
INDEX_DIRS = ("adr", "implementation", "evaluation", "evaluation/records", "status")
REPLAY = "docs/evaluation/replay.md"


def markdown_lines(text: str) -> Iterator[tuple[int, bool, str]]:
    """Yield source line numbers, fence status and text for our Markdown files."""
    fence = ""
    for number, line in enumerate(text.splitlines(), 1):
        match = FENCE.match(line)
        if match and not fence:
            fence = match[1]
        elif match and match[1].startswith(fence) and not match[2].strip():
            fence = ""
        else:
            yield number, bool(fence), line


def prose(text: str) -> str:
    body = "\n".join(line for _, code, line in markdown_lines(text) if not code)
    return re.sub(r"<!--.*?-->", "", body, flags=re.DOTALL)


def markdown_anchors(path: Path) -> set[str]:
    """Recognize explicit anchors and GitHub-style ATX heading slugs."""
    body = prose(path.read_text(encoding="utf-8"))
    headings: set[str] = set()
    for match in re.finditer(r"^ {0,3}#{1,6}[ \t]+(.+)$", body, re.MULTILINE):
        text = re.sub(r"[ \t]+#+[ \t]*$", "", match[1])
        text = MARKDOWN_LINK.sub(lambda m: m[0].split("](", 1)[0].lstrip("!["), text)
        text = html.unescape(re.sub(r"<[^>]*>", "", text))
        # Punctuation disappears, adjacent spaces produce individual hyphens.
        base = "".join(
            ch for ch in text.strip().lower()
            if ch in "_- " or unicodedata.category(ch)[0] in "LMN"
        ).replace(" ", "-")
        slug = base
        suffix = 0
        while slug in headings:
            suffix += 1
            slug = f"{base}-{suffix}"
        headings.add(slug)
    return headings.union(EXPLICIT_ID.findall(INLINE_CODE.sub("", body)))


def missing_anchor(path: Path, fragment: str, cache: dict[Path, set[str]]) -> bool:
    if not fragment or path.suffix.lower() != ".md" or not path.is_file():
        return False
    if path not in cache:
        cache[path] = markdown_anchors(path)
    return fragment not in cache[path]


def markdown_links(text: str) -> Iterator[str]:
    for target in MARKDOWN_LINK.findall(INLINE_CODE.sub("", prose(text))):
        if not target.startswith(("/", "http://", "https://", "mailto:")):
            yield unquote(target)


def check_markdown_links(repo_root: Path, paths: list[Path], errors: list[str]) -> None:
    root = repo_root.resolve()
    anchors: dict[Path, set[str]] = {}
    for path in paths:
        if not path.is_file() or path.suffix.lower() != ".md":
            continue
        name = path.relative_to(repo_root).as_posix()
        for href in markdown_links(path.read_text(encoding="utf-8")):
            target, _, fragment = href.partition("#")
            target = target.partition("?")[0]
            resolved = (path.parent / target if target else path).resolve()
            if not resolved.is_relative_to(root):
                errors.append(f"relative link escapes repository: {name} -> {href}")
            elif not resolved.exists():
                errors.append(f"broken relative link: {name} -> {href}")
            elif missing_anchor(resolved, fragment, anchors):
                errors.append(f"broken Markdown anchor: {name} -> {href}")


def check_document_navigation(repo_root: Path, paths: list[Path], errors: list[str]) -> None:
    """Check destinations instead of treating long link labels as contracts."""
    indexes = {
        "README.md": {"docs/README.md", "docs/status/current.md", "THIRD_PARTY_NOTICES.md"},
        "docs/README.md": {"architecture/architecture-map.html", "status/current.md"},
    }
    docs = repo_root / "docs"
    for path in paths:
        if path.parent in (docs, docs / "schema", docs / "governance"):
            if path.suffix == ".md" and path.name != "README.md":
                indexes["docs/README.md"].add(path.relative_to(docs).as_posix())
    for section in INDEX_DIRS:
        directory = repo_root / "docs" / section
        parent = (directory.parent / "README.md").relative_to(repo_root).as_posix()
        indexes.setdefault(parent, set()).add(f"{directory.name}/README.md")
        indexes.setdefault(f"docs/{section}/README.md", set()).update(
            p.name for p in paths
            if p.parent == directory and p.suffix == ".md" and p.name != "README.md"
        )
    for name, required in indexes.items():
        index = repo_root / name
        if not index.is_file():
            continue  # Required-file checks report missing indexes.
        destinations = {
            (index.parent / href.partition("#")[0]).resolve()
            for href in markdown_links(index.read_text(encoding="utf-8"))
        }
        for target in sorted(required):
            if (index.parent / target).resolve() not in destinations:
                errors.append(f"missing navigation link: {name} -> {target}")


# Only parse the documented single-line CLI shape. Never execute Markdown.
TEST_COMMAND = re.compile(
    r"cargo\s+test\s+((?:(?:--release|--locked|--offline)\s+)*)"
    r"(?:-p|--package)\s+([\w-]+)\s+(?:--test\s+([\w-]+)|--lib)\s+"
    r"((?:\w+::)+\w*)(?:\s+--\s+(.+))?"
)
TEST_FUNCTION = re.compile(
    r"^(?P<indent> *)#\[test\]\n"
    r"(?P<ignored> *#\[ignore(?: = .*)?\]\n)?"
    r" *fn (?P<name>\w+)\(",
    re.MULTILINE,
)


def file_module(source: Path, module: str, *, child: bool = False) -> Path:
    declaration = re.search(
        rf'^(?:#\[path = "([^"\n]+)"\]\n)?(?:pub\(crate\) )?mod {module};$',
        source.read_text(encoding="utf-8"), re.MULTILINE,
    )
    if not declaration:
        raise ValueError(f"unknown test module {module}")
    # A #[path] attribute on a file module is relative to the declaring file.
    directory = source.with_suffix("") if child else source.parent
    path = (source.parent / declaration[1] if declaration[1] else directory / f"{module}.rs").resolve()
    if not path.is_relative_to(source.parent.resolve()):
        raise ValueError(f"test module outside test directory: {module}")
    return path


def validate_selection(source: Path, selector: str, flags: set[str], *, library: bool) -> None:
    """Resolve a file module and any exact test case under the target."""
    module, _, case = selector.partition("::")
    module_path = file_module(source, module)
    # Resolve each declared file module, including encrypted::tests::governance.
    # Leave an inline platform module for the scoped exact-test check below.
    while library and "::" in case:
        child, _, remaining = case.partition("::")
        if re.search(rf"^mod {child} \{{\n", module_path.read_text(encoding="utf-8"), re.MULTILINE):
            break
        module_path = file_module(module_path, child, child=True)
        case = remaining
    if case.endswith("::") or bool(case) != ("--exact" in flags):
        raise ValueError("select a module prefix or a fully qualified --exact test")
    if "--include-ignored" in flags or ("--ignored" in flags and not case):
        raise ValueError("ignored scenarios must be selected individually")
    unsupported = flags - {"--exact", "--ignored", "--nocapture", "--test-threads=1"}
    if unsupported:
        raise ValueError(f"unsupported replay options: {', '.join(sorted(unsupported))}")

    # Current replay cases are directly in the module or one inline platform
    # module. Check the source without assuming the host's cfg matches the target.
    body = module_path.read_text(encoding="utf-8")
    nested_case = "::" in case
    if nested_case:
        nested, _, case = case.partition("::")
        scope = re.search(rf"^mod {nested} \{{\n(.*?)^\}}", body, re.MULTILINE | re.DOTALL)
        if not scope:
            raise ValueError(f"unknown platform module {nested}")
        body = scope[1]
    for test in TEST_FUNCTION.finditer(body):
        if case and (test["name"] != case or bool(test["indent"]) != nested_case):
            continue
        if bool(test["ignored"]) == ("--ignored" in flags):
            return
    raise ValueError(f"no matching test for {selector} and given ignore flags")


def check_replay_commands(repo_root: Path, manifests: Iterable[str], errors: list[str]) -> None:
    path = repo_root / REPLAY
    if not path.is_file():
        return
    targets: dict[tuple[str, str | None], Path] = {}
    for name in manifests:
        manifest = repo_root / name
        if name == "Cargo.toml" or not manifest.is_file():
            continue
        try:
            config = tomllib.loads(manifest.read_text(encoding="utf-8"))
            package = config["package"]["name"]
            library = config.get("lib", {})
            entry = manifest.parent / library.get("path", "src/lib.rs")
            if entry.is_file() and ("lib" in config or config["package"].get("autolib", True)):
                if not entry.resolve().is_relative_to(manifest.parent.resolve()):
                    raise ValueError("library target outside package")
                targets[package, None] = entry
            for test in config.get("test", []):
                target = test["name"]
                source = manifest.parent / test.get("path", f"tests/{target}.rs")
                if not source.resolve().is_relative_to(manifest.parent.resolve()):
                    raise ValueError(f"test target outside package: {target}")
                targets[package, target] = source
        except (KeyError, TypeError, ValueError) as exc:
            errors.append(f"{name}: invalid test manifest: {exc}")

    count = 0
    for number, code, line in markdown_lines(path.read_text(encoding="utf-8")):
        if not code or not line.strip() or line.lstrip().startswith("#"):
            continue
        count += 1
        match = TEST_COMMAND.fullmatch(line.strip())
        if not match:
            errors.append(f"{REPLAY}:{number}: expected a targeted cargo test command")
            continue
        cargo_flags, package, target, selector, options = match.groups()
        flags = set((options or "").split())
        try:
            if not {"--locked", "--offline"}.issubset(cargo_flags.split()):
                raise ValueError("replay commands require --locked and --offline")
            if (package, target) not in targets:
                raise ValueError(f"unknown explicit test target {package} / {target or '--lib'}")
            if "--ignored" in flags and selector.startswith(("q01_cost::", "q04_cost::")):
                if "--release" not in cargo_flags.split():
                    raise ValueError("cost measurements require --release")
            validate_selection(targets[package, target], selector, flags, library=target is None)
        except (OSError, TypeError, ValueError) as exc:
            errors.append(f"{REPLAY}:{number}: {exc}")
    if not count:
        errors.append(f"{REPLAY}: missing cargo test commands")

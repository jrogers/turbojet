"""Assembles the website's sources from the repository's own docs, so the site can't drift from them.

Called by scripts/site.sh, which runs mdBook after it:

- the book's sources, in BOOK/src: the guide's chapters (docs/guide/*.md), with a contents page
  made from the guide's own index, and the architecture overview (docs/ARCHITECTURE.md). A link
  to a file outside the book (DESIGN.md, say) goes to it on GitHub, at REF.
- the landing page, OUT/index.html: site/index.html with the version, the quick start's
  application (from examples/quickstart.rs) and the benchmarks, from the performance chapter's
  Linux results, filled in.

Then, with --finish, after mdBook has built the book into OUT/guide:

- each page's description, which mdBook leaves empty, for search results.
- for language models: each page's markdown beside its HTML (guide/first-session.md), with the
  examples' hidden lines shown so they're whole programs; OUT/llms.txt, an index of them; and
  OUT/llms-full.txt, the whole book in one file.

Usage: python3 site/build.py BOOK OUT REF
       python3 site/build.py --finish BOOK OUT REF
"""

import html
import re
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
REPO = "https://github.com/jrogers/turbojet"
SITE = "https://jrogers.github.io/turbojet"


def main(book: Path, out: Path, ref: str) -> None:
    src = book / "src"
    src.mkdir(parents=True)
    shutil.copy(ROOT / "site" / "book.toml", book / "book.toml")
    # The logo as the book's favicon, in place of mdBook's own.
    (book / "theme").mkdir()
    shutil.copy(ROOT / "docs" / "assets" / "logo.svg", book / "theme" / "favicon.svg")
    shutil.copy(ROOT / "docs" / "assets" / "logo-512.png", book / "theme" / "favicon.png")
    shutil.copy(ROOT / "site" / "theme.css", book / "theme" / "turbojet.css")

    guide = ROOT / "docs" / "guide"
    chapters = []
    # The guide's index is the book's first page, index.html: mdBook would render a README.md
    # there but leave links to it pointing at README.html.
    names = {p.name: ("index.md" if p.name == "README.md" else p.name) for p in guide.glob("*.md")}
    for path in sorted(guide.glob("*.md")):
        text = relink(path.read_text(), "docs/guide", set(names), ref).replace("](README.md)", "](index.md)")
        (src / names[path.name]).write_text(text)
        chapters.append(names[path.name])
    architecture = (ROOT / "docs" / "ARCHITECTURE.md").read_text()
    architecture = architecture.replace("](guide/README.md)", "](index.md)")
    (src / "architecture.md").write_text(relink(architecture, "docs", {"index.md"}, ref))
    (src / "SUMMARY.md").write_text(summary((guide / "README.md").read_text(), chapters))

    out.mkdir(parents=True, exist_ok=True)
    shutil.copy(ROOT / "docs" / "assets" / "logo.svg", out / "logo.svg")
    shutil.copy(ROOT / "docs" / "assets" / "social.png", out / "social.png")
    page = (ROOT / "site" / "index.html").read_text()
    page = page.replace("{{version}}", version())
    page = page.replace("{{quickstart}}", highlight(quickstart()))
    page = page.replace("{{send}}", highlight(send()))
    page = page.replace("{{benchmarks}}", benchmarks())
    for name, value in figures().items():
        page = page.replace("{{" + name + "}}", value)
    assert "{{" not in page, "a placeholder in site/index.html has nothing to fill it"
    (out / "index.html").write_text(page)


def summary(index: str, chapters: list[str]) -> str:
    """The book's contents, in the order the guide's index lists its chapters."""
    lines = ["# Summary", "", "[The Turbojet guide](index.md)", ""]
    for title, target, _ in listed(index):
        assert target in chapters, f"the guide's index lists {target}, which isn't a chapter"
        lines.append(f"- [{title}]({target})")
    lines += ["", "---", "", "[Architecture](architecture.md)", ""]
    return "\n".join(lines)


def listed(index: str) -> list[tuple[str, str, str]]:
    """The chapters the guide's index lists, in order: each one's title, file and what it covers."""
    targets = dict(re.findall(r"^\[([\w-]+)\]: (\S+\.md)$", index, re.M))
    items = re.findall(r"^\d+\. \[([^\]]+)\]\[([\w-]+)\]: (.+?)(?=\n\d+\. |\n\n)", index, re.M | re.S)
    return [(title, targets[ref], " ".join(about.split())) for title, ref, about in items]


def finish(book: Path, out: Path, ref: str) -> None:
    """Fills in what mdBook leaves out of the built book: page descriptions and the markdown."""
    src, guide = book / "src", out / "guide"
    chapters = listed((src / "index.md").read_text())
    pages = [("The Turbojet guide", "index.md", first_paragraph((src / "index.md").read_text()))]
    pages += [(title, target, f"{title} in Turbojet, a FIX engine in Rust: {about}") for title, target, about in chapters]
    pages.append(("Architecture", "architecture.md", "The architecture of Turbojet, a FIX engine in Rust: how its crates and layers fit together."))
    names = {target for _, target, _ in pages}

    full = []
    for _, target, description in pages:
        page = guide / target.replace(".md", ".html")
        text = page.read_text()
        empty = '<meta name="description" content="">'
        assert empty in text, f"mdBook's page head changed: update site/build.py's finish for {page}"
        page.write_text(text.replace(empty, f'<meta name="description" content="{html.escape(description)}">'))
        markdown = unhide((src / target).read_text())
        (guide / target).write_text(markdown)
        # One file has no directory to resolve the chapters' links to each other against.
        absolute = lambda m: f"{m.group(1)}{SITE}/guide/{m.group(2)}" if m.group(2) in names else m.group(0)
        full.append(re.sub(r"(\]\(|^\[[^\]]+\]: )([\w-]+\.md)", absolute, markdown, flags=re.M))

    (out / "llms.txt").write_text(llms(chapters, ref))
    (out / "llms-full.txt").write_text(llms(chapters, ref) + "\n---\n\n" + "\n\n---\n\n".join(full))


def llms(chapters: list[tuple[str, str, str]], ref: str) -> str:
    """The site's index for language models, as llmstxt.org lays it out: what Turbojet is, its
    status, and links to each chapter's markdown."""
    landing = (ROOT / "site" / "index.html").read_text()
    about = html.unescape(re.search(r'<meta name="description" content="([^"]+)">', landing).group(1))
    readme = (ROOT / "README.md").read_text()
    warning = re.search(r"^> \[!WARNING\]\n((?:> .*\n)+)", readme, re.M)
    assert warning, "README.md's warning moved: update site/build.py's llms"
    fix = re.search(r"^FIX \(Financial Information eXchange\).*?(?=\n\n)", readme, re.M | re.S)
    assert fix, "README.md no longer says what FIX is: update site/build.py's llms"
    status = " ".join(line[2:] for line in warning.group(1).splitlines()).replace("/blob/main/", f"/blob/{ref}/")
    lines = [
        "# Turbojet", "", f"> {about}", "", " ".join(fix.group(0).split()), "", status, "",
        "The guide's examples are compiled and run as tests. The markdown below shows their hidden",
        "lines, so each is a whole program.", "",
        "## Guide", "",
        f"- [The Turbojet guide]({SITE}/guide/index.md): what the guide covers, chapter by chapter",
    ]
    lines += [f"- [{title}]({SITE}/guide/{target}): {about}" for title, target, about in chapters]
    lines += [
        "", "## Reference", "",
        f"- [Architecture]({SITE}/guide/architecture.md): how its crates and layers fit together",
        "- [API reference](https://docs.rs/turbojet): every public type, on docs.rs",
        f"- [Caveats]({REPO}/blob/{ref}/docs/CAVEATS.md): behaviour worth knowing about before relying on it",
        f"- [Changelog]({REPO}/blob/{ref}/CHANGELOG.md)",
        "", "## Optional", "",
        f"- [The whole guide in one file]({SITE}/llms-full.txt)",
        "",
    ]
    return "\n".join(lines)


def first_paragraph(markdown: str) -> str:
    """A page's first paragraph after its heading, as plain text."""
    paragraph = next(block for block in markdown.split("\n\n") if block and not block.startswith("#"))
    text = re.sub(r"\[([^\]]+)\](?:\([^)]*\)|\[[^\]]*\])", r"\1", " ".join(paragraph.split()))
    return text.replace("`", "")


def unhide(markdown: str) -> str:
    """Shows the lines rustdoc and mdBook hide in Rust examples (`# use ...`), so each is whole."""
    out, fenced, rust = [], False, False
    for line in markdown.split("\n"):
        if line.startswith("```"):
            fenced = not fenced
            rust = fenced and line[3:].split(",")[0] == "rust"
        elif rust and (line == "#" or line.startswith("# ")):
            line = line[2:]
        elif rust and line.startswith("##"):
            line = line[1:]
        out.append(line)
    return "\n".join(out)


def relink(text: str, directory: str, in_book: set[str], ref: str) -> str:
    """Points relative links to files the book doesn't have at them on GitHub, at `ref`."""

    def github(target: str) -> str:
        path, _, anchor = target.partition("#")
        if path in in_book or "://" in path or path.startswith(("#", "mailto:")) or not path:
            return target
        url = f"{REPO}/blob/{ref}/{Path(directory, path).as_posix()}"
        return f"{url}#{anchor}" if anchor else url

    text = re.sub(r"\]\(([^)\s]+)\)", lambda m: f"]({github(m.group(1))})", text)
    return re.sub(r"^(\[[^\]]+\]): (\S+)$", lambda m: f"{m.group(1)}: {github(m.group(2))}", text, flags=re.M)


def version() -> str:
    manifest = (ROOT / "crates" / "turbojet" / "Cargo.toml").read_text()
    return re.search(r'^version = "([^"]+)"', manifest, re.M).group(1)


def quickstart() -> str:
    """The quick start's order desk: its Application, from examples/quickstart.rs."""
    example = (ROOT / "crates" / "turbojet" / "examples" / "quickstart.rs").read_text()
    start = example.index("/// Acknowledges every order.")
    end = example.index("\n}\n", example.index("impl Application for OrderDesk", start)) + 2
    return example[start:end]


def figures() -> dict[str, str]:
    """The landing page's headline numbers: the scenarios from the README, the timings from the
    performance chapter's Linux results. A rewording that loses one fails the build rather than
    leaving a stale number."""
    readme = (ROOT / "README.md").read_text()

    def find(pattern: str) -> re.Match:
        match = re.search(pattern, readme)
        assert match, f"README.md no longer has {pattern!r}: update site/build.py's figures"
        return match

    passed = find(r"passes (\d+) of QuickFIX's (\d+) scripted session acceptance scenarios")
    for stage in ("Decode", "Session", "Application"):
        # The allocation table's rows: "| Decode (into one message ...) | 0 | 0 | 0 |".
        row = find(rf"(?m)^\| {stage} \([^|]*\| ([^|]+)\|")
        assert row.group(1).strip() == "0", f"the {stage} stage allocates now: update the landing page"
    _, benchmarks = linux_table("| Benchmark")
    _, network = linux_table("| sessions × orders a second")
    return {
        "order_to_ack": cell(benchmarks, "Session: order → ack, bytes in to bytes out", 1),
        "round_trip": cell(network, "1 × 1,000", 1),
        "scenarios_passed": passed.group(1),
        "scenarios": passed.group(2),
    }


def linux_table(header: str) -> tuple[str, list[str]]:
    """From the performance chapter's Linux results, the table whose header starts with `header`,
    as its lines, and the paragraph before it, which says what it was measured on."""
    section = linux_section()
    start = section.find("\n" + header)
    assert start >= 0, f"the Linux results have no table headed {header!r}: update site/build.py"
    intro = section[: start].rstrip().split("\n\n")[-1].replace("\n", " ")
    lines = section[start + 1 :].split("\n\n")[0].split("\n")
    return intro, lines


def linux_section() -> str:
    """The performance chapter's 'On Linux servers' section."""
    chapter = (ROOT / "docs" / "guide" / "performance.md").read_text()
    _, found, section = chapter.partition("\n### On Linux servers\n")
    assert found, "the performance chapter has no 'On Linux servers' section: update site/build.py"
    return section.split("\n### ")[0]


def cell(lines: list[str], row: str, column: int) -> str:
    """The cell in `column` of the table row starting with `row`."""
    found = [cells(line) for line in lines if cells(line)[0].strip().startswith(row)]
    assert found, f"the Linux results have no row {row!r}: update site/build.py"
    return found[0][column].strip()


RUST_KEYWORDS = {
    "as", "async", "await", "break", "const", "continue", "crate", "else", "enum", "fn", "for", "if",
    "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "self", "Self",
    "static", "struct", "trait", "type", "use", "where", "while",
}


def highlight(code: str) -> str:
    """Rust as HTML with spans for comments, strings, keywords, types and macros: enough for the
    landing page's one example, without a highlighting library."""
    token = re.compile(r'(?P<comment>//[^\n]*)|(?P<string>"(?:\\.|[^"\\])*")|(?P<word>[A-Za-z_][A-Za-z0-9_]*!?)|(?P<other>.)', re.S)
    out = []
    for m in token.finditer(code):
        text = html.escape(m.group(0), quote=False)
        if m.group("comment"):
            out.append(f'<span class="c">{text}</span>')
        elif m.group("string"):
            out.append(f'<span class="s">{text}</span>')
        elif m.group("word"):
            word = m.group("word")
            if word.endswith("!"):
                out.append(f'<span class="m">{text}</span>')
            elif word in RUST_KEYWORDS:
                out.append(f'<span class="k">{text}</span>')
            elif word[0].isupper():
                out.append(f'<span class="t">{text}</span>')
            else:
                out.append(text)
        else:
            out.append(text)
    return "".join(out)


def send() -> str:
    """The quick start's client sending its order, from examples/quickstart.rs, dedented."""
    example = (ROOT / "crates" / "turbojet" / "examples" / "quickstart.rs").read_text()
    start = example.rindex("\n", 0, example.index("let mut order = NewOrderSingle::new")) + 1
    end = example.index("\n", example.index("let seq = session.send(order)?.await?;")) + 1
    lines = example[start:end].split("\n")
    return "\n".join(line[4:] for line in lines).rstrip() + "\n"


def benchmarks() -> str:
    """The Linux machine's benchmark table from the performance chapter, and what it was measured
    on, as HTML. README.md shows the same rows, and the build fails if they differ."""
    intro, rows = linux_table("| Benchmark")
    readme = (ROOT / "README.md").read_text()
    # README.md's tables from Benchmarks up to the allocation counts, each line the chapter's.
    section = readme[readme.index("## Benchmarks\n") :].split("\n| Stage")[0]
    linux = linux_section().split("\n")
    for line in section.split("\n"):
        if line.startswith("|"):
            assert line in linux, f"README.md's benchmark row isn't the performance chapter's: {line}"
    header, _, *body = rows
    cell = lambda c: inline(c.strip())
    out = ["<table>", "<thead><tr>" + "".join(f"<th>{cell(c)}</th>" for c in cells(header)) + "</tr></thead>", "<tbody>"]
    out += ["<tr>" + "".join(f"<td>{cell(c)}</td>" for c in cells(row)) + "</tr>" for row in body]
    out += ["</tbody>", "</table>", f"<p class=\"note\">{inline(intro)}</p>"]
    return "\n".join(out)


def cells(row: str) -> list[str]:
    return row.strip().strip("|").split("|")


def inline(text: str) -> str:
    """Markdown's inline code, escaped; nothing else in the table needs more."""
    return re.sub(r"`([^`]+)`", r"<code>\1</code>", html.escape(text, quote=False))


if __name__ == "__main__":
    if sys.argv[1] == "--finish":
        finish(Path(sys.argv[2]), Path(sys.argv[3]), sys.argv[4])
    else:
        main(Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3])

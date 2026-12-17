"""Oppdater Om fra låste produksjonspakker etter pnpm install og cargo fetch."""
import json
import subprocess
from pathlib import Path

ui = Path(__file__).resolve().parents[1]
texts = []
parts = []


def record(name, license_id, directory, source):
    files = sorted(p for p in directory.iterdir() if p.is_file() and
                   p.name.lower().startswith(("license", "licence", "copying", "notice")))
    if not files:
        # Enkelte pakker legger lisensen bare i roten av kilderepoet.
        repo = json.loads((directory / ".cargo_vcs_info.json").read_text())
        root = ui.parent / "docs/lisenser"
        project = name.split()[0]
        if project == "selectors":
            files = [root / "Pyodide-MPL-2.0.txt"]
        elif project == "epaint_default_fonts":
            files = [root / f"{n}.txt" for n in ("egui", "Hack-Regular", "OFL", "UFL")]
        elif project.startswith("webview2-com"):
            files = [root / "webview2-rs.txt"]
        elif project == "atoi_simd":
            files = [root / "atoi_simd.txt"]
        elif project == "alloc-stdlib":
            files = [root / "rust-alloc-no-stdlib.txt"]
        elif project.startswith("dlopen2"):
            files = [root / "dlopen2.txt"]
        elif project == "libappindicator-sys":
            files = [root / f"libappindicator-rs-{n}.txt" for n in ("Apache-2.0", "MIT")]
        elif project.startswith(("objc2", "block2", "dispatch2")):
            files = [root / "objc2.txt"]
        else:
            raise ValueError(name)
        source += " @ " + repo["git"]["sha1"]
    indices = []
    for path in files:
        text = path.read_text().strip()
        if text not in texts:
            texts.append(text)
        indices.append(texts.index(text))
    parts.append(dict(name=name, license=license_id, source=source, indices=indices))


def cargo(*args):
    return subprocess.check_output(["cargo", *args], cwd=ui.parent, text=True)


visited=set()
for target in ["aarch64-apple-darwin", "x86_64-apple-darwin", "x86_64-pc-windows-msvc",
               "x86_64-unknown-linux-gnu", "aarch64-unknown-linux-gnu"]:
    data = json.loads(cargo("metadata", "--locked", "--format-version=1", "--filter-platform", target))
    packages = {p["id"]: p for p in data["packages"]}
    nodes = {n["id"]: n for n in data["resolve"]["nodes"]}
    pending = [p for p in packages if packages[p]["name"] == "setika-app"]
    walked = set()
    while pending:
        key = pending.pop()
        if key in walked:
            continue
        walked.add(key)
        package = packages[key]
        if package["source"] and key not in visited:
            visited.add(key)
            name, version = package["name"], package["version"]
            record(f"{name} {version}", package["license"] or package["license_file"],
                   Path(package["manifest_path"]).parent, f"https://crates.io/crates/{name}/{version}")
        for dep in nodes[key]["deps"]:
            if any(k["kind"] is None for k in dep["dep_kinds"]):
                pending.append(dep["pkg"])


def web(folder):
    package = json.loads((folder / "package.json").read_text())
    if folder != ui:
        if folder in visited:
            return
        visited.add(folder)
        name, version = package["name"], package["version"]
        record(f"{name} {version}", package["license"], folder,
               f"https://www.npmjs.com/package/{name}/v/{version}")
    for name in package.get("dependencies", {}):
        dep = next(d / "node_modules" / name for d in [folder, *folder.parents]
                   if (d / "node_modules" / name / "package.json").exists())
        web(dep.resolve())


web(ui)
out = dict(parts=sorted(parts, key=lambda p: p["name"].lower()), texts=texts)
(ui / "src/generated/licenses.json").write_text(json.dumps(out, ensure_ascii=False) + "\n")
print(len(parts), "pakker. Bare pakkens lisensangivelse og kilde for:",
      [p["name"] for p in parts if not p["indices"]])

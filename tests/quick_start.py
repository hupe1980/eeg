"""Run the README as a separate crate without access to eeg's dev-dependencies."""
import os
import re
import subprocess
import tempfile
from pathlib import Path

root = Path.cwd()
readme = Path("README.md").read_text(encoding="utf-8")
command = next(line for line in readme.splitlines() if line.startswith("cargo add eeg@"))
for guide in Path("site/content/docs").glob("getting-started*.md"):
    if command not in guide.read_text(encoding="utf-8"):
        raise SystemExit(f"Installation command differs in {guide}")
_, _, package, *deps = command.split()
if not re.fullmatch(r"eeg@\d+\.\d+", package) or any(not re.fullmatch(r"\w+", dep) for dep in deps):
    raise SystemExit("Check the README installation command")
with tempfile.TemporaryDirectory() as work:
    project = Path(work)
    manifest = f"""[package]
name = "quick-start"
version = "0.0.0"
edition = "2024"

[dependencies]
eeg = {{ path = '{root}', version = "{package.split('@')[1]}" }}
"""
    manifest += "".join(f'{dep} = "1"\n' for dep in deps)
    (project / "Cargo.toml").write_text(manifest, encoding="utf-8")
    (project / "src").mkdir()
    code = readme.split("```rust\n", 1)[1].split("\n```", 1)[0]
    (project / "src/main.rs").write_text(code, encoding="utf-8")
    subprocess.run(["cargo", "run", "--quiet"], cwd=work, check=True,
                   env={**os.environ, "CARGO_TARGET_DIR": str(root / "target/quick-start")})

"""Render Git examples without exposing the checkout or developer settings."""

from pathlib import Path
import subprocess
import sys
import tempfile


def main(command):
    with tempfile.TemporaryDirectory(prefix="imbusy-preview-") as tmp:
        root = Path(tmp)
        for name in (".git", ".github/workflows", "tests", "docs"):
            (root / name).mkdir(parents=True)
        (root / "Cargo.toml").touch()
        (root / ".git/HEAD").write_text("ref: refs/heads/fix/example\n", encoding="ascii")
        for lang, suffix in (("en", ""), ("zh", "-zh")):
            target = Path(f"assets/preview-git{suffix}.svg")
            subprocess.run(
                [
                    *command, "--lang", lang, "--local", str(root), "--mode", "kanban",
                    "--seed", "42", "--advance-ms", "2210", "--width", "120",
                    "--height", "34", "--dump-svg", str(target),
                ],
                check=True,
            )
            image = target.read_text(encoding="utf-8")
            if root.name in image or "fix/example" in image or "src/import.rs" not in image:
                raise ValueError(f"Unexpected content in {target}")


if __name__ == "__main__":
    main(sys.argv[1:])

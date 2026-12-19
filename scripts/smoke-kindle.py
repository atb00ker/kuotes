"""Verify bulk, ad-hoc and rotation features without touching user images."""

from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

from PIL import Image, ImageChops


with tempfile.TemporaryDirectory(prefix="kindle-smoke-", dir=Path.cwd() / "target") as scratch:
    app = Path(scratch) / "kindle"
    shutil.copytree("apps/kindle", app, ignore=shutil.ignore_patterns("data", "output", ".venv"))
    (app / "data").mkdir()
    (app / "data" / "sample.csv").write_text('quote,author\n"A quote from CSV","Example"\n', encoding="utf-8")

    def run_menu(choices):
        subprocess.run([sys.executable, "src/main.py"], cwd=app, input=choices, text=True, check=True)

    run_menu("1\n4\n")
    bulk = next((app / "output").glob("sample*.png"))
    run_menu("3\nA quote entered by hand\nExample\n4\n")
    assert len(list((app / "output").glob("*.png"))) == 2
    with Image.open(bulk) as image:
        expected = image.transpose(Image.Transpose.ROTATE_180)
        assert image.size == (800, 600)
    run_menu("2\n4\n")
    with Image.open(bulk) as image:
        assert ImageChops.difference(image, expected).getbbox() is None

print("Kindle bulk, ad-hoc and rotation passed")

"""Copy the 1024x1024 app icon into assets/ and generate a macOS AppIcon.icns file."""
from pathlib import Path
import shutil
import struct
import subprocess

src = Path("../attachments/picture-3.png")
assert src.exists(), f"Missing {src}"
data = src.read_bytes()
assert data[:8] == b"\x89PNG\r\n\x1a\n", "Not a valid PNG"
width, height = struct.unpack(">II", data[16:24])
print(f"Source icon: {width}x{height}, {len(data)} bytes")

assets_dir = Path("assets")
assets_dir.mkdir(parents=True, exist_ok=True)
dst_png = assets_dir / "icon.png"
shutil.copy2(src, dst_png)

# Also build a standard macOS .icns bundle icon using macOS built-in sips + iconutil if available
iconset_dir = assets_dir / "AppIcon.iconset"
if shutil.which("sips") and shutil.which("iconutil"):
    if iconset_dir.exists():
        shutil.rmtree(iconset_dir)
    iconset_dir.mkdir(parents=True)
    sizes = [
        (16, "icon_16x16.png"),
        (32, "icon_16x16@2x.png"),
        (32, "icon_32x32.png"),
        (64, "icon_32x32@2x.png"),
        (128, "icon_128x128.png"),
        (256, "icon_128x128@2x.png"),
        (256, "icon_256x256.png"),
        (512, "icon_256x256@2x.png"),
        (512, "icon_512x512.png"),
        (1024, "icon_512x512@2x.png"),
    ]
    for px, filename in sizes:
        out_file = iconset_dir / filename
        subprocess.run(
            ["sips", "-z", str(px), str(px), str(dst_png), "--out", str(out_file)],
            check=True,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
    icns_path = assets_dir / "AppIcon.icns"
    subprocess.run(
        ["iconutil", "-c", "icns", str(iconset_dir), "-o", str(icns_path)],
        check=True,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    shutil.rmtree(iconset_dir)
    print(f"Generated {icns_path} ({icns_path.stat().st_size} bytes)")
print(f"Installed {dst_png}")

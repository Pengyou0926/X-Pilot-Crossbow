from pathlib import Path
import io
import zipfile

ROOT = Path(__file__).resolve().parents[2]
STUB_EXE = ROOT / "apps/installer/target/release/xpliot-installer.exe"
OUT_DIR = ROOT / "target/x86_64-pc-windows-msvc/release/bundle/installer"
OUT_EXE = OUT_DIR / "X-Pliot Crossbow_1.0.0_x64-Setup.exe"

PAYLOAD = [
    ("crossbow-desktop.exe", ROOT / "target/x86_64-pc-windows-msvc/release/crossbow-desktop.exe"),
    ("crossbow-service.exe", ROOT / "apps/desktop/src-tauri/binaries/crossbow-service-x86_64-pc-windows-msvc.exe"),
    ("mihomo.exe", ROOT / "apps/desktop/src-tauri/binaries/mihomo-x86_64-pc-windows-msvc.exe"),
    ("wintun.dll", ROOT / "apps/desktop/src-tauri/binaries/wintun.dll"),
]


def main() -> None:
    if not STUB_EXE.is_file():
        raise FileNotFoundError(f"Installer stub not found: {STUB_EXE}")
    stub_bytes = STUB_EXE.read_bytes()
    stub_len = len(stub_bytes)

    buf = io.BytesIO()
    with zipfile.ZipFile(buf, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=6) as zf:
        zf.comment = f"stub_len={stub_len}".encode("ascii")
        for archive_name, src_path in PAYLOAD:
            if not src_path.is_file():
                raise FileNotFoundError(f"Payload file missing: {src_path}")
            zf.write(src_path, arcname=archive_name)

    OUT_DIR.mkdir(parents=True, exist_ok=True)
    with OUT_EXE.open("wb") as out:
        out.write(stub_bytes)
        out.write(buf.getvalue())

    print(f"Packed {OUT_EXE} (stub={stub_len} bytes, total={OUT_EXE.stat().st_size} bytes)")


if __name__ == "__main__":
    main()

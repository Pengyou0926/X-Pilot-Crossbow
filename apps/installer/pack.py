from pathlib import Path
import io
import re
import zipfile

ROOT = Path(__file__).resolve().parents[2]
STUB_EXE = ROOT / "apps/installer/target/release/xpilot-installer.exe"
OUT_DIR = ROOT / "target/x86_64-pc-windows-msvc/release/bundle/installer"
OUT_EXE = OUT_DIR / "X-Pilot Crossbow_1.1.0_x64-Setup.exe"

PAYLOAD = [
    ("crossbow-desktop.exe", ROOT / "target/x86_64-pc-windows-msvc/release/crossbow-desktop.exe"),
    ("crossbow-service.exe", ROOT / "apps/desktop/src-tauri/binaries/crossbow-service-x86_64-pc-windows-msvc.exe"),
    ("concord.exe", ROOT / "apps/desktop/src-tauri/binaries/concord-x86_64-pc-windows-msvc.exe"),
    ("wintun.dll", ROOT / "apps/desktop/src-tauri/binaries/wintun.dll"),
    ("LICENSE", ROOT / "LICENSE"),
    ("THIRD-PARTY-NOTICES.md", ROOT / "docs/THIRD-PARTY-NOTICES.md"),
    ("LICENSE-GPL-3.0.txt", ROOT / "docs/LICENSES/GPL-3.0.txt"),
]


def verify_embedded_frontend() -> None:
    dist_index = ROOT / "apps/desktop/dist/index.html"
    if not dist_index.is_file():
        raise FileNotFoundError(f"Frontend dist missing: {dist_index}")
    tokens = re.findall(rb"index-[A-Za-z0-9_-]+\.js", dist_index.read_bytes())
    if not tokens:
        raise RuntimeError(f"No Vite entry script token found in {dist_index}")
    desktop_exe = PAYLOAD[0][1]
    if not desktop_exe.is_file():
        raise FileNotFoundError(f"Desktop binary missing: {desktop_exe}")
    exe_bytes = desktop_exe.read_bytes()
    if not all(token in exe_bytes for token in tokens):
        raise RuntimeError(
            "crossbow-desktop.exe is missing embedded frontend assets; build via `pnpm --filter @crossbow/desktop tauri build --no-bundle --target x86_64-pc-windows-msvc`"
        )


def main() -> None:
    verify_embedded_frontend()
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

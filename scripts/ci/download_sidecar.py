"""Fetch pinned sidecars (mihomo and concord); mirrors must supply verified bytes."""
import gzip
import hashlib
import http.client
import io
import json
import os
from pathlib import Path
import re
import sys
import tarfile
import time
import urllib.request
import zipfile

VERSION = 'v1.19.32'
CONCORD_VERSION = 'v0.1.0+3'

# GitHub release asset digests, reviewed against MetaCubeX/mihomo v1.19.32.
ASSETS = {
    'x86_64-unknown-linux-gnu': ('mihomo-linux-amd64-v1.19.32.gz',
        '8451100836c9eda194331c2babfad490b2faf30cebc1a04b0e76fd8ac2d35d10'),
    'aarch64-apple-darwin': ('mihomo-darwin-arm64-v1.19.32.gz',
        '3312a6780652c622890fd4357c6a853bbf865464fd047ac7b7f52dab8de18652'),
    'x86_64-pc-windows-msvc': ('mihomo-windows-amd64-v1.19.32.zip',
        '1ac84e795b5b915446e20139677fb6cc013a0778e876e8d4c96f994750b4c4a3'),
}

# GitHub release asset digests, reviewed against concord-net/concord v0.1.0+3.
CONCORD_ASSETS = {
    'x86_64-unknown-linux-gnu': ('concord-v0.1.0.3-x86_64-unknown-linux-gnu.tar.gz',
        '7f0e898767ec126d40bb673b23f9c1225bf58aee891c6afd843331f87bbb0d20'),
    'aarch64-apple-darwin': ('concord-v0.1.0.3-aarch64-apple-darwin.tar.gz',
        '4ef1407496afdf2ef0d59325cd13a84cd5b5a58ed19ddaca177ada6e2638bb1f'),
    'x86_64-pc-windows-msvc': ('concord-v0.1.0.3-x86_64-pc-windows-msvc.zip',
        '49606e1932b953b3f969062e70bccb47373fda28f18b455a2dcb1ef2de89f818'),
}

# wintun 0.14.1（wintun.net 官方构建，#81）：本机下载实测 SHA-256；
# Windows TUN 依赖 wintun.dll 与内核同目录（tauri.windows.conf.json 随包分发）。
WINTUN_ZIP_SHA256 = '07c256185d6ee3652e09fa55c0b673e2624b565e02c4b9091c79ca7d2f24ef51'
ROOT = Path(__file__).resolve().parents[2]


def verify(data, expected):
    if hashlib.sha256(data).hexdigest() != expected:
        raise ValueError('Sidecar SHA-256 mismatch')


def github_request(url, accept='application/vnd.github+json'):
    """API 查询和资产下载共用鉴权，令牌不随 CDN 重定向转发。"""
    request = urllib.request.Request(url, headers={'Accept': accept})
    token = os.environ.get('GITHUB_TOKEN') or os.environ.get('GH_TOKEN')
    if token:
        request.add_unredirected_header('Authorization', f'Bearer {token}')
    return request


def fetch_verified_archive(repo: str, tag: str, asset: str, digest: str) -> bytes:
    url = f'https://github.com/{repo}/releases/download/{tag}/{asset}'
    data = None
    for attempt in range(2):
        for candidate in [url, 'https://gh-proxy.com/' + url]:
            try:
                with urllib.request.urlopen(candidate, timeout=60) as response:
                    candidate_data = response.read()
                verify(candidate_data, digest)
                data = candidate_data
                break
            except Exception as error:
                print(f'Sidecar download/verification failed ({repo} {asset}, attempt {attempt + 1}): {error}', file=sys.stderr)
        if data is not None:
            break
        if attempt == 0:
            time.sleep(30)
    if data is None:
        try:
            release = json.load(urllib.request.urlopen(github_request(
                f'https://api.github.com/repos/{repo}/releases/tags/{tag}'),
                timeout=30))
            asset_id = next((a['id'] for a in release.get('assets', [])
                             if a['name'] == asset), None)
            if not asset_id:
                raise ValueError(f'asset {asset} not found in release {tag}')
            req = github_request(
                f'https://api.github.com/repos/{repo}/releases/assets/{asset_id}',
                'application/octet-stream')
            with urllib.request.urlopen(req, timeout=180) as response:
                candidate_data = response.read()
            verify(candidate_data, digest)
            data = candidate_data
            print(f'Sidecar {asset} downloaded via api.github.com mirror.')
        except Exception as error:
            print(f'api.github.com mirror failed ({asset}): {error}', file=sys.stderr)
    if data is None:
        raise RuntimeError(f'No mirror returned the expected sidecar: {asset}')
    return data


def unpack_executable(asset: str, data: bytes, expected_name: str) -> bytes:
    if asset.endswith('.tar.gz'):
        with tarfile.open(fileobj=io.BytesIO(data), mode='r:gz') as archive:
            for member in archive.getmembers():
                if member.isfile() and Path(member.name).name == expected_name:
                    extracted = archive.extractfile(member)
                    if extracted is not None:
                        return extracted.read()
        raise ValueError(f'Expected executable {expected_name} not found in {asset}')
    if asset.endswith('.gz'):
        return gzip.decompress(data)
    with zipfile.ZipFile(io.BytesIO(data)) as archive:
        executables = [name for name in archive.namelist() if name.endswith('.exe')]
        if len(executables) != 1:
            raise ValueError(f'Expected exactly one sidecar executable in {asset}')
        return archive.read(executables[0])


def main():
    runtime_source = (ROOT / 'apps/desktop/src-tauri/src/engine/download.rs').read_text(encoding='utf-8')
    runtime_version = re.search(r'CORE_VERSION: &str = "([^"]+)"', runtime_source)
    if runtime_version is None or runtime_version.group(1) != VERSION:
        raise ValueError('CI sidecar version must match engine/download.rs CORE_VERSION')
    concord_version = re.search(r'CONCORD_VERSION: &str = "([^"]+)"', runtime_source)
    if concord_version is None or concord_version.group(1) != CONCORD_VERSION:
        raise ValueError('CI concord version must match engine/download.rs CONCORD_VERSION')

    target = sys.argv[1]
    binaries_dir = ROOT / 'apps/desktop/src-tauri/binaries'
    binaries_dir.mkdir(parents=True, exist_ok=True)

    # 1. mihomo (needed for Linux TUN service and optional fallback)
    asset, digest = ASSETS[target]
    data = fetch_verified_archive('MetaCubeX/mihomo', VERSION, asset, digest)
    binary = unpack_executable(asset, data, 'mihomo')
    destination = binaries_dir / ('mihomo-' + target + ('.exe' if asset.endswith('.zip') else ''))
    destination.write_bytes(binary)
    destination.chmod(0o755)
    print(f'Verified sidecar: {destination.name}')

    # 2. concord (bundled default core via externalBin)
    c_asset, c_digest = CONCORD_ASSETS[target]
    c_data = fetch_verified_archive('concord-net/concord', CONCORD_VERSION, c_asset, c_digest)
    c_expected = 'concord.exe' if c_asset.endswith('.zip') else 'concord'
    c_binary = unpack_executable(c_asset, c_data, c_expected)
    c_dest = binaries_dir / ('concord-' + target + ('.exe' if c_asset.endswith('.zip') else ''))
    c_dest.write_bytes(c_binary)
    c_dest.chmod(0o755)
    print(f'Verified sidecar: {c_dest.name}')

    if target == 'x86_64-pc-windows-msvc':
        fetch_wintun(binaries_dir)


def fetch_wintun(binaries: Path) -> None:
    """wintun.dll（#81）：随包分发，安装后与内核同目录。"""
    url = 'https://www.wintun.net/builds/wintun-0.14.1.zip'
    data = b''
    for attempt in range(1, 4):
        try:
            with urllib.request.urlopen(url, timeout=60) as response:
                data = response.read()
            verify(data, WINTUN_ZIP_SHA256)
            break
        except (OSError, http.client.HTTPException, ValueError) as error:
            if attempt == 3:
                raise
            print(f'wintun download/verify failed ({error}); retry {attempt}/3', file=sys.stderr)
            time.sleep(attempt * 5)
    with zipfile.ZipFile(io.BytesIO(data)) as archive:
        dll = archive.read('wintun/bin/amd64/wintun.dll')
    destination = binaries / 'wintun.dll'
    destination.write_bytes(dll)
    print(f'Verified sidecar: {destination.name}')


if __name__ == '__main__':
    main()

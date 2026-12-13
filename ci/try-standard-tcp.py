"""Build an isolated native transport experiment without modifying Cargo's cache."""
import argparse
import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import tarfile
import tempfile

root = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--live', action='store_true', help='also run the synthetic public DHT probe')
args = parser.parse_args()
os.chdir(root)
target = root / 'target'
target.mkdir(exist_ok=True)
env = dict(os.environ, CARGO_TARGET_DIR=str(target / 'standard-tcp-build'))
def cargo(path, *args):
    subprocess.run(['cargo', *args], cwd=path, env=env, check=True)

name = 'veilid-tools-0.5.7'
digest = 'b5f2d31181bdc3fa95d9eddeffa42ab469b4572ec01e589aefecc9319c0e510a'
cache = Path(os.environ.get('CARGO_HOME', Path.home()/'.cargo'))/'registry/cache'
def archive():
    return next((p for p in cache.glob('*/'+name+'.crate')
                 if hashlib.sha256(p.read_bytes()).hexdigest() == digest), None)
if archive() is None:
    cargo(root, 'fetch', '--locked')
source = archive()
if source is None:
    raise SystemExit('Missing verified veilid-tools archive')
with tempfile.TemporaryDirectory(dir=target, prefix='standard-tcp-') as tmp:
    work = Path(tmp)
    for folder in ['crates','bindings','vendor','tests']:
        shutil.copytree(root/folder, work/folder, ignore=shutil.ignore_patterns('target','build','.dart_tool'))
    for filename in ['Cargo.toml','Cargo.lock','rust-toolchain.toml','README.md']:
        shutil.copyfile(root/filename,work/filename)
    with tarfile.open(source) as tar:
        for member in tar:
            if member.isfile() and member.name.startswith(name+'/') and '..' not in Path(member.name).parts:
                out = work/member.name
                out.parent.mkdir(parents=True,exist_ok=True)
                out.write_bytes(tar.extractfile(member).read())
    socket = work/name/'src/socket_tools.rs'
    code = socket.read_text()
    start = '    let socket = match local_address {'
    if code.count(start) != 1:
        raise SystemExit('Unexpected upstream connector')
    code = code.replace(start, (root/'ci/standard-tcp.rs.inc').read_text() + start)
    socket.write_text(code)
    (work/'crates/core/src/lib.rs').touch()
    with (work/'Cargo.toml').open('a') as manifest:
        manifest.write(f'\n[patch.crates-io.veilid-tools]\npath = "{name}"\n')
    lock = work/'Cargo.lock'
    before = lock.read_text()
    marker = 'name = "veilid-tools"\nversion = "0.5.7"\n'
    entry = marker + 'source = "registry+https://github.com/rust-lang/crates.io-index"\nchecksum = "' + digest + '"\n'
    if before.count(entry) != 1:
        raise SystemExit('Unexpected lockfile')
    lock.write_text(before.replace(entry, marker))
    print('Standard Rust TCP experiment: isolated Veilid 0.5.7 build',flush=True)
    test = ['test','--locked','--workspace']
    cargo(work,*test,'tcp_preflight')
    if args.live:
        env['VEISPACE_DIRECT_BOOTSTRAP']='tcp'
        env.pop('VEISPACE_BOOTSTRAP_DEBUG',None)
        cargo(work,*test,'veilid_live_delivery','--','--ignored','--nocapture')

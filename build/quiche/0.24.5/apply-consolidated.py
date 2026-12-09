#!/usr/bin/env python3
"""Apply the B13 consolidated patch ONLY to the exact prepared source baseline.
No network, no package installation. Run against a disposable extracted source tree.
"""
import argparse, hashlib, json, os, pathlib, subprocess, sys
P = pathlib.Path

def sha(p):
    h=hashlib.sha256()
    with p.open('rb') as f:
        for b in iter(lambda:f.read(1024*1024),b''): h.update(b)
    return h.hexdigest()

def snapshot(path):
    if not path.is_dir() or path.is_symlink(): raise RuntimeError('Not a real source directory')
    result={}
    for base,dirs,files in os.walk(path,followlinks=False):
        base=P(base)
        for n in list(dirs):
            x=base/n
            if x.is_symlink(): result[x.relative_to(path).as_posix()]='L:'+os.readlink(x);dirs.remove(n)
        for n in files:
            x=base/n;k=x.relative_to(path).as_posix()
            if x.is_symlink(): result[k]='L:'+os.readlink(x)
            elif x.is_file(): result[k]='F:'+sha(x)
            else: raise RuntimeError('Special source entry: '+k)
    return result

def digest(d): return hashlib.sha256(json.dumps(d,sort_keys=True,separators=(',',':')).encode()).hexdigest()

def executable_digest(root, ledger):
    return digest({k:bool((root/k).stat().st_mode & 0o111) for k,v in ledger.items() if v.startswith('F:')})

def git_env():
    env={k:v for k,v in os.environ.items() if not k.startswith('GIT_')}
    env.update(GIT_CONFIG_NOSYSTEM='1',GIT_CONFIG_GLOBAL='/dev/null',GIT_CONFIG_SYSTEM='/dev/null',LC_ALL='C')
    return env

def check_apply(root, patch, manifest, check_only=False):
    before=snapshot(root)
    if digest(before)!=manifest['baseline_tree_sha256'] or len(before)!=manifest['baseline_entries']:
        raise RuntimeError('Baseline source ledger mismatch: '+digest(before))
    if 'baseline_executable_ledger_sha256' in manifest and executable_digest(root,before)!=manifest['baseline_executable_ledger_sha256']:
        raise RuntimeError('Baseline executable ledger mismatch')
    if sha(patch)!=manifest['patch_sha256']:raise RuntimeError('Patch SHA256 mismatch')
    for item in manifest['changes']:
        name=item['path'];p=root/name
        if before.get(name)!=item['before']:raise RuntimeError('Preimage mismatch: '+name)
        if item['before'] is not None and bool(p.stat().st_mode & 0o111)!=item['before_executable']:
            raise RuntimeError('Preimage executable bit mismatch: '+name)
    cmd=['git','-c','core.autocrlf=false','-c','core.filemode=true','apply','--whitespace=nowarn']
    subprocess.run(cmd+['--check',str(patch.resolve())],cwd=root,env=git_env(),check=True)
    if check_only: print('PATCH_PRECHECK=PASS');return
    subprocess.run(cmd+[str(patch.resolve())],cwd=root,env=git_env(),check=True)
    after=snapshot(root)
    if digest(after)!=manifest['candidate_tree_sha256'] or len(after)!=manifest['candidate_entries']:
        raise RuntimeError('Postimage source ledger mismatch; discard this disposable tree')
    if 'candidate_executable_ledger_sha256' in manifest and executable_digest(root,after)!=manifest['candidate_executable_ledger_sha256']:
        raise RuntimeError('Postimage executable ledger mismatch; discard this disposable tree')
    for item in manifest['changes']:
        p=root/item['path']
        if after.get(item['path'])!=item['after']:raise RuntimeError('Postimage mismatch: '+item['path'])
        if item['after'] is not None and bool(p.stat().st_mode & 0o111)!=item['after_executable']:
            raise RuntimeError('Postimage executable bit mismatch: '+item['path'])
    print('PATCH_REPLAY=PASS SOURCE_LEDGER='+digest(after))

if __name__=='__main__':
    ap=argparse.ArgumentParser(description=__doc__);ap.add_argument('source',type=P);ap.add_argument('patch',type=P);ap.add_argument('manifest',type=P);ap.add_argument('--check-only',action='store_true');a=ap.parse_args()
    check_apply(a.source.resolve(),a.patch.resolve(),json.loads(a.manifest.read_text()),a.check_only)

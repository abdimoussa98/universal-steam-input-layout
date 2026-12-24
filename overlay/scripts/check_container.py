#!/usr/bin/env python3
"""Check a running viewer container: what it may do, what is in it, and what it can reach.

    sudo python3 check_container.py NAME        # the name `docker ps` shows

Run it on the server. It needs only this file, Docker and Python, and changes nothing. Root is for the last part,
which tries from inside the container's network to open a connection to the internet and to look a name up.
"""
import argparse
import json
import os
import subprocess
import tarfile

LOOPBACK = ('127.0.0.1', '::1')
# Run in the container's network. The first line shows that the probe itself works.
PROBE = '''
import socket
def works(attempt):
    try: return bool(attempt())
    except OSError: return False
def opens(address): return lambda: socket.create_connection(address, 4)
def lookup():
    ask = socket.socket(socket.AF_INET, socket.SOCK_DGRAM); ask.settimeout(4)
    ask.sendto(bytes.fromhex('123401000001000000000000') + b'\\x07example\\x03com\\x00\\x00\\x01\\x00\\x01', ('127.0.0.11', 53))
    return int.from_bytes(ask.recv(512)[6:8], 'big')
print(works(opens(('127.0.0.1', 8080))), works(opens(('1.1.1.1', 443))), works(lookup))
'''


def settings(info):
    """What `docker inspect` says that is looser than the stack's compose.yaml."""
    host = info['HostConfig']
    wrong = [message for bad, message in (
        (host.get('Privileged'), 'it is privileged, which makes it root on this server'),
        (info['Config'].get('User', '').split(':')[0] in ('', '0', 'root'), 'it runs as root'),
        (not host.get('ReadonlyRootfs'), 'its disk can be written to'),
        ('ALL' not in (host.get('CapDrop') or []) or host.get('CapAdd'), 'it keeps Linux capabilities'),
        (not any(option.startswith('no-new-privileges') and not option.endswith('false') for option in host.get('SecurityOpt') or []),
         'a program in it could gain privileges'),
        (not host.get('Memory') or not host.get('NanoCpus') or not host.get('PidsLimit'), 'it has no limit on memory, CPU or processes'),
        (host.get('NetworkMode') == 'host', "it shares this server's network"),
    ) if bad]
    wrong += [f'it can see {mount.get("Source") or mount["Type"]} of this server' for mount in info.get('Mounts') or [] if mount['Type'] != 'tmpfs']
    ports = [bind for binds in (info['NetworkSettings'].get('Ports') or {}).values() for bind in binds or []]
    wrong += [f'port {bind["HostPort"]} answers on {bind["HostIp"] or "every address"}, not only on this server itself'
              for bind in ports if bind['HostIp'] not in LOOPBACK]
    return wrong


def contents(files):
    """What is in the image besides Nginx, its libraries and files to read."""
    wrong = []
    for file in files:
        name = file.name.removeprefix('./')
        if not file.isfile() or not file.size:
            continue                                     # Docker's own empty placeholders are among these
        if file.mode & 0o6000:
            wrong.append(f'{name} runs as its owner')
        if file.mode & 0o022:
            wrong.append(f'{name} can be changed')
        if file.mode & 0o111 and name != 'usr/sbin/nginx' and '.so' not in name:
            wrong.append(f'{name} is a program Nginx does not need')
    return wrong


def reach(pid):
    done = subprocess.run(['nsenter', '--target', str(pid), '--net', 'python3', '-c', PROBE], capture_output=True, text=True, check=True)
    viewer, internet, names = (word == 'True' for word in done.stdout.split())
    return [message for bad, message in (
        (not viewer, 'the viewer does not answer inside its own network'),
        (internet, 'it can open connections to the internet'),
        (names, 'it can look names up'),
    ) if bad]


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('name')
    name = parser.parse_args().name
    info = json.loads(subprocess.run(['docker', 'inspect', '--type', 'container', name], capture_output=True, check=True).stdout)[0]
    found = settings(info)
    with subprocess.Popen(['docker', 'export', name], stdout=subprocess.PIPE) as export:
        with tarfile.open(fileobj=export.stdout, mode='r|') as files:
            found += contents(files)
    passed = 'holds only what it serves with and has no other powers'
    if os.geteuid() == 0:
        found += reach(info['State']['Pid'])
        passed += ', and it can start no connection to the internet'
    else:
        print('SKIPPED: what it can reach. Run this with sudo to check that too.')
    print('\n'.join(found) if found else f'PASS: {name} {passed}')
    raise SystemExit(bool(found))


if __name__ == '__main__':
    main()

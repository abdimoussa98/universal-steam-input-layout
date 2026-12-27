"""What the container check says of the stack as it is now, and of one that was never updated."""
import tarfile
import unittest

from check_container import contents, settings


def container(**host):
    return dict(Config={'User': '101:101'}, Mounts=[], NetworkSettings={'Ports': {'8080/tcp': [{'HostIp': '127.0.0.1', 'HostPort': '18091'}]}},
                HostConfig=dict(Privileged=False, ReadonlyRootfs=True, CapDrop=['ALL'], CapAdd=None, SecurityOpt=['no-new-privileges:true'],
                                Memory=100663296, NanoCpus=500000000, PidsLimit=32, NetworkMode='viewer_closed') | host)


def file(name, mode, size=1, kind=tarfile.REGTYPE):
    found = tarfile.TarInfo(name)
    found.mode, found.size, found.type = mode, size, kind
    return found


class Settings(unittest.TestCase):
    def test_the_stack_as_it_is_now_passes(self):
        self.assertEqual(settings(container()), [])

    def test_a_stack_from_before_the_limits_does_not(self):
        old = container(ReadonlyRootfs=False, CapDrop=None, SecurityOpt=None, Memory=0, NanoCpus=0, PidsLimit=None)
        old['NetworkSettings']['Ports']['8080/tcp'] = [{'HostIp': '0.0.0.0', 'HostPort': '18091'}, {'HostIp': '::', 'HostPort': '18091'}]
        self.assertEqual(len(settings(old)), 6)
        self.assertIn('port 18091 answers on 0.0.0.0, not only on this server itself', settings(old))

    def test_each_way_to_the_server_is_named(self):
        for change, said in ((dict(Privileged=True), 'privileged'), (dict(CapAdd=['NET_ADMIN']), 'capabilities'),
                             (dict(NetworkMode='host'), 'network'), (dict(SecurityOpt=['no-new-privileges:false']), 'privileges')):
            self.assertEqual([said in line for line in settings(container(**change))], [True], change)
        self.assertEqual(settings(container() | {'Config': {'User': ''}}), ['it runs as root'])
        self.assertEqual(settings(container() | {'Mounts': [{'Type': 'bind', 'Source': '/var/run/docker.sock'}]}),
                         ['it can see /var/run/docker.sock of this server'])


class Contents(unittest.TestCase):
    def test_nginx_its_libraries_and_the_page_are_all_there_is(self):
        self.assertEqual(contents([
            file('usr/sbin/nginx', 0o555), file('lib/ld-musl-x86_64.so.1', 0o555), file('usr/share/nginx/html/index.html', 0o444),
            file('.dockerenv', 0o755, size=0), file('tmp', 0o1777, size=0, kind=tarfile.DIRTYPE)]), [])

    def test_a_shell_or_a_file_that_can_change_is_found(self):
        self.assertEqual(contents([file('bin/busybox', 0o755), file('./etc/nginx/nginx.conf', 0o666), file('usr/bin/su', 0o4755)]), [
            'bin/busybox is a program Nginx does not need', 'etc/nginx/nginx.conf can be changed',
            'usr/bin/su runs as its owner', 'usr/bin/su is a program Nginx does not need'])


if __name__ == '__main__':
    unittest.main()

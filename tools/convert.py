#!/usr/bin/env python3
"""Convert: make a controller's four layouts from an Ibex release by that controller's rules (R177).

Ibex, the Steam Controller 2, is the base layout. Neptune's (the Steam Deck's), the DualSense Edge's and the generic layouts are
made from an Ibex snapshot by the rules in steam_layout/convert.py (Layer Definition of Done section 12) and never
edited by hand. This writes `<controller>/<stem>_latest.json` , always and hold gyro (R190) for both variants; export the VDFs and save the
snapshot after (docs/publishing.md).

    python3 -m tools.convert neptune                  # from the newest Ibex snapshot
    python3 -m tools.convert generic
    python3 -m tools.convert dse --ibex 1.0           # from versions/ibex/1.0/
    python3 -m tools.convert dse --version 1.1        # the version to write (default below)
    python3 -m tools.convert neptune --check          # exit 1 if the working layouts are not that conversion

The version: the controller's latest release when the conversion is the same as that release, with no layout more, so
a controller that did not change keeps its version; otherwise the next one after its latest release (a tag). Before its first tag:
the next after the last version built directly (Neptune: 90.75), or the controller's first version (1.0).

Exit codes: 0 = written, or up to date with --check; 1 = --check found a difference; 2 = invalid input.
"""
import argparse
import json
import sys

from steam_layout import controllers, convert
from tools import release


def ibex_versions():
    """The Ibex versions with a snapshot of every layout they have, oldest first."""
    folder = controllers.BASE.versions
    found = [path.name for path in folder.iterdir() if path.is_dir() and controllers.VERSION.match(path.name)
             and all(controllers.BASE.snapshot(v, path.name, gyro=g).exists()
                     for g, v in controllers.BASE.layouts(path.name))] \
        if folder.is_dir() else []
    return sorted(found, key=controllers.version_key)


def latest_release(controller):
    released = [version for _, name, version in release.tags() if name == controller.name]
    return max(released, key=controllers.version_key) if released else None


def default_version(controller, made):
    """The version to write: see the module's text. `made(version)` converts with that version in the titles."""
    latest = latest_release(controller)
    if latest:
        saved = {key: controller.snapshot(key[1], latest, gyro=key[0]) for key in controller.layouts(latest)}
        unchanged = made(controllers.next_version(latest)).keys() == saved.keys() and all(
            path.exists() and made(latest)[key] == json.loads(path.read_text(encoding="utf-8"))
            for key, path in saved.items())
        return latest if unchanged else controllers.next_version(latest)
    if controller.built_until:
        return controllers.next_version(controller.built_until)
    return controller.first_version


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("controller", help="neptune, dse or generic")
    parser.add_argument("--ibex", help="the Ibex version to convert (default: the newest snapshot)")
    parser.add_argument("--version", help="the version to write (default: see above)")
    parser.add_argument("--check", action="store_true", help="compare with the working layouts; write nothing")
    args = parser.parse_args()
    try:
        controller = controllers.get(args.controller)
        if controller.base:
            raise ValueError("Ibex is the base layout: a builder writes it (docs/building.md)")
        versions = ibex_versions()
        base = args.ibex or (versions[-1] if versions else None)
        if base is None or base not in versions:
            raise ValueError(f"no complete Ibex snapshot {base or ''} under versions/ibex/")
        sources = {(gyro, variant): json.loads(controllers.BASE.snapshot(variant, base, gyro=gyro)
                                               .read_text(encoding="utf-8"))
                   for gyro, variant in controllers.BASE.layouts(base)}
        cache = {}

        def layouts(version):                                    # an older Ibex release has always gyro only
            return [(gyro, variant) for gyro, variant in controller.layouts(version) if (gyro, variant) in sources]

        def made(version):
            if version not in cache:
                cache[version] = {(gyro, variant): convert.convert(
                    sources[convert.source_gyro(controller, gyro), variant], controller.name, variant, version, gyro)
                    for gyro, variant in layouts(version)}
            return {key: data for key, (data, _) in cache[version].items()}

        if args.check:
            version = args.version or release.working_version(controller)
            working = {(gyro, variant): controller.working_json(variant, gyro) for gyro, variant in layouts(version)}
            if not all(path.exists() for path in working.values()):
                raise ValueError(f"{controller.name}/ lacks a working layout")
            current = {key: json.loads(path.read_text(encoding="utf-8")) for key, path in working.items()}
            stale = [key for key in working if made(version)[key] != current[key]]
            for key in stale:
                print(f"  {working[key].relative_to(controllers.ROOT)} is not the conversion of ibex {base}")
            print(f"Conversion check {controller.name} {version} from ibex {base}:",
                  "up to date" if not stale else f"{len(stale)} layout(s) differ")
            return 1 if stale else 0
        version = args.version or default_version(controller, made)
        controllers.version_key(version)
        made(version)
        controller.directory.mkdir(exist_ok=True)
        for (gyro, variant), (data, report) in cache[version].items():
            path = controller.working_json(variant, gyro)
            path.write_text(convert.dumps(data), encoding="utf-8")
            print(f"{path.relative_to(controllers.ROOT)}: {data['controller_mappings']['title']}, from ibex {base}")
            for line in report:
                print(f"  {line}")
    except (OSError, ValueError, KeyError, release.Problem) as error:
        print(f"Convert error: {error}", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())

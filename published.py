"""Exits 0 if the F-Droid repo's index lists <package> at <versionCode>. Usage: published.py <repo url> <package> <versionCode>"""

import json
import sys
import urllib.request

repo, package, version_code = sys.argv[1], sys.argv[2], int(sys.argv[3])
index = json.load(urllib.request.urlopen(f"{repo}/index-v2.json"))
versions = index["packages"].get(package, {}).get("versions", {}).values()
sys.exit(0 if version_code in [v["manifest"]["versionCode"] for v in versions] else 1)

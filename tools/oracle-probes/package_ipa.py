#!/usr/bin/env python3
"""Package the oracle probe executable as an .ipa fixture.

The probe links Foundation by its real install name; the
runtime serves it from the guest system image + host HLE,
exactly like a real app's Foundation imports.
"""
import sys
import zipfile

INFO = """<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
\t<key>CFBundleExecutable</key>
\t<string>OracleProbes</string>
\t<key>CFBundleIdentifier</key>
\t<string>com.example.oracleprobes</string>
\t<key>CFBundleName</key>
\t<string>OracleProbes</string>
\t<key>CFBundleShortVersionString</key>
\t<string>1.0</string>
\t<key>CFBundleVersion</key>
\t<string>1</string>
\t<key>MinimumOSVersion</key>
\t<string>14.0</string>
</dict>
</plist>
"""


def main() -> None:
    exe_path, out_path = sys.argv[1], sys.argv[2]
    exe = open(exe_path, "rb").read()
    with zipfile.ZipFile(out_path, "w", zipfile.ZIP_DEFLATED) as z:
        zi = zipfile.ZipInfo("Payload/OracleProbes.app/OracleProbes")
        zi.external_attr = 0o755 << 16
        z.writestr(zi, exe)
        z.writestr("Payload/OracleProbes.app/Info.plist", INFO)
        z.writestr("Payload/OracleProbes.app/PkgInfo", b"APPL????")


if __name__ == "__main__":
    main()

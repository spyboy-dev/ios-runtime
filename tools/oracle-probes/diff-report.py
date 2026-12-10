#!/usr/bin/env python3
"""Diff oracle fixtures against this runtime's outputs.

Reads fixtures/expected-ios<release>.txt (ipswrun, real iOS)
and fixtures/ours.txt (this runtime under qemu), compares
case by case, and writes DIFF-REPORT.md. Every mismatch is a
registry "real" claim that is wrong or incomplete; the
report lists them with both values so each can be filed and
fixed against the oracle, not against a guess.

Exit status: 0 when the diff ran (mismatches are findings,
not harness failures), 1 when an input is missing.
"""
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent

CASE_NOTES = {
    "s01": "NSString intValue skips leading space, stops at junk",
    "s02": "NSString intValue on overflow (clamp vs wrap)",
    "s03": "NSString doubleValue parses exponent prefix",
    "s04": "NSString boolValue: YES/t/2/false/'  y'",
    "s05": "rangeOfString: with empty needle",
    "s06": "componentsSeparatedByString: with empty separator",
    "s07": "componentsSeparatedByString: trailing separator keeps empty tail",
    "s08": "stringByReplacingOccurrencesOfString: overlapping matches",
    "s09": "uppercaseString on U+00DF (sharp s): length + value",
    "s10": "caseInsensitiveCompare: ordering",
    "s11": "hasPrefix: with empty prefix",
    "s12": "UTF-16 length + substringFromIndex: across a surrogate pair",
    "n01": "NSNumber(double 0.1) stringValue",
    "n02": "NSNumber(double 1e20) stringValue",
    "n03": "NSNumber(float 0.1) stringValue",
    "n04": "NSNumber(bool YES) stringValue",
    "n05": "NSNumber compare: int vs double, equal cross-type",
    "a01": "indexOfObject: matches by isEqual:, not identity",
    "a02": "firstObject on empty array",
    "a03": "componentsJoinedByString: with NSNumber elements",
    "d01": "dictionaryWithObjects:forKeys: duplicate key winner",
    "d02": "objectForKey: missing key + count",
    "t01": "NSCalendar Gregorian/UTC components of 2024-02-29 12:00Z",
    "t02": "dateByAddingUnit: month +1 from Jan 31 (clamp vs roll)",
    "u01": "NSURL parse: scheme/host/port/path/query/fragment normalization",
    "u02": "NSURL relative resolution ../x",
    "u03": "URLWithString: with literal space (nil vs encoded)",
    "c01": "decimalDigitCharacterSet: U+00B2 (No) vs U+0660 (Nd)",
    "c02": "letterCharacterSet U+00DF; alphanumeric U+005F",
    "f01": "NSNumberFormatter decimal en_US_POSIX grouping",
    "f02": "NSNumberFormatter percent 0.255 rounding",
    "f03": "NSDateFormatter fixed format UTC en_US_POSIX",
}


def load(path: Path) -> dict:
    cases = {}
    for line in path.read_text().splitlines():
        parts = line.split(" ", 2)
        if len(parts) == 3 and parts[0] == "CASE":
            cases[parts[1]] = parts[2]
    return cases


def main() -> int:
    release = sys.argv[1] if len(sys.argv) > 1 else "18.7.12"
    expected_path = HERE / "fixtures" / f"expected-ios{release}.txt"
    ours_path = HERE / "fixtures" / "ours.txt"
    for path in (expected_path, ours_path):
        if not path.is_file():
            print(f"missing {path}", file=sys.stderr)
            return 1
    expected = load(expected_path)
    ours = load(ours_path)

    ids = sorted(set(expected) | set(ours))
    mismatches = []
    missing_ours = []
    missing_expected = []
    matched = 0
    for case_id in ids:
        if case_id == "done":
            continue
        if case_id not in ours:
            missing_ours.append(case_id)
        elif case_id not in expected:
            missing_expected.append(case_id)
        elif expected[case_id] != ours[case_id]:
            mismatches.append(case_id)
        else:
            matched += 1

    total = len([i for i in ids if i != "done"])
    lines = [
        "# Oracle probe diff report",
        "",
        f"Oracle: ipswrun against iOS {release} (real Foundation).",
        "Ours: this runtime under qemu-aarch64 (guest dylibs + host HLE).",
        f"Cases: {total}. Matched: {matched}. Mismatched: {len(mismatches)}.",
        "",
    ]
    if mismatches:
        lines += [
            "## Mismatches (registry \"real\" claims to fix)",
            "",
            "| Case | Semantics | iOS (oracle) | Ours |",
            "| --- | --- | --- | --- |",
        ]
        for case_id in mismatches:
            note = CASE_NOTES.get(case_id, "")
            lines.append(
                f"| {case_id} | {note} | `{expected[case_id]}` | `{ours[case_id]}` |"
            )
        lines.append("")
    else:
        lines += ["## Mismatches", "", "None. Every case matched the oracle.", ""]
    if missing_ours:
        lines += [
            "## Missing on our side (probe did not reach or emit)",
            "",
            ", ".join(f"`{c}`" for c in missing_ours),
            "",
        ]
    if missing_expected:
        lines += [
            "## Missing on oracle side",
            "",
            ", ".join(f"`{c}`" for c in missing_expected),
            "",
        ]
    lines += ["## Matched cases", ""]
    matched_ids = [
        c
        for c in ids
        if c != "done" and c in expected and c in ours and expected[c] == ours[c]
    ]
    lines.append(", ".join(f"`{c}`" for c in matched_ids) or "None.")
    lines.append("")

    out = HERE / "DIFF-REPORT.md"
    out.write_text("\n".join(lines))
    print(
        f"{matched}/{total} matched, {len(mismatches)} mismatched, "
        f"{len(missing_ours)} missing ours -> {out}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

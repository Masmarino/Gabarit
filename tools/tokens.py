#!/usr/bin/env python3
"""Writes every platform's tokens from tokens/gabarit.json. `--check` fails when a generated file is out of date."""
import sys

from gabarit_tokens.source import AMBIANCES, ROOT
from gabarit_tokens.tone import EDGE_MINIMUM, TEXT_MINIMUM
from gabarit_tokens.web import web_ground_ts, web_grounds, web_palette, web_themes
from gabarit_tokens.swift import swift_apple, swift_common
from gabarit_tokens.kotlin import kotlin, kotlin_motion, kotlin_symbols, kotlin_text
from gabarit_tokens.rust import rust
from gabarit_tokens.check import check_grounds

OUTPUTS = {
    "projects/gabarit/src/lib/tokens/_palette.scss": web_palette,
    "projects/gabarit/src/lib/tokens/_themes.scss": web_themes,
    "projects/gabarit/src/lib/tokens/_grounds.scss": web_grounds,
    "projects/gabarit/ground/ground-tokens.ts": web_ground_ts,
    "swift/GabaritCommon/GTokens.swift": swift_common,
    "swift/GabaritApple/Foundations/GTokens+SwiftUI.swift": swift_apple,
    "android/gabarit/src/main/kotlin/com/masmarino/gabarit/foundations/GTokens.kt": kotlin,
    "android/gabarit/src/main/kotlin/com/masmarino/gabarit/foundations/GText.kt": kotlin_text,
    "android/gabarit/src/main/kotlin/com/masmarino/gabarit/foundations/GSymbols.kt": kotlin_symbols,
    "android/gabarit/src/main/kotlin/com/masmarino/gabarit/foundations/GMotion.kt": kotlin_motion,
    "rust/gabarit-gpui/src/foundations/tokens.rs": rust,
}


def main() -> int:
    check = "--check" in sys.argv
    stale = []
    for path, produce in OUTPUTS.items():
        file = ROOT / path
        content = produce()
        if check:
            if not file.exists() or file.read_text(encoding="utf-8") != content:
                stale.append(path)
        else:
            file.parent.mkdir(parents=True, exist_ok=True)
            file.write_text(content, encoding="utf-8")
    problems = check_grounds()
    if problems:
        print("The ambiances' contrast (tokens/gabarit.json, ground.ambiances):\n  " + "\n  ".join(problems))
        return 1
    if stale:
        print("Out of date, run python3 tools/tokens.py:\n  " + "\n  ".join(stale))
        return 1
    print("Tokens: " + ("up to date" if check else f"{len(OUTPUTS)} files written")
          + f"; {len(AMBIANCES)} ambiances hold {TEXT_MINIMUM}:1 and {EDGE_MINIMUM}:1")
    return 0


if __name__ == "__main__":
    sys.exit(main())

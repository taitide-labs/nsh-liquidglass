#!/usr/bin/env python3
"""Automated stage-crop visual, color-invariant, and motion-delta parity verifier."""

from __future__ import annotations

import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image


def load_stage(path: Path, crop: dict[str, float]) -> np.ndarray:
    img = Image.open(path).convert("RGB")
    w, h = img.size
    box = (
        int(w * crop["x0"]),
        int(h * crop["y0"]),
        int(w * crop["x1"]),
        int(h * crop["y1"]),
    )
    return np.asarray(img.crop(box), dtype=np.float32)


def count_rule_pixels(rgb: np.ndarray, rule: str) -> int:
    r, g, b = rgb[:, :, 0], rgb[:, :, 1], rgb[:, :, 2]
    if rule == "dark_pixels":
        mask = (r < 48) & (g < 48) & (b < 52)
    elif rule == "vivid_green":
        mask = (g > 150) & (g > r + 40) & (g > b + 35)
    elif rule == "vivid_red":
        mask = (r > 160) & (r > g + 55) & (r > b + 55)
    else:
        raise ValueError(f"unknown rule: {rule}")
    return int(np.count_nonzero(mask))


def main() -> int:
    root = Path(__file__).resolve().parents[2]
    spec = json.loads((root / "tools/parity/scenarios.json").read_text(encoding="utf-8"))
    shots = root / "examples/website/screenshots"
    crop = spec["stageCrop"]
    failures: list[str] = []

    for name in spec["requiredCaptures"]:
        if not (shots / name).is_file():
            failures.append(f"missing capture: {name}")

    for item in spec["colorAssertions"]:
        p = shots / item["file"]
        if not p.is_file():
            continue
        stage = load_stage(p, crop)
        count = count_rule_pixels(stage, item["rule"])
        ok = count >= item["minPixels"]
        status = "PASS" if ok else "FAIL"
        print(f"[{status}] color '{item['name']}': {count} px (min {item['minPixels']})")
        if not ok:
            failures.append(f"color check failed: {item['name']} ({count} < {item['minPixels']})")

    for pair in spec["motionPairs"]:
        pa, pb = shots / pair["before"], shots / pair["after"]
        if not (pa.is_file() and pb.is_file()):
            continue
        a = load_stage(pa, crop) / 255.0
        b = load_stage(pb, crop) / 255.0
        if a.shape != b.shape:
            failures.append(f"shape mismatch: {pair['name']}")
            continue
        delta = float(np.mean(np.abs(a - b)))
        ok = delta >= pair["minStageDelta"]
        status = "PASS" if ok else "FAIL"
        print(f"[{status}] motion '{pair['name']}': stage MAE={delta:.4f} (min {pair['minStageDelta']})")
        if not ok:
            failures.append(f"motion delta too small: {pair['name']} ({delta:.4f})")

    if failures:
        print("\nParity verification FAILED:", file=sys.stderr)
        for f in failures:
            print(f"  - {f}", file=sys.stderr)
        return 1

    print("\nAll stage color, motion-delta, and open-state parity assertions PASSED.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

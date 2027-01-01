"""Verify v0.4 Batch C3 controls (`K-045 KitInlineRename`, `K-046 KitPropertyGrid`,
`K-047 KitInspectorPanel`, and `K-048 KitMarkdownView`) in the standalone `kit-only`
consumer (`--features inspector,rich-text` without `graph`!) across Light/Dark themes
and 200% / 125% DPI scales.
"""

from io import BytesIO
import json
import os
from pathlib import Path
import re
import signal
import subprocess
import tempfile
import time

from PIL import Image, ImageCms


ROOT = Path(__file__).resolve().parents[2]
TARGET = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")).resolve()
APP = TARGET / "debug/examples/inspector_controls"
REMOTE = Path(os.environ.get("MAKEPAD_REMOTE_BIN", TARGET / "tools/bin/makepad-remote"))


def srgb(path):
    with Image.open(path) as image:
        rgb = image.convert("RGB")
        if data := image.info.get("icc_profile"):
            return ImageCms.profileToProfile(
                rgb,
                ImageCms.getOpenProfile(BytesIO(data)),
                ImageCms.createProfile("sRGB"),
                renderingIntent=ImageCms.Intent.RELATIVE_COLORIMETRIC,
                outputMode="RGB",
            )
        return rgb


def wait_for_socket(proc, log):
    deadline = time.monotonic() + 45
    while proc.poll() is None and time.monotonic() < deadline:
        match = re.search(rb"\[makepad-remote\] pid=\d+ .*?socket=(\S+)\n", log.read_bytes())
        if match:
            return os.fsdecode(match[1])
        time.sleep(0.05)
    raise RuntimeError(f"inspector_controls failed to start, exit code {proc.poll()}. See {log}")


def run_scale(scale):
    for binary in (APP, REMOTE):
        if not binary.is_file():
            raise SystemExit(f"Build {binary} first")
    artifacts = TARGET / "scenarios"
    artifacts.mkdir(parents=True, exist_ok=True)
    tag = str(scale).replace(".", "p")
    output = Path(tempfile.mkdtemp(prefix=f"inspector-c3-{tag}x-", dir=artifacts))
    print(f"Artifacts ({scale}x): {output}", flush=True)
    log = output / "inspector_controls.log"

    with log.open("wb") as stderr:
        proc = subprocess.Popen(
            [APP, "--remote", "--virtual-clock", "--window", f"1140x740@{scale}", "--seed", "1"],
            env=dict(
                os.environ,
                MAKEPAD_HIDE_WINDOWS="1",
                MAKEPAD_MUTE="1",
                MAKEPAD_A11Y="1",
            ),
            cwd=ROOT,
            start_new_session=True,
            stdout=stderr,
            stderr=stderr,
        )
        try:
            socket = wait_for_socket(proc, log)

            def remote(*args):
                res = subprocess.run(
                    [REMOTE, "app", socket, *args], capture_output=True, text=True, timeout=40
                )
                if res.returncode:
                    raise RuntimeError(f"{args}: {res.stdout} {res.stderr}")
                return json.loads(res.stdout)

            def settle(max_iters=20):
                remote("step", "frames=4", "wait_loads=1")
                for _ in range(max_iters):
                    st = remote("settled")
                    if st["settled"]:
                        return
                    remote("step", "frames=4", "wait_loads=1")

            def nodes():
                return [n for t in remote("ui", "json=1")["trees"] for n in t["nodes"]]

            def by_suffix(suffix):
                hits = [
                    n
                    for n in nodes()
                    if n.get("path", "") == suffix or n.get("path", "").endswith(f".{suffix}")
                ]
                if len(hits) != 1:
                    raise AssertionError(f"Expected one {suffix!r}, found {len(hits)}")
                return hits[0]

            def click_node(node):
                x, y, w, h = node["bounds"]
                remote("click", f"x={x + w / 2}", f"y={y + h / 2}", "wait=1")
                settle()

            def click_button(name):
                hits = [n for n in nodes() if n["role"] == "button" and n["name"] == name]
                if not hits:
                    raise AssertionError(f"Missing button {name!r}")
                click_node(hits[0])

            deadline = time.monotonic() + 30
            while True:
                try:
                    remote("step", "frames=2", "wait_loads=1")
                    remote("ui", "wait", "q=path=inspector", "timeout_ms=750", "json=1")
                    break
                except RuntimeError as error:
                    if not any(
                        s in str(error).lower()
                        for s in ("no window", "no tree yet", "ui wait timed out")
                    ):
                        raise
                if time.monotonic() >= deadline:
                    raise RuntimeError("inspector_controls did not publish its UI tree")
                time.sleep(0.1)
            settle()

            # 1. K-045 InlineRename: reject preserves draft & edit mode, Escape cancels, delete cleans up:
            click_button("Reject Rename: OFF")
            click_button("Edit Rename")
            remote("text", "t=Normalize_v2", "wait=1")
            remote("key", "k=press", "c=ReturnKey", "wait=1")
            settle()
            rn1 = by_suffix("rename_status")["name"]
            if "editing=true" not in rn1 or "err=DuplicateName" not in rn1:
                raise AssertionError(f"Expected rejected rename to stay editing with error: {rn1!r}")

            remote("key", "k=press", "c=Escape", "wait=1")
            settle()
            rn2 = by_suffix("rename_status")["name"]
            if "editing=false" not in rn2 or "Feature Normalize" not in rn2:
                raise AssertionError(f"Expected Escape to cancel & restore original name: {rn2!r}")

            click_button("Edit Rename")
            click_button("Delete Target")
            if "editing=false" not in by_suffix("rename_status")["name"]:
                raise AssertionError("Deleting active target failed to clean up edit session")

            # 2. K-046 PropertyGrid: Mixed (`A=1, B=2`) writes 0 on open, batch edit to 3 emits 1 commit:
            if "commits=0 par=Mixed" not in by_suffix("grid_status")["name"]:
                raise AssertionError(f"Unexpected initial Mixed status: {by_suffix('grid_status')['name']!r}")
            click_button("Batch Parallelism=3")
            if "commits=1 par=3" not in by_suffix("grid_status")["name"]:
                raise AssertionError(f"Batch edit to 3 failed: {by_suffix('grid_status')['name']!r}")

            # 3. K-047 InspectorPanel: dirty switch guard + stale async A error discarded after switching to B!
            click_button("Stage A Async")
            click_button("Select Target B")
            ip1 = by_suffix("insp_status")["name"]
            if "active=n-norm" not in ip1 or "pending_switch=true" not in ip1:
                raise AssertionError(f"Dirty switch guard failed to block switch to B: {ip1!r}")

            # Click inline "Discard" inside inspector pending-switch banner:
            click_node(by_suffix("inspector.switch_discard_btn"))
            ip2 = by_suffix("insp_status")["name"]
            if "active=n-audit" not in ip2 or "pending_switch=false" not in ip2:
                raise AssertionError(f"Discard & switch to B failed: {ip2!r}")

            click_button("Late A Error")
            ip3 = by_suffix("insp_status")["name"]
            if "active=n-audit" not in ip3 or "stale_discarded=1" not in ip3 or "err=none" not in ip3:
                raise AssertionError(f"Late async result from A polluted B: {ip3!r}")

            # 4. K-048 MarkdownView: line-number-free code copy, host link intent, blocked link, doc switch:
            click_button("Copy rust")
            click_button("Architecture Docs ↗")
            md1 = by_suffix("md_status")["name"]
            if "copied_no_nums=true" not in md1 or "last_link=https://ui.shadcn.com/docs" not in md1:
                raise AssertionError(f"MarkdownView copy/link intent failed: {md1!r}")

            click_button("⚠ Dangerous Script Link (Blocked)")
            if "blocked:javascript:alert(1)" not in by_suffix("md_status")["name"]:
                raise AssertionError(
                    f"Blocked link degradation failed: {by_suffix('md_status')['name']!r}"
                )

            click_button("Switch Doc")
            if "epoch=3" not in by_suffix("md_status")["name"]:
                raise AssertionError(f"Doc switch epoch bump failed: {by_suffix('md_status')['name']!r}")

            # 5. Restore clean visual presentation, assert `Echoes: 0`, and capture Light & Dark screenshots:
            click_button("Restore All")
            if by_suffix("echo_status")["name"] != "Echoes: 0":
                raise AssertionError(f"Expected Echoes: 0, got {by_suffix('echo_status')['name']!r}")

            light_png = output / "light.png"
            remote("grab", f"out={light_png}")
            img_l = srgb(light_png)
            if all(hi - lo < 24 for lo, hi in img_l.getextrema()):
                raise AssertionError("Light screenshot rendered blank")

            click_button("Toggle theme")
            settle()
            dark_png = output / "dark.png"
            remote("grab", f"out={dark_png}")
            img_d = srgb(dark_png)
            if all(hi - lo < 24 for lo, hi in img_d.getextrema()):
                raise AssertionError("Dark screenshot rendered blank")

            remote("quit")
            proc.wait(timeout=10)
        finally:
            if proc.poll() is None:
                os.killpg(proc.pid, signal.SIGTERM)
                proc.wait(timeout=5)

    raw_log = log.read_text(errors="replace")
    if "panicked at" in raw_log:
        raise AssertionError(f"Panic detected in inspector_controls.log:\n{raw_log[:1200]}")
    return output


def main():
    out = [run_scale(2.0), run_scale(1.25)]
    print("inspector_controls (C3): PASS (2.0x & 1.25x)", flush=True)
    return out


if __name__ == "__main__":
    main()

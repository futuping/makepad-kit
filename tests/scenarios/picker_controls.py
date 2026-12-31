"""Verify v0.5 Batch D2 `pickers` controls (`K-051 KitDatePicker`, `K-052 KitTimePicker`,
`K-053 KitColorPicker`, `K-054 KitTagInput`) in the standalone `kit-only` consumer
(`--features pickers` solo!) across Light/Dark themes and 200% / 125% DPI scales.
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
APP = TARGET / "debug/examples/picker_controls"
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
    raise RuntimeError(f"picker_controls failed to start, exit code {proc.poll()}. See {log}")


def run_scale(scale):
    for binary in (APP, REMOTE):
        if not binary.is_file():
            raise SystemExit(f"Build {binary} first")
    artifacts = TARGET / "scenarios"
    artifacts.mkdir(parents=True, exist_ok=True)
    tag = str(scale).replace(".", "p")
    output = Path(tempfile.mkdtemp(prefix=f"pickers-d2-{tag}x-", dir=artifacts))
    print(f"Artifacts ({scale}x): {output}", flush=True)
    log = output / "picker_controls.log"

    with log.open("wb") as stderr:
        proc = subprocess.Popen(
            [APP, "--remote", "--virtual-clock", "--window", f"1140x760@{scale}", "--seed", "1"],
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
                    remote("ui", "wait", "q=path=dp_single", "timeout_ms=750", "json=1")
                    break
                except RuntimeError as error:
                    if not any(
                        s in str(error).lower()
                        for s in ("no window", "no tree yet", "ui wait timed out")
                    ):
                        raise
                if time.monotonic() >= deadline:
                    raise RuntimeError("picker_controls did not publish its UI tree")
                time.sleep(0.1)
            settle()

            # 1. K-051 DatePicker: leap 2024-02-29 valid, 2025-02-29 & crossed range rejected,
            #    month-end clamp 2025-01-31 +1m -> 2025-02-28, calendar popup keyboard Escape:
            if "val=2024-02-29 range=2024-02-28..2024-03-04" not in by_suffix("dp_status")["name"]:
                raise AssertionError(f"Unexpected initial date status: {by_suffix('dp_status')['name']!r}")

            click_button("Reject 2025-02-29")
            click_button("Crossed Range")
            dp_s = by_suffix("dp_status")["name"]
            if "val=2024-02-29 range=2024-02-28..2024-03-04" not in dp_s or "rejects=2" not in dp_s:
                raise AssertionError(f"Invalid leap/crossed range polluted committed state: {dp_s!r}")

            click_button("Jan 31 +1m Clamp")
            if "val=2025-02-28" not in by_suffix("dp_status")["name"]:
                raise AssertionError(f"Month-end clamp failed: {by_suffix('dp_status')['name']!r}")

            click_node(by_suffix("dp_single.control_row.trigger_btn"))
            if "open=true" not in by_suffix("dp_status")["name"]:
                raise AssertionError("Calendar popup did not open")
            # Real pointer click on a calendar cell inside the open DatePicker popup:
            dp_inp = by_suffix("dp_single.control_row.input")["bounds"]
            remote("click", f"x={dp_inp[0] + 108}", f"y={dp_inp[1] + dp_inp[3] + 4 + 132}", "wait=1")
            settle()
            dp_after_click = by_suffix("dp_status")["name"]
            if "open=false" not in dp_after_click or "val=2025-02-28" in dp_after_click:
                raise AssertionError(f"Clicking a calendar cell inside DatePicker popup failed: {dp_after_click!r}")

            click_node(by_suffix("dp_single.control_row.trigger_btn"))
            remote("key", "k=press", "c=ArrowRight", "wait=1")
            remote("key", "k=press", "c=Escape", "wait=1")
            settle()
            if "open=false" not in by_suffix("dp_status")["name"]:
                raise AssertionError(f"Calendar Escape did not close popup: {by_suffix('dp_status')['name']!r}")

            # 2. K-052 TimePicker: 23:59 / 00:00 / 12:00 12h <-> 24h roundtrip + invalid 25:99 rejection:
            click_button("Toggle 12h/24h")
            if "val=11:59 PM(1439) fmt=H12" not in by_suffix("tp_status")["name"]:
                raise AssertionError(f"23:59 -> 11:59 PM failed: {by_suffix('tp_status')['name']!r}")
            click_button("Cycle 00:00/12:00/23:59")
            if "val=12:00 AM(0) fmt=H12" not in by_suffix("tp_status")["name"]:
                raise AssertionError(f"00:00 -> 12:00 AM failed: {by_suffix('tp_status')['name']!r}")
            click_button("Cycle 00:00/12:00/23:59")
            if "val=12:00 PM(720) fmt=H12" not in by_suffix("tp_status")["name"]:
                raise AssertionError(f"12:00 -> 12:00 PM failed: {by_suffix('tp_status')['name']!r}")
            click_button("Toggle 12h/24h")
            if "val=12:00(720) fmt=H24" not in by_suffix("tp_status")["name"]:
                raise AssertionError(f"12:00 PM -> 12:00 24h failed: {by_suffix('tp_status')['name']!r}")
            click_button("Reject 25:99")
            if "val=12:00(720)" not in by_suffix("tp_status")["name"] or "rejects=1" not in by_suffix("tp_status")["name"]:
                raise AssertionError(f"Invalid 25:99 polluted committed time: {by_suffix('tp_status')['name']!r}")

            # Real pointer click on a time slot row inside the open TimePicker popup:
            click_node(by_suffix("tp_main.control_row.trigger_btn"))
            tp_inp = by_suffix("tp_main.control_row.input")["bounds"]
            remote("click", f"x={tp_inp[0] + 64}", f"y={tp_inp[1] + tp_inp[3] + 4 + 48}", "wait=1")
            settle()
            tp_after_click = by_suffix("tp_status")["name"]
            if "val=12:00(720)" in tp_after_click:
                raise AssertionError(f"Clicking a time row inside TimePicker popup failed: {tp_after_click!r}")

            # 3. K-053 ColorPicker: alpha=0 preserves RGB (37,99,235), partial #256 rejected, cancel restores:
            click_button("Alpha 0%")
            cp_zero = by_suffix("cp_status")["name"]
            if "committed=#2563EB preview_rgb=(37,99,235) alpha_pm=0" not in cp_zero:
                raise AssertionError(f"Alpha 0% lost underlying RGB: {cp_zero!r}")
            click_button("Alpha 100%")
            if "preview_rgb=(37,99,235) alpha_pm=1000" not in by_suffix("cp_status")["name"]:
                raise AssertionError("Alpha 100% failed to restore exact RGB")
            click_button("Partial #256")
            if "committed=#2563EB" not in by_suffix("cp_status")["name"] or "rejects=1" not in by_suffix("cp_status")["name"]:
                raise AssertionError(f"Partial HEX polluted committed color: {by_suffix('cp_status')['name']!r}")
            click_button("Alpha 0%")
            click_button("Cancel Color")
            if "committed=#2563EB preview_rgb=(37,99,235) alpha_pm=1000" not in by_suffix("cp_status")["name"]:
                raise AssertionError("Cancel Color failed to restore preview")

            # Real pointer click inside ColorPicker SV square + Apply button:
            click_node(by_suffix("cp_main.control_row.open_btn"))
            cp_grp = by_suffix("cp_main")["bounds"]
            cp_inp = by_suffix("cp_main.control_row.input")["bounds"]
            cp_pop_x = cp_grp[0]
            cp_pop_y = cp_inp[1] + cp_inp[3] + 4
            remote("click", f"x={cp_pop_x + 44}", f"y={cp_pop_y + 38}", "wait=1")
            settle()
            remote("click", f"x={cp_pop_x + 244 - 44}", f"y={cp_pop_y + 204}", "wait=1")
            settle()
            cp_after_click = by_suffix("cp_status")["name"]
            if "committed=#2563EB" in cp_after_click:
                raise AssertionError(f"Clicking SV square + Apply inside ColorPicker popup failed: {cp_after_click!r}")

            # 4. K-054 TagInput: IME guard, paste dedup & max_tags cap, duplicate labels by stable ID,
            #    and keyboard empty-start Backspace chip removal:
            click_button("Sim IME Guard")
            if "count=2" not in by_suffix("ti_status")["name"] or "ime_guarded=true" not in by_suffix("ti_status")["name"]:
                raise AssertionError(f"IME guard failed: {by_suffix('ti_status')['name']!r}")
            click_button("Paste Burst")
            if "count=5" not in by_suffix("ti_status")["name"]:
                raise AssertionError(f"Paste dedup + max_tags=5 failed: {by_suffix('ti_status')['name']!r}")
            click_button("Dup Lee IDs")
            ti_dup = by_suffix("ti_status")["name"]
            if "u7:Lee" not in ti_dup or "u9:Lee" not in ti_dup:
                raise AssertionError(f"Duplicate display labels with distinct IDs failed: {ti_dup!r}")

            # Focus tag input with empty draft and press Backspace once -> removes strictly 1 trailing chip (`u9:Lee`):
            before_cnt = int(re.search(r"count=(\d+)", ti_dup).group(1))
            click_node(by_suffix("ti_main.frame.input"))
            remote("key", "k=press", "c=Backspace", "wait=1")
            settle()
            after_bs = by_suffix("ti_status")["name"]
            if f"count={before_cnt - 1}" not in after_bs or "u9:Lee" in after_bs or "u7:Lee" not in after_bs:
                raise AssertionError(f"Empty-start Backspace did not remove trailing chip once: {after_bs!r}")

            # 5. Reset to clean visual state (with Color Studio popup open in Light screenshot, then closed in Dark):
            click_button("Reset All")
            if by_suffix("echo_status")["name"] != "Echoes: 0":
                raise AssertionError(f"Expected Echoes: 0, got {by_suffix('echo_status')['name']!r}")

            click_node(by_suffix("cp_main.control_row.open_btn"))
            light_png = output / "light.png"
            remote("grab", f"out={light_png}")
            img_l = srgb(light_png)
            if all(hi - lo < 24 for lo, hi in img_l.getextrema()):
                raise AssertionError("Light picker_controls screenshot rendered blank")

            remote("key", "k=press", "c=Escape", "wait=1")
            settle()
            click_button("Toggle theme")
            settle()
            click_node(by_suffix("dp_single.control_row.trigger_btn"))
            dark_png = output / "dark.png"
            remote("grab", f"out={dark_png}")
            img_d = srgb(dark_png)
            if all(hi - lo < 24 for lo, hi in img_d.getextrema()):
                raise AssertionError("Dark picker_controls screenshot rendered blank")

            remote("quit")
            proc.wait(timeout=10)
        finally:
            if proc.poll() is None:
                os.killpg(proc.pid, signal.SIGTERM)
                proc.wait(timeout=5)

    raw_log = log.read_text(errors="replace")
    if "panicked at" in raw_log or "\n[E] " in raw_log or raw_log.startswith("[E] "):
        raise AssertionError(f"Runtime/shader error detected in picker_controls.log:\n{raw_log[:1600]}")
    return output


def main():
    out = [run_scale(2.0), run_scale(1.25)]
    print("picker_controls (D2): PASS (2.0x & 1.25x)", flush=True)
    return out


if __name__ == "__main__":
    main()

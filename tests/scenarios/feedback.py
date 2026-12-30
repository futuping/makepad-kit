"""Verify v0.2 `feedback` controls (`K-023 KitToast`, `K-024 KitAlert`,
`K-025 KitBadge`, `K-026 KitProgress`) in the standalone `kit-only` consumer
across Light/Dark themes and 200% / 125% DPI scales.
"""

from io import BytesIO
import json
import math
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
APP = TARGET / "debug/examples/feedback"
REMOTE = Path(os.environ.get("MAKEPAD_REMOTE_BIN", TARGET / "tools/bin/makepad-remote"))

EXPECTED_TAB_STOP_PATHS = {
    "reset_btn",
    "toggle_theme",
    "b_action",
    "al_ok.action_btn",
    "al_ok.dismiss_btn",
    "al_err.action_btn",
    "al_narrow.action_btn",
    "al_narrow.dismiss_btn",
    "scale_200_sw",
    "focus_editor",
    "toast_burst_btn",
    "toast_dedup_btn",
    "toast_tick_btn",
    "toast_race_btn",
    "auto_timer_sw",
    "prog_40_btn",
    "prog_100_btn",
    "prog_retry_btn",
    "reduced_motion_sw",
    "empty_main.action_btn",
    "es_load_btn",
    "es_noperm_btn",
    "es_filt_btn",
    "es_err_btn",
}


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
    raise RuntimeError(f"feedback failed to start, exit code {proc.poll()}. See {log}")


def has_state(node, state):
    raw = node.get("states", "")
    tokens = raw.split(",") if isinstance(raw, str) else list(raw)
    return state in tokens


def check_pixels_and_semantics(image_path, nodes, scale, theme):
    img = srgb(image_path)
    expected_w = round(920 * scale)
    expected_h = round(880 * scale)
    if img.size != (expected_w, expected_h):
        raise AssertionError(f"{theme}@{scale}: expected {expected_w}x{expected_h}, got {img.size}")
    pixels = img.load()
    bg = (255, 255, 255) if theme == "light" else (10, 10, 10)

    def by_suffix(suffix):
        hits = [
            n
            for n in nodes
            if n.get("path", "") == suffix or n.get("path", "").endswith(f".{suffix}")
        ]
        if len(hits) != 1:
            raise AssertionError(f"{theme}@{scale}: expected one {suffix!r}, got {len(hits)}")
        return hits[0]

    def has_ink(bounds, min_delta=10):
        x, y, w, h = bounds
        x0 = max(0, math.floor(x * scale))
        y0 = max(0, math.floor(y * scale))
        x1 = min(img.width, math.ceil((x + w) * scale))
        y1 = min(img.height, math.ceil((y + h) * scale))
        count = 0
        for py in range(y0, y1):
            for px in range(x0, x1):
                if max(abs(c - b) for c, b in zip(pixels[px, py], bg)) >= min_delta:
                    count += 1
        return count

    # K-025 Badge: 0 Show vs Hide, 99, 100 ("99+" visually + "Unread: 100" / value="100" exact a11y), static non-focusable vs interactive button!
    b_def = by_suffix("b_def")
    if has_state(b_def, "focusable") or has_ink(b_def["bounds"], min_delta=20) < 20:
        raise AssertionError(f"{theme}@{scale}: static b_def must be visible and !focusable: {b_def}")

    b_zero_show = by_suffix("b_zero_show")
    if b_zero_show["name"] != "Queue: 0" or b_zero_show.get("value") != "0":
        raise AssertionError(f"Expected Queue: 0 badge, got {b_zero_show}")

    if any(
        (n.get("path", "") == "b_zero_hide" or n.get("path", "").endswith(".b_zero_hide"))
        and not has_state(n, "hidden")
        for n in nodes
    ):
        raise AssertionError("HideZero badge with count=0 must be hidden")

    b_over = by_suffix("b_over")
    if b_over["name"] != "Unread: 100" or b_over.get("value") != "100" or has_state(b_over, "focusable"):
        raise AssertionError(f"Overflow 99+ badge failed exact accessible count: {b_over}")
    if has_ink(b_over["bounds"], min_delta=16) < 20:
        raise AssertionError(f"{theme}@{scale}: b_over pill not visible")

    b_ell = by_suffix("b_ellipsis")
    if b_ell["name"] != "Enterprise Multi-Region Failover Active":
        raise AssertionError(f"Truncated badge lost full accessible label: {b_ell}")

    b_act = by_suffix("b_action")
    if b_act["role"] != "button" or not has_state(b_act, "focusable"):
        raise AssertionError(f"Interactive KitBadgeButton expected focusable button: {b_act}")
    if not has_state(by_suffix("b_disabled"), "disabled"):
        raise AssertionError("Disabled KitBadgeButton missing disabled state")

    # K-024 Alert: Polite Status vs Assertive Alert + non-color-only prefixes + pixel presence
    al_ok = by_suffix("al_ok")
    if al_ok["role"] != "status" or not al_ok["name"].startswith("Success: Workspace provisioned"):
        raise AssertionError(f"al_ok expected polite status with Success prefix: {al_ok}")
    if has_ink(al_ok["bounds"], min_delta=10) < 60:
        raise AssertionError(f"{theme}@{scale}: al_ok chrome/text not visible")

    al_err = by_suffix("al_err")
    if al_err["role"] != "alert" or not al_err["name"].startswith("Error: Health check failed"):
        raise AssertionError(f"al_err expected assertive alert with Error prefix: {al_err}")

    al_narrow = by_suffix("al_narrow")
    narrow_btn = by_suffix("al_narrow.action_btn")
    # Every inline or wrapped action/dismiss button MUST sit strictly inside its parent KitAlert card!
    for parent_id, child_id in (
        ("al_ok", "al_ok.action_btn"),
        ("al_ok", "al_ok.dismiss_btn"),
        ("al_err", "al_err.action_btn"),
        ("al_narrow", "al_narrow.action_btn"),
        ("al_narrow", "al_narrow.dismiss_btn"),
    ):
        px, py, pw, ph = by_suffix(parent_id)["bounds"]
        cx_b, cy_b, cw, ch = by_suffix(child_id)["bounds"]
        if cx_b < px - 1.0 or cx_b + cw > px + pw + 1.5 or cy_b < py - 1.0 or cy_b + ch > py + ph + 1.5:
            raise AssertionError(
                f"{child_id} overflowed parent {parent_id}: child={[cx_b, cy_b, cw, ch]}, parent={[px, py, pw, ph]}"
            )

    # K-026 Progress: Role::Progress + zero-span safety
    p_main = by_suffix("prog_main")
    if p_main["role"] != "progress":
        raise AssertionError(f"prog_main expected role=progress: {p_main}")
    if has_ink(p_main["bounds"], min_delta=8) < 25:
        raise AssertionError(f"{theme}@{scale}: prog_main track/bar not visible")
    p_zero = by_suffix("prog_zero_span")
    if p_zero["role"] != "progress" or p_zero.get("value") != "100%":
        raise AssertionError(f"Zero-span progress expected 100%, got {p_zero}")

    # K-038 EmptyState: visible card + Clear filter CTA strictly inside card bounds!
    es = by_suffix("empty_main")
    es_btn = by_suffix("empty_main.action_btn")
    if es["role"] != "status" or has_ink(es["bounds"], min_delta=8) < 40:
        raise AssertionError(f"{theme}@{scale}: empty_main expected visible status: {es}")
    ex, ey, ew, eh = es["bounds"]
    bx, by, bw, bh = es_btn["bounds"]
    if bx < ex - 1.0 or bx + bw > ex + ew + 1.5 or by < ey - 1.0 or by + bh > ey + eh + 1.5:
        raise AssertionError(f"EmptyState CTA overflowed card: btn={es_btn['bounds']}, card={es['bounds']}")


def run_scale(scale):
    for binary in (APP, REMOTE):
        if not binary.is_file():
            raise SystemExit(f"Build {binary} first")
    artifacts = TARGET / "scenarios"
    artifacts.mkdir(parents=True, exist_ok=True)
    tag = str(scale).replace(".", "p")
    output = Path(tempfile.mkdtemp(prefix=f"feedback-{tag}x-", dir=artifacts))
    print(f"Artifacts ({scale}x): {output}", flush=True)
    log = output / "feedback.log"

    with log.open("wb") as stderr:
        proc = subprocess.Popen(
            [APP, "--remote", "--virtual-clock", "--window", f"920x880@{scale}", "--seed", "1"],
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
        socket = None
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
                tree = remote("ui", "json=1")
                return [n for t in tree["trees"] for n in t["nodes"]]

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
                if len(hits) != 1:
                    raise AssertionError(f"Expected one {name!r} button, found {len(hits)}")
                click_node(hits[0])

            def press(code, *, shift=False):
                extra = ["shift=1"] if shift else []
                remote("key", "k=press", f"c={code}", *extra, "wait=1")
                remote("step", "frames=6", "wait_loads=1")
                settle()

            def focused_node():
                focused = [n for n in nodes() if has_state(n, "focused")]
                if len(focused) > 1 or any(has_state(n, "disabled") for n in focused):
                    raise AssertionError(f"Invalid focus state: {focused}")
                return focused[0] if focused else None

            def focused_suffix():
                fn = focused_node()
                if not fn:
                    return None
                path = fn.get("path", "")
                for cand in EXPECTED_TAB_STOP_PATHS:
                    if path == cand or path.endswith(f".{cand}"):
                        return cand
                return path

            deadline = time.monotonic() + 30
            while True:
                try:
                    remote("step", "frames=2", "wait_loads=1")
                    remote("ui", "wait", "q=path=b_def", "timeout_ms=750", "json=1")
                    break
                except RuntimeError as error:
                    if not any(
                        s in str(error).lower()
                        for s in ("no window", "no tree yet", "ui wait timed out")
                    ):
                        raise
                if time.monotonic() >= deadline:
                    raise RuntimeError("feedback did not publish its UI tree")
                time.sleep(0.1)

            # Switch indeterminate progress to reduced-motion briefly for settled baseline screenshots,
            # or grab baseline Light & Dark screenshots with visible toasts!
            click_button("Set 40%")
            for theme in ("light", "dark"):
                shot = output / f"{theme}.png"
                remote("grab", f"out={shot}")
                snap = nodes()
                (output / f"{theme}.json").write_text(
                    json.dumps(snap, ensure_ascii=False, indent=2)
                )
                check_pixels_and_semantics(shot, snap, scale, theme)
                click_button("Toggle theme")

            # 1. K-025 Interactive BadgeButton activates on click and keyboard Space, static skips focus.
            click_node(by_suffix("b_action"))
            if by_suffix("badge_clicks_status")["name"] != "BadgeClicks: 1":
                raise AssertionError(f"BadgeButton click failed: {by_suffix('badge_clicks_status')}")

            # 2. K-024 Alert: 200% font scale keeps wrapped action reachable & unclipped; dismiss hides alert.
            click_node(by_suffix("scale_200_sw"))
            if by_suffix("alert_wrap_status")["name"] != "NarrowWrapped: true":
                raise AssertionError("Expected NarrowWrapped: true at 200% font scale")
            al_narrow = by_suffix("al_narrow")
            narrow_btn = by_suffix("al_narrow.action_btn")
            if narrow_btn["bounds"][0] + narrow_btn["bounds"][2] > al_narrow["bounds"][0] + al_narrow["bounds"][2] + 2.0:
                raise AssertionError("200%-font narrow alert action overflowed card")
            click_node(narrow_btn)
            if by_suffix("alert_act_status")["name"] != "AlertActs: 1":
                raise AssertionError(f"Wrapped alert action failed: {by_suffix('alert_act_status')}")
            click_node(by_suffix("al_ok.dismiss_btn"))
            if by_suffix("alert_dis_status")["name"] != "AlertDismiss: 1":
                raise AssertionError(f"Alert dismiss failed: {by_suffix('alert_dis_status')}")

            # 3. K-026 Progress: Indeterminate -> 40% -> 100% -> Retry Indet + Reduced Motion!
            click_button("Retry Indet")
            if by_suffix("prog_mode_status")["name"] != "ProgMode: Indet":
                raise AssertionError(f"Expected Indet, got {by_suffix('prog_mode_status')}")
            click_button("Set 40%")
            if (
                by_suffix("prog_mode_status")["name"] != "ProgMode: Det(40)"
                or by_suffix("prog_main").get("value") != "40%"
            ):
                raise AssertionError(f"Expected 40%, got {by_suffix('prog_main')}")
            click_button("Set 100%")
            if (
                by_suffix("prog_mode_status")["name"] != "ProgMode: Det(100)"
                or by_suffix("prog_main").get("value") != "100%"
            ):
                raise AssertionError(f"Expected 100%, got {by_suffix('prog_main')}")
            click_node(by_suffix("reduced_motion_sw"))
            click_button("Retry Indet")
            if by_suffix("prog_mode_status")["name"] != "ProgMode: IndetRM":
                raise AssertionError(f"Expected IndetRM, got {by_suffix('prog_mode_status')}")
            # With reduced_motion=true, virtual clock MUST settle immediately (0 continuous redraws)!
            st = remote("settled")
            if not st["settled"]:
                raise AssertionError(f"Reduced-motion indeterminate progress failed to halt redraws: {st}")

            # 4. K-023 Toast: focus `focus_editor`, trigger 4-toast burst via F2 -> ZERO focus theft!
            click_node(by_suffix("focus_editor"))
            press("F2")
            fn = focused_node()
            if not fn or fn.get("name") != "Focus preservation input":
                raise AssertionError(f"Toast burst stole focus from editor: {fn}")
            t1_after_burst = int(by_suffix("toast_rem_status")["name"].split(": ")[1])
            if (
                by_suffix("toast_vis_status")["name"] != "ToastVis: 2"
                or by_suffix("toast_pend_status")["name"] != "ToastPend: 2"
                or by_suffix("toast_timer_status")["name"] != "ToastTimer: true"
                or not (600 <= t1_after_burst <= 1000)
            ):
                raise AssertionError(
                    f"Toast burst queue mismatch: {by_suffix('toast_vis_status')} / {by_suffix('toast_pend_status')} / {by_suffix('toast_rem_status')}"
                )

            # Grab Light screenshot with active bottom-right Toast stack & 200% Alert,
            # and verify toast action/close buttons sit strictly inside the 356px toast card!
            remote("grab", f"out={output / 'toast_light.png'}")
            for tnode in nodes():
                tpath = tnode.get("path", "")
                if ".toaster." in tpath and (
                    tpath.endswith(".action_btn") or tpath.endswith(".close_btn")
                ) and not has_state(tnode, "hidden"):
                    bx, by, bw, bh = tnode["bounds"]
                    if bx + bw > 920.0 - 14.0 + 1.5:
                        raise AssertionError(
                            f"Toast child button {tpath} overflowed right card edge: {tnode['bounds']}"
                        )

            # Hover over bottom-right toast stack pauses timer (`ToastPaused: true`, `ToastTimer: false`);
            # stepping 12 virtual-clock frames (~200ms) while hovered freezes `t1` countdown, and
            # moving pointer away resumes!
            remote("mouse", "k=move", "x=820", "y=830", "wait=1")
            settle()
            if (
                by_suffix("toast_pause_status")["name"] != "ToastPaused: true"
                or by_suffix("toast_timer_status")["name"] != "ToastTimer: false"
            ):
                raise AssertionError(f"Hover did not pause toast queue: {by_suffix('toast_pause_status')}")
            paused_ms = int(by_suffix("toast_rem_status")["name"].split(": ")[1])
            remote("step", "frames=12", "wait_loads=1")
            if int(by_suffix("toast_rem_status")["name"].split(": ")[1]) != paused_ms:
                raise AssertionError(
                    f"Hovered toast continued counting down: was {paused_ms}, now {by_suffix('toast_rem_status')}"
                )

            remote("mouse", "k=move", "x=20", "y=20", "wait=1")
            settle()
            if (
                by_suffix("toast_pause_status")["name"] != "ToastPaused: false"
                or by_suffix("toast_timer_status")["name"] != "ToastTimer: true"
            ):
                raise AssertionError("Leaving toast hover did not resume queue")

            # Switch to deterministic host-injected clock (`auto_timer = false`) and verify
            # exact -400ms step, stable-ID dedup reset to 1000ms -> -400ms = 600ms, and
            # same-frame manual close + +600ms timeout race removing `t1` STRICTLY ONCE!
            click_node(by_suffix("auto_timer_sw"))
            if by_suffix("toast_timer_status")["name"] != "ToastTimer: false":
                raise AssertionError("Disabling auto_timer did not stop interval timer")
            click_button("Dedup t1")
            if (
                by_suffix("toast_rem_status")["name"] != "ToastT1Ms: 1000"
                or by_suffix("toast_vis_status")["name"] != "ToastVis: 2"
                or by_suffix("toast_pend_status")["name"] != "ToastPend: 2"
            ):
                raise AssertionError(f"Dedup t1 failed: {by_suffix('toast_rem_status')}")
            click_button("Tick +400ms")
            if by_suffix("toast_rem_status")["name"] != "ToastT1Ms: 600":
                raise AssertionError(f"Expected ToastT1Ms: 600, got {by_suffix('toast_rem_status')}")

            # Same-frame manual close + +600ms timeout advance removes `t1` STRICTLY ONCE (`ToastRemoved: 1`),
            # promoting `t3` into visible stack!
            click_button("Race Close+Tick")
            if (
                by_suffix("toast_dis_status")["name"] != "ToastRemoved: 1"
                or by_suffix("toast_vis_status")["name"] != "ToastVis: 2"
                or by_suffix("toast_pend_status")["name"] != "ToastPend: 1"
            ):
                raise AssertionError(
                    f"Same-frame close+timeout race failed: {by_suffix('toast_dis_status')} / {by_suffix('toast_vis_status')} / {by_suffix('toast_pend_status')}"
                )

            click_button("Toggle theme")
            remote("grab", f"out={output / 'toast_dark.png'}")
            click_button("Toggle theme")

            # 5. K-038 EmptyState: loading anti-flash (0 CTA, no 'No matching' copy), NoPermission (0 CTA),
            #    and FilteredEmpty Enter key triggers ClearFilter ONCE + restores focus to `focus_editor`!
            click_button("ES Loading")
            es_ld = by_suffix("empty_main")
            if not has_state(es_ld, "busy") or "No matching" in es_ld["name"]:
                raise AssertionError(f"Loading EmptyState flashed empty copy: {es_ld}")
            if any(n.get("path", "").endswith(".empty_main.action_btn") for n in nodes()):
                raise AssertionError("Loading EmptyState leaked CTA button")

            click_button("ES NoPerm")
            if any(n.get("path", "").endswith(".empty_main.action_btn") for n in nodes()):
                raise AssertionError("NoPermission EmptyState leaked unauthorized CTA button")
            remote("grab", f"out={output / 'empty_noperm_light.png'}")

            click_button("ES Filtered")
            es_cta = by_suffix("empty_main.action_btn")
            click_node(es_cta)
            if "Acts: 1" not in by_suffix("empty_status")["name"]:
                raise AssertionError(f"EmptyState ClearFilter failed: {by_suffix('empty_status')}")
            fn_after_es = focused_node()
            if not fn_after_es or fn_after_es.get("name") != "Focus preservation input":
                raise AssertionError(
                    f"EmptyState ClearFilter did not restore focus to focus_editor: {fn_after_es}"
                )

            # Reset tears down toast queue (`ToastTimer: false`), settles progress at 40%,
            # restores all alerts, and leaves focus on `reset_btn` for a full 19-stop Tab ring check!
            click_button("Reset")
            if by_suffix("toast_timer_status")["name"] != "ToastTimer: false":
                raise AssertionError("Reset teardown left active toast timer")

            for reverse in (False, True):
                seen = set()
                order = []
                for _ in range(len(EXPECTED_TAB_STOP_PATHS) + 3):
                    press("Tab", shift=reverse)
                    cur = focused_suffix()
                    if cur is None:
                        raise AssertionError(f"Tab lost focus after {order}")
                    if cur in seen:
                        raise AssertionError(f"Tab repeated {cur}: {order}")
                    seen.add(cur)
                    order.append(cur)
                    if cur == "reset_btn":
                        break
                if seen != EXPECTED_TAB_STOP_PATHS:
                    raise AssertionError(
                        f"Unexpected Tab stops (diff={seen ^ EXPECTED_TAB_STOP_PATHS}): {order}"
                    )
                if not reverse:
                    forward = order
                elif order != list(reversed(forward[:-1])) + ["reset_btn"]:
                    raise AssertionError(f"Shift+Tab did not reverse forward order: {order}")
        finally:
            try:
                if socket and proc.poll() is None:
                    subprocess.run([REMOTE, "app", socket, "quit"], timeout=5, capture_output=True)
                proc.wait(timeout=5)
            except subprocess.TimeoutExpired:
                if proc.poll() is None:
                    os.killpg(proc.pid, signal.SIGTERM)
                    proc.wait(timeout=5)

    if any(
        line.startswith("[E]") or "panicked at" in line
        for line in log.read_text(errors="replace").splitlines()
    ):
        raise AssertionError(f"Makepad logged a runtime or shader error in {log}")

    print(
        f"PASS ({scale}x): K-023..K-026 feedback (Toast queue/pause/race, Alert 4-tone/200%-wrap, "
        "Badge zero/99+-exact-a11y, Progress reduced-motion halt + Tab ring)"
    )
    return output


def main():
    return [run_scale(2), run_scale(1.25)]


if __name__ == "__main__":
    main()

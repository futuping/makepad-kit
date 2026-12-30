"""End-to-end v0.2 milestone integration scenario (`A8 · Create Project`)
verifying `forms` + `overlays` + `feedback` composition across Light/Dark themes,
200% and 125% DPI scales, out-of-order ComboBox races, duplicate-name ID selection,
temporary option removal -> first-invalid focus, single in-flight submit lock,
Progress -> draft-preserving Alert -> single Toast commit, 5 non-committing modal
cancel paths, explicit modal save, zero echoes, and zero secret plaintext leaks.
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
APP = TARGET / "debug/examples/create_project"
REMOTE = Path(os.environ.get("MAKEPAD_REMOTE_BIN", TARGET / "tools/bin/makepad-remote"))
SECRET_SAMPLE = "mock-sec-42"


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
    raise RuntimeError(f"create_project failed to start, exit code {proc.poll()}. See {log}")


def has_state(node, state):
    raw = node.get("states", "")
    tokens = raw.split(",") if isinstance(raw, str) else list(raw)
    return state in tokens


def assert_zero_secret_leak(nodes, context_label):
    blob = json.dumps(nodes, ensure_ascii=False)
    if SECRET_SAMPLE in blob:
        raise AssertionError(f"Secret plaintext leaked in semantic snapshot ({context_label})!")


def run_scale(scale):
    for binary in (APP, REMOTE):
        if not binary.is_file():
            raise SystemExit(f"Build {binary} first")
    artifacts = TARGET / "scenarios"
    artifacts.mkdir(parents=True, exist_ok=True)
    tag = str(scale).replace(".", "p")
    output = Path(tempfile.mkdtemp(prefix=f"create-project-{tag}x-", dir=artifacts))
    print(f"Artifacts ({scale}x): {output}", flush=True)
    log = output / "create_project.log"

    with log.open("wb") as stderr:
        proc = subprocess.Popen(
            [APP, "--remote", "--virtual-clock", "--window", f"1040x780@{scale}", "--seed", "1"],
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

            def click_node(node, *, button=0):
                x, y, w, h = node["bounds"]
                extra = [] if button == 0 else [f"b={button}"]
                remote("click", f"x={x + w / 2}", f"y={y + h / 2}", *extra, "wait=1")
                settle()

            def click_button(name):
                hits = [
                    n
                    for n in nodes()
                    if n["role"] == "button"
                    and n["name"] == name
                    and not has_state(n, "hidden")
                ]
                if len(hits) != 1:
                    raise AssertionError(f"Expected one visible {name!r} button, found {len(hits)}")
                click_node(hits[0])

            def press(code, *, shift=False):
                extra = ["shift=1"] if shift else []
                remote("key", "k=press", f"c={code}", *extra, "wait=1")
                remote("step", "frames=4", "wait_loads=1")
                settle()

            def type_text(text):
                remote("text", f"t={text}", "wait=1")
                remote("step", "frames=8", "wait_loads=1")
                settle()

            def replace_input(suffix, text):
                click_node(by_suffix(suffix))
                press("End")
                for _ in range(24):
                    press("Backspace")
                if text:
                    type_text(text)

            deadline = time.monotonic() + 30
            while True:
                try:
                    remote("step", "frames=2", "wait_loads=1")
                    remote("ui", "wait", "q=path=plan_badge", "timeout_ms=750", "json=1")
                    break
                except RuntimeError as error:
                    if not any(
                        s in str(error).lower()
                        for s in ("no window", "no tree yet", "ui wait timed out")
                    ):
                        raise
                if time.monotonic() >= deadline:
                    raise RuntimeError("create_project did not publish its UI tree")
                time.sleep(0.1)

            # ------------------------------------------------------------------
            # Step 1: Empty form, Badge plan pill, Popover quota info, ContextMenu reset defaults
            # ------------------------------------------------------------------
            if by_suffix("plan_badge")["name"] != "Plan: Pro":
                raise AssertionError(f"Missing Plan: Pro badge: {by_suffix('plan_badge')}")

            click_button("Quota info")
            if not has_state(by_suffix("cp_quota_pop"), "expanded"):
                raise AssertionError("Quota info Popover did not open")
            press("Escape")
            if has_state(by_suffix("cp_quota_pop"), "expanded"):
                raise AssertionError("Quota info Popover did not close on Escape")

            # Mutate quota (+10 -> 110), permission (Admin), retention, then restore defaults via ContextMenu!
            click_node(by_suffix("cp_quota.inc_btn"))
            click_node(by_suffix("cp_perm.item_2"))
            if by_suffix("cp_quota.input").get("value") != "110":
                raise AssertionError(f"Expected quota 110 before reset, got {by_suffix('cp_quota.input')}")
            click_node(by_suffix("preset_btn"), button=2)
            menu_items = [
                n
                for n in nodes()
                if n["role"] in ("menu_item", "menuitem") and "Reset defaults" in n["name"]
            ]
            if not menu_items:
                click_node(by_suffix("preset_btn"), button=1)
                menu_items = [
                    n
                    for n in nodes()
                    if n["role"] in ("menu_item", "menuitem") and "Reset defaults" in n["name"]
                ]
            if len(menu_items) != 1:
                raise AssertionError(f"Expected Reset defaults menu_item, got {menu_items}")
            click_node(menu_items[0])
            if (
                by_suffix("cp_quota.input").get("value") != "100"
                or by_suffix("cp_perm.item_1").get("toggle") != "on"
            ):
                raise AssertionError("ContextMenu Reset defaults failed to restore quota=100 / write")

            # Fill project name, multi-line CJK/English description, and masked optional secret
            replace_input("cp_name.input", "Acme AI")
            click_node(by_suffix("cp_desc"))
            type_text("多区域网关")
            press("ReturnKey")
            type_text("Canary ready")
            replace_input("cp_secret.input", SECRET_SAMPLE)
            assert_zero_secret_leak(nodes(), "after entering secret")

            # ------------------------------------------------------------------
            # Step 2: Two out-of-order ComboBox queries (B before A), select 2nd "Lee" (u9),
            #         empty result & error+retry, temporarily remove u9 -> first-invalid points to owner!
            # ------------------------------------------------------------------
            click_button("Race A->B")
            if by_suffix("stale_status")["name"] != "IgnoredStale: 1":
                raise AssertionError(f"Expected IgnoredStale: 1, got {by_suffix('stale_status')}")
            lee_opts = [n for n in nodes() if n["role"] == "option" and n["name"] == "Lee"]
            if len(lee_opts) != 2:
                raise AssertionError(f"Expected 2 duplicate 'Lee' options from query B, got {lee_opts}")
            # Select the SECOND "Lee" (`u9`)!
            click_node(lee_opts[1])
            if by_suffix("owner_status")["name"] != "OwnerId: u9":
                raise AssertionError(f"Expected second Lee ID u9, got {by_suffix('owner_status')}")

            # Trigger empty result, then error + Retry inside popup, and re-confirm u9!
            click_button("Owner Empty")
            if any(n["role"] == "option" for n in nodes()):
                raise AssertionError("Owner Empty query should render 0 option nodes")
            press("Escape")

            click_button("Owner Error")
            retry_btns = [n for n in nodes() if n["role"] == "button" and n["name"] == "Retry"]
            if len(retry_btns) != 1:
                raise AssertionError(f"Expected popup Retry button on Owner Error, got {retry_btns}")
            click_node(retry_btns[0])
            lee_opts = [n for n in nodes() if n["role"] == "option" and n["name"] == "Lee"]
            if len(lee_opts) != 2:
                raise AssertionError(f"Retry did not recover Lee options: {lee_opts}")
            click_node(lee_opts[1])
            if by_suffix("owner_status")["name"] != "OwnerId: u9":
                raise AssertionError("Expected OwnerId: u9 after Retry")

            # Temporarily remove `u9` -> submit points first-invalid accurately to `owner` field & focuses it!
            click_node(by_suffix("rm_u9_sw"))
            click_button("Create project")
            if (
                by_suffix("req_status")["name"] != "Requests: 0"
                or by_suffix("invalid_status")["name"] != "FirstInvalid: owner"
                or not has_state(by_suffix("cp_owner.input"), "focused")
            ):
                raise AssertionError(
                    f"Removed u9 did not focus owner as first-invalid: req={by_suffix('req_status')}, inv={by_suffix('invalid_status')}"
                )
            # Restore `u9`
            click_node(by_suffix("rm_u9_sw"))
            if by_suffix("owner_status")["name"] != "OwnerId: u9":
                raise AssertionError("Restoring u9 did not restore OwnerId: u9")

            # ------------------------------------------------------------------
            # Step 3: Invalid number -> 0 requests; fix + rapid click & Enter -> 1 request;
            #         Progress waiting -> failed Alert preserves draft -> retry succeeds ->
            #         strictly 1 Toast & Committed#1!
            # ------------------------------------------------------------------
            replace_input("cp_quota.input", "999")
            click_button("Create project")
            if (
                by_suffix("req_status")["name"] != "Requests: 0"
                or by_suffix("invalid_status")["name"] != "FirstInvalid: quota"
            ):
                raise AssertionError(
                    f"Invalid quota 999 should block submit (Requests: 0): {by_suffix('req_status')}"
                )

            replace_input("cp_quota.input", "120")
            # Rapid click + Enter while server holds in-flight request -> Requests MUST be strictly 1!
            click_button("Create project")
            click_node(by_suffix("cp_name.input"))
            press("ReturnKey")
            click_node(by_suffix("cp_form.form_footer.form_submit_btn"))
            if by_suffix("req_status")["name"] != "Requests: 1":
                raise AssertionError(
                    f"Single in-flight lock failed; expected Requests: 1, got {by_suffix('req_status')}"
                )
            prog_node = by_suffix("cp_progress")
            if has_state(prog_node, "hidden") or not has_state(prog_node, "busy"):
                raise AssertionError(f"Expected visible busy indeterminate Progress, got {prog_node}")

            # Server failure -> readable Alert, draft 100% preserved, Committed#0, Toasts: 0
            click_button("Deliver 503")
            al_node = by_suffix("cp_alert")
            if has_state(al_node, "hidden") or al_node["role"] != "alert":
                raise AssertionError(f"Expected visible assertive Alert on 503, got {al_node}")
            if (
                by_suffix("cp_name.input").get("value") != "Acme AI"
                or by_suffix("owner_status")["name"] != "OwnerId: u9"
                or by_suffix("cp_quota.input").get("value") != "120"
                or by_suffix("commit_status")["name"] != "Committed#0"
                or by_suffix("toast_status")["name"] != "Toasts: 0"
            ):
                raise AssertionError("Server failure did not preserve draft or mutated committed state!")

            # Retry via Alert action ("Retry submit") -> Deliver 200 -> 1 Toast & Committed#1!
            click_button("Retry submit")
            if by_suffix("req_status")["name"] != "Requests: 2":
                raise AssertionError(f"Expected Requests: 2 on retry, got {by_suffix('req_status')}")
            click_button("Deliver 200")
            if (
                by_suffix("commit_status")["name"] != "Committed#1"
                or by_suffix("toast_status")["name"] != "Toasts: 1"
                or by_suffix("echo_status")["name"] != "Echoes: 0"
            ):
                raise AssertionError(
                    f"Expected Committed#1 / Toasts: 1 / Echoes: 0, got {by_suffix('commit_status')} / {by_suffix('toast_status')} / {by_suffix('echo_status')}"
                )
            assert_zero_secret_leak(nodes(), "after commit #1")

            # Grab Light & Dark screenshots with Committed#1 + active Toast + completed Progress!
            light_shot = output / "light.png"
            remote("grab", f"out={light_shot}")
            img_l = srgb(light_shot)
            if img_l.size != (round(1040 * scale), round(780 * scale)):
                raise AssertionError(f"Unexpected light screenshot size: {img_l.size}")

            click_button("Toggle theme")
            if has_state(by_suffix("cp_progress"), "hidden"):
                raise AssertionError("Theme reload reset runtime set_visible(true) on KitProgress!")
            dark_shot = output / "dark.png"
            remote("grab", f"out={dark_shot}")
            click_button("Toggle theme")

            # ------------------------------------------------------------------
            # Step 4: Re-open & edit, toggle theme, exercise Esc, × close, scrim click,
            #         Keep editing, and confirm discard; only explicit Save mutates Committed#1 -> #2!
            # ------------------------------------------------------------------
            # 4a. Open edit modal, mutate draft, toggle Light -> Dark -> Light via F3 WHILE modal is open, then Esc!
            click_button("Edit project")
            replace_input("edit_name.input", "Draft Unsaved Esc")
            press("F3")
            if by_suffix("edit_name.input").get("value") != "Draft Unsaved Esc":
                raise AssertionError("Theme reload inside open edit modal clobbered draft!")
            press("F3")
            press("Escape")
            if (
                by_suffix("commit_status")["name"] != "Committed#1"
                or "Acme AI |" not in by_suffix("summary_status")["name"]
            ):
                raise AssertionError("Esc in edit modal mutated Committed#1!")

            # Toggle theme to Dark while re-opening & testing × close button!
            click_button("Toggle theme")
            click_button("Edit project")
            replace_input("edit_name.input", "Draft Unsaved CloseX")
            click_button("Close dialog")
            if by_suffix("commit_status")["name"] != "Committed#1":
                raise AssertionError("Close × in edit modal mutated Committed#1!")
            click_button("Toggle theme")

            # 4c. Scrim click outside modal card (top-left corner x=14, y=14)
            click_button("Edit project")
            replace_input("edit_name.input", "Draft Unsaved Scrim")
            remote("click", "x=14", "y=14", "wait=1")
            settle()
            if by_suffix("commit_status")["name"] != "Committed#1":
                raise AssertionError("Scrim click mutated Committed#1!")

            # 4d. Stacked Discard dialog: Keep editing preserves draft; Confirm discard reverts & closes!
            click_button("Edit project")
            replace_input("edit_name.input", "Draft KeepProbe")
            click_button("Discard edits…")
            click_button("Keep editing")
            if (
                by_suffix("edit_name.input").get("value") != "Draft KeepProbe"
                or by_suffix("commit_status")["name"] != "Committed#1"
            ):
                raise AssertionError("Keep editing lost modal draft or mutated Committed#1!")

            click_button("Discard edits…")
            click_button("Discard changes")
            if (
                by_suffix("commit_status")["name"] != "Committed#1"
                or by_suffix("echo_status")["name"] != "Echoes: 0"
            ):
                raise AssertionError("Confirm discard mutated Committed#1 or emitted echoes!")

            # 4e. Explicit Save mutates Committed#1 -> Committed#2 with Echoes: 0!
            click_button("Edit project")
            replace_input("edit_name.input", "Acme AI v2")
            click_button("Save project")
            if (
                by_suffix("commit_status")["name"] != "Committed#2"
                or "Acme AI v2 |" not in by_suffix("summary_status")["name"]
                or "Redacted(11 chars)" not in by_suffix("summary_status")["name"]
                or by_suffix("echo_status")["name"] != "Echoes: 0"
            ):
                raise AssertionError(
                    f"Explicit Save failed: {by_suffix('commit_status')} / {by_suffix('summary_status')} / {by_suffix('echo_status')}"
                )

            final_nodes = nodes()
            (output / "final.json").write_text(
                json.dumps(final_nodes, ensure_ascii=False, indent=2)
            )
            assert_zero_secret_leak(final_nodes, "final snapshot")
        finally:
            try:
                if socket and proc.poll() is None:
                    subprocess.run([REMOTE, "app", socket, "quit"], timeout=5, capture_output=True)
                proc.wait(timeout=5)
            except subprocess.TimeoutExpired:
                if proc.poll() is None:
                    os.killpg(proc.pid, signal.SIGTERM)
                    proc.wait(timeout=5)

    log_text = log.read_text(errors="replace")
    if SECRET_SAMPLE in log_text:
        raise AssertionError(f"Secret plaintext leaked in runtime log {log}!")
    if any(
        line.startswith("[E]") or "panicked at" in line
        for line in log_text.splitlines()
    ):
        raise AssertionError(f"Makepad logged a runtime or shader error in {log}")

    print(
        f"PASS ({scale}x): A8 Create Project integration (out-of-order ComboBox u9, "
        "single in-flight submit, Progress->Alert->1 Toast, 5 cancel paths, Committed#2, 0 echoes, 0 secret leak)"
    )
    return output


def main():
    return [run_scale(2), run_scale(1.25)]


if __name__ == "__main__":
    main()

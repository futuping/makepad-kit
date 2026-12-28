"""Exercise native windows using the matching Makepad Remote CLI.

Run all UI scenarios with direnv exec . scripts/check-ui.
Images, semantic snapshots and stderr go in a fresh target/scenarios directory.
"""

import json
import os
from pathlib import Path
import re
import signal
import subprocess
import tempfile
import time


ROOT = Path(__file__).resolve().parents[2]
TARGET = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")).resolve()
GALLERY = Path(os.environ.get("GALLERY_BIN", TARGET / "debug/makepad-kit-gallery"))
REMOTE = Path(os.environ.get("MAKEPAD_REMOTE_BIN", TARGET / "tools/bin/makepad-remote"))
VARIANTS = ("Default", "Secondary", "Outline", "Ghost", "Destructive", "Link")
SIZES = {
    "Extra Small": ("xs", 24, "KitButtonXs"),
    "Small": ("sm", 28, "KitButtonSm"),
    "Medium": ("md", 32, "KitButton"),
    "Large": ("lg", 36, "KitButtonLg"),
}
ICON_BUTTONS = (
    "Create item",
    "Copy item",
    "Open settings",
    "Close panel",
    "Delete item",
    "Add tag",
    "Confirm edit",
    "Next item",
    "More info",
    "Search workspace",
)
FORM_INPUTS = (
    "Filter tokens",
    "Primary email",
    "Project title",
    "Invalid address",
    "API key",
    "Display name",
    "Workspace slug",
    "Webhook endpoint",
    "Accept terms and conditions",
    "Send release digest",
    "Select all workspace scopes",
    "Locked audit retention",
    "Airplane mode",
    "Automatic backups",
    "Compact telemetry",
    "Hardware 2FA required",
    "Deployment region",
    "Reorder regions",
    "Release channel",
    "Missing runtime",
    "Hover or focus",
    "Bottom flip",
    "Right edge",
    "Open rollout dialog",
    "Delete environment",
)


def wait_for_socket(proc, log):
    # Restrict the test to the endpoint announced by this process. Never search by app name.
    deadline = time.monotonic() + 45
    while proc.poll() is None and time.monotonic() < deadline:
        match = re.search(rb"\[makepad-remote\] pid=\d+ .*?socket=(\S+)\n", log.read_bytes())
        if match:
            return os.fsdecode(match[1])
        time.sleep(0.05)
    raise RuntimeError(f"Gallery failed to start, exit code {proc.poll()}. See {log}")


def exercise(socket, output, scenario):
    def remote(*args):
        result = subprocess.run(
            [REMOTE, "app", socket, *args], capture_output=True, text=True, timeout=40
        )
        if result.returncode:
            raise RuntimeError(f"{args}: {result.stdout} {result.stderr}")
        return json.loads(result.stdout)

    def settle():
        remote("step", "frames=4", "wait_loads=1")
        for _ in range(20):
            status = remote("settled")
            if status["settled"]:
                return
            remote("step", "frames=8", "wait_loads=1")
        raise RuntimeError(f"Gallery did not settle: {status}")

    def nodes():
        tree = remote("ui", "json=1")
        (output / "last.json").write_text(json.dumps(tree, ensure_ascii=False, indent=2))
        return [n for t in tree["trees"] for n in t["nodes"]]

    def button(name):
        hits = [n for n in nodes() if n["role"] == "button" and n["name"] == name]
        if len(hits) != 1:
            raise AssertionError(f"Expected one {name!r} button, found {len(hits)}")
        return hits[0]

    def inspect(label="Default", count=0):
        settle()
        story, height, template = SIZES.get(
            label, (label.lower(), 32, "KitButton" if label == "Default" else f"KitButton{label}")
        )
        if button(label)["bounds"][3] != height:
            raise AssertionError(f"{label} must be {height} logical px high")
        labels = {
            n["path"].split(".")[-1]: n["name"] for n in nodes() if n["role"] == "static_text"
        }
        expected = {
            "group_name": "Foundation & Actions",
            "activity": f"{label} · {count}" if count else "No events",
            "story_id": f"button/{story}",
            "snippet": f'{template}{{ text: "{label}" }}',
        }
        for key, value in expected.items():
            if labels.get(key) != value:
                raise AssertionError(f"{key}: expected {value!r}, got {labels.get(key)!r}")

    def click(name):
        x, y, width, height = button(name)["bounds"]
        remote("click", f"x={x + width / 2}", f"y={y + height / 2}", "wait=1")

    def press(code, reverse=False):
        remote("key", "k=press", f"c={code}", f"shift={int(reverse)}", "wait=1")
        remote("step", "frames=16", "wait_loads=1")
        settle()

    def focus():
        selected = [n for n in nodes() if "focused" in n["states"]]
        if len(selected) > 1 or any("disabled" in n["states"] for n in selected):
            raise AssertionError(f"Invalid focus target: {selected}")
        if selected and selected[0]["role"] not in (
            "button",
            "text_field",
            "check_box",
            "switch",
            "combo_box",
        ):
            raise AssertionError(f"Unexpected focus role: {selected}")
        return selected[0]["name"] if selected else None

    def traverse(expected, reverse=False):
        press("Tab", reverse)
        actual = focus()
        if actual != expected:
            raise AssertionError(f"Tab reverse={reverse}: expected {expected!r}, got {actual!r}")

    def consumer():
        # An independent app with disabled endpoints and consecutive disabled
        # controls in a nested View. No Gallery paths or focus code in the host.
        settle()
        for name in ("First", "Unavailable", "Waiting", "Last"):
            if "disabled" not in button(name)["states"]:
                raise AssertionError(f"{name} must remain in the tree as disabled")
        click("Makepad")
        remote("step", "frames=16", "wait_loads=1")
        settle()
        if focus() != "Makepad":
            raise AssertionError("Pointer focus on the upstream Button was lost")
        for name in ("Continue", "Back", "Makepad"):
            traverse(name)
        for name in ("Back", "Continue", "Makepad"):
            traverse(name, reverse=True)
        traverse("Continue")
        press("KeyD")
        if "disabled" not in button("Continue")["states"] or focus() == "Continue":
            raise AssertionError("A newly disabled control retained keyboard focus")
        click("Makepad")
        remote("step", "frames=16", "wait_loads=1")
        settle()
        if focus() != "Makepad":
            raise AssertionError("Pointer focus on the upstream Button was lost")
        traverse("Back")
        traverse("Makepad", reverse=True)
        press("KeyD")
        if "disabled" in button("Continue")["states"]:
            raise AssertionError("Re-enabling Continue failed")
        traverse("Continue")
        press("ReturnKey")
        if not any(n["name"] == "Pressed Continue" for n in nodes()):
            raise AssertionError("Re-enabled button lost its normal action")

    def inspect_catalog():
        seen_ids = set()
        seen_groups = set()
        for _ in range(68):
            click("Next story")
            settle()
            labels = {
                n["path"].split(".")[-1]: n["name"]
                for n in nodes()
                if n["role"] == "static_text"
            }
            seen_ids.add(labels.get("story_id"))
            seen_groups.add(labels.get("group_name"))
        for required in (
            "button/default",
            "icon-button/default",
            "icon-button/tipped",
            "label/default",
            "label/baseline",
            "label/ellipsis",
            "icon/default",
            "icon/missing",
            "divider/default",
            "divider/vertical",
            "text-input/default",
            "text-input/invalid",
            "field/default",
            "field/required",
            "field/error",
            "check-box/default",
            "check-box/mixed",
            "check-box/controlled",
            "switch/default",
            "switch/sm",
            "switch/controlled",
            "select/default",
            "select/sm",
            "select/invalid",
            "tooltip/default",
            "dialog/default",
            "dialog/destructive",
        ):
            if required not in seen_ids:
                raise AssertionError(f"Inspector catalog missed {required}: {seen_ids}")
        if seen_groups != {
            "Foundation & Actions",
            "Layout & Containers",
            "Inputs & Forms",
            "Overlays & Menus",
        }:
            raise AssertionError(f"Unexpected story groups: {seen_groups}")
        click("Reset")
        inspect()

    def tab_ring():
        # Start at a real, pointer-focused button. Assert focus rather than
        # relying on click counts: disabled Buttons, IconButtons, TextInputs and Fields must never focus.
        expected_stops = {
            *VARIANTS,
            *SIZES,
            *ICON_BUTTONS,
            *FORM_INPUTS,
            "Next story",
            "Reset",
            "Copy code",
            "Dark",
        }
        click("Link")
        settle()
        if "focused" not in button("Link")["states"]:
            raise AssertionError("Expected a pointer-focused link before keyboard traversal")
        for reverse in (False, True):
            seen = set()
            order = []
            for _ in range(len(expected_stops) + 2):
                press("Tab", reverse)
                current = focus()
                if current is None:
                    raise AssertionError(f"Tab lost focus after {order}")
                if current in seen:
                    raise AssertionError(f"Tab loop repeats {current}: {order}")
                seen.add(current)
                order.append(current)
                if current == "Link":
                    break
            if seen != expected_stops:
                raise AssertionError(
                    f"Unexpected navigation cycle (diff={seen ^ expected_stops}): {order}"
                )
            if not reverse:
                forward = order
            elif order != list(reversed(forward[:-1])) + ["Link"]:
                raise AssertionError(f"Shift+Tab did not reverse the forward order: {order}")
        click("Reset")
        inspect()

    def capture(theme):
        image = output / f"{theme}.png"
        remote("grab", f"out={image}")
        if not image.read_bytes().startswith(b"\x89PNG\r\n\x1a\n"):
            raise AssertionError(f"Invalid screenshot: {image}")
        (output / f"{theme}.json").write_text(json.dumps(nodes(), ensure_ascii=False, indent=2))

    # A socket can be ready before the first window. Wait for the semantic tree.
    deadline = time.monotonic() + 30
    while True:
        # A virtual clock sometimes needs its first tick to populate the tree.
        try:
            remote("step", "frames=2", "wait_loads=1")
            path = {
                "button": "default_btn",
                "gallery-full": "default_btn",
                "navigation": "original",
                "captions": "save",
            }[scenario]
            remote("ui", "wait", f"q=path={path}", "timeout_ms=750", "json=1")
            break
        except RuntimeError as error:
            if not any(s in str(error).lower() for s in ("no window", "no tree yet", "ui wait timed out")):
                raise
        if time.monotonic() >= deadline:
            raise RuntimeError("Gallery did not publish its Button tree")
        time.sleep(0.1)
    if scenario == "captions":
        settle()
        capture("light")
        click("Toggle theme")
        settle()
        capture("dark")
        return
    if scenario == "gallery-full":
        settle()
        capture("light")
        click("Dark")
        settle()
        capture("dark")
        return
    if scenario == "navigation":
        consumer()
        return

    inspect()
    for name in VARIANTS:
        button(name)
    capture("light")
    click("Dark")
    inspect()
    button("Light")
    capture("dark")
    if (output / "dark.png").read_bytes() == (output / "light.png").read_bytes():
        raise AssertionError("Changing themes did not change the rendered image")
    click("Light")
    inspect()
    button("Dark")

    click("Default")
    inspect("Default", 1)
    remote("key", "k=press", "c=Tab", "wait=1")
    settle()
    if "focused" not in button("Secondary")["states"]:
        raise AssertionError("Tab after the first button should focus Secondary")
    remote("key", "k=press", "c=Space", "wait=1")
    inspect("Secondary", 2)
    click("Reset")
    inspect()
    click("Default")
    inspect("Default", 1)
    for count, key in enumerate(("Space", "ReturnKey"), start=2):
        remote("key", "k=press", f"c={key}", "wait=1")
        inspect("Default", count)
    if "disabled" not in button("Disabled")["states"]:
        raise AssertionError("Disabled example is missing disabled semantics")
    if "disabled" not in button("Locked action")["states"]:
        raise AssertionError("Disabled IconButton is missing disabled semantics")
    click("Disabled")
    inspect("Default", 3)
    for count, name in enumerate((*VARIANTS[1:], *SIZES), start=4):
        click(name)
        inspect(name, count)

    # A script reload must preserve the active story, snippet and click count.
    click("Dark")
    inspect("Large", 12)
    click("Light")
    inspect("Large", 12)
    click("Reset")
    inspect()
    inspect_catalog()
    click("Outline")
    inspect("Outline", 1)
    tab_ring()


def main(scenario="button", window=None):
    is_gallery = scenario in ("button", "gallery-full")
    app = GALLERY if is_gallery else TARGET / "debug/examples" / scenario
    for binary in (app, REMOTE):
        if not binary.is_file():
            raise SystemExit(f"Build {binary} first (or set GALLERY_BIN / MAKEPAD_REMOTE_BIN)")
    artifacts = TARGET / "scenarios"
    artifacts.mkdir(parents=True, exist_ok=True)
    output = Path(tempfile.mkdtemp(prefix=f"{scenario}-", dir=artifacts))
    print(f"Artifacts: {output}", flush=True)
    geometry = window or ("1120x3620@2" if scenario == "gallery-full" else "1120x800@2")
    log = output / "gallery.log"
    with log.open("wb") as stderr:
        proc = subprocess.Popen(
            [app, "--remote", "--virtual-clock", "--window", geometry, "--seed", "1"],
            env=dict(os.environ, MAKEPAD_HIDE_WINDOWS="1", MAKEPAD_MUTE="1"),
            cwd=ROOT,
            start_new_session=True,
            stdout=stderr,
            stderr=stderr,
        )
        socket = None
        try:
            socket = wait_for_socket(proc, log)
            exercise(socket, output, scenario)
        finally:
            try:
                if socket and proc.poll() is None:
                    subprocess.run([REMOTE, "app", socket, "quit"], timeout=5, capture_output=True)
                proc.wait(timeout=5)
            except subprocess.TimeoutExpired:
                if proc.poll() is None:
                    os.killpg(proc.pid, signal.SIGTERM)
                    proc.wait(timeout=5)
    if any(line.startswith("[E]") or "panicked at" in line for line in log.read_text(errors="replace").splitlines()):
        raise AssertionError(f"Makepad logged a runtime or shader error in {log}")
    if scenario == "navigation":
        print("PASS: independent Tab / Shift+Tab, dynamic disable and re-enable")
    elif scenario == "button":
        print("PASS: variants, sizes, Batch A+B+C+D catalog, full Tab rings, disabled, themes, Inspector and Reset")
    elif scenario == "gallery-full":
        print("PASS: full-canvas Gallery light and dark renders without runtime errors")
    return output


if __name__ == "__main__":
    main()

"""Exercise the independent Button fixtures using the matching Makepad Remote CLI.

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
REMOTE = Path(os.environ.get("MAKEPAD_REMOTE_BIN", TARGET / "tools/bin/makepad-remote"))
VARIANTS = ("Default", "Secondary", "Outline", "Ghost", "Destructive", "Link")
SIZES = {"Extra Small": 24, "Small": 28, "Medium": 32, "Large": 36}


def wait_for_socket(proc, log):
    # Restrict the test to the endpoint announced by this process. Never search by app name.
    deadline = time.monotonic() + 45
    while proc.poll() is None and time.monotonic() < deadline:
        match = re.search(rb"\[makepad-remote\] pid=\d+ .*?socket=(\S+)\n", log.read_bytes())
        if match:
            return os.fsdecode(match[1])
        time.sleep(0.05)
    raise RuntimeError(f"Button fixture failed to start, exit code {proc.poll()}. See {log}")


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
        raise RuntimeError(f"Button fixture did not settle: {status}")

    def nodes():
        tree = remote("ui", "json=1")
        (output / "last.json").write_text(json.dumps(tree, ensure_ascii=False, indent=2))
        return [n for t in tree["trees"] for n in t["nodes"]]

    def button(name):
        hits = [n for n in nodes() if n["role"] == "button" and n["name"] == name]
        if len(hits) != 1:
            raise AssertionError(f"Expected one {name!r} button, found {len(hits)}")
        return hits[0]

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
        return selected[0]["name"] if selected else None

    def traverse(expected, reverse=False):
        press("Tab", reverse)
        actual = focus()
        if actual != expected:
            raise AssertionError(f"Tab reverse={reverse}: expected {expected!r}, got {actual!r}")

    def expect_output(text):
        settle()
        outputs = [n["name"] for n in nodes() if n["path"].split(".")[-1] == "output"]
        if outputs != [text]:
            raise AssertionError(f"Expected {text!r}, got {outputs}")

    def check_controls():
        # M0 geometry belongs to the test, independent of the portal chrome.
        samples = [(name, 280 + 112 * i, 288) for i, name in enumerate(VARIANTS)]
        samples.append(("Disabled", 833.5, 440))
        for name, cx, cy in samples:
            x, y, w, h = button(name)["bounds"]
            if h != 32 or max(abs(x + w / 2 - cx), abs(y + h / 2 - cy)) > 1 / 64:
                raise AssertionError(f"{name} moved from its M0 center: {(x, y, w, h)}")
        for name, height in SIZES.items():
            if button(name)["bounds"][3] != height:
                raise AssertionError(f"{name} must be {height} logical px high")
        for name in ("First", "Unavailable", "Waiting", "Disabled", "Last"):
            if "disabled" not in button(name)["states"]:
                raise AssertionError(f"{name} must remain in the tree as disabled")

    def exercise_navigation():
        click("Makepad")
        expect_output("Makepad #1")
        if focus() != "Makepad":
            raise AssertionError("Pointer focus on the upstream Button was lost")
        stops = ("Continue", "Back", *VARIANTS, *SIZES)
        for name in (*stops, "Makepad"):
            traverse(name)
        for name in (*reversed(stops), "Makepad"):
            traverse(name, reverse=True)
        traverse("Continue")
        press("KeyD")
        if "disabled" not in button("Continue")["states"] or focus() == "Continue":
            raise AssertionError("A newly disabled control retained keyboard focus")
        click("Makepad")
        expect_output("Makepad #2")
        traverse("Back")
        traverse("Makepad", reverse=True)
        press("KeyD")
        if "disabled" in button("Continue")["states"] or focus() != "Makepad":
            raise AssertionError("Re-enabling Continue failed or stole focus")
        traverse("Continue")
        press("ReturnKey")
        expect_output("Continue #3")
        click("Default")
        expect_output("Default #4")
        press("Space")
        expect_output("Default #5")
        press("ReturnKey")
        expect_output("Default #6")
        traverse("Secondary")
        press("Space")
        expect_output("Secondary #7")
        click("Disabled")
        expect_output("Secondary #7")
        for count, name in enumerate((*VARIANTS[1:], *SIZES), start=8):
            click(name)
            expect_output(f"{name} #{count}")
        # A theme reload must not reset the host or duplicate listeners.
        press("KeyT")
        press("KeyT")
        click("Outline")
        expect_output(f"Outline #{count + 1}")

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
            path = "default_btn" if scenario == "button" else "save"
            remote("ui", "wait", f"q=path={path}", "timeout_ms=750", "json=1")
            break
        except RuntimeError as error:
            if not any(s in str(error).lower() for s in ("no window", "no tree yet", "ui wait timed out")):
                raise
        if time.monotonic() >= deadline:
            raise RuntimeError("Fixture did not publish its Button tree")
        time.sleep(0.1)
    for theme in ("light", "dark"):
        if theme == "dark":
            if scenario == "button":
                press("KeyT")
            else:
                click("Toggle theme")
        settle()
        if scenario == "button":
            check_controls()
        capture(theme)
    if (output / "dark.png").read_bytes() == (output / "light.png").read_bytes():
        raise AssertionError("Changing themes did not change the rendered image")
    if scenario == "button":
        press("KeyT")
        exercise_navigation()


def main(scenario="button"):
    binary_name = {"button": "navigation", "captions": "captions"}[scenario]
    app = TARGET / "debug/examples" / binary_name
    for binary in (app, REMOTE):
        if not binary.is_file():
            raise SystemExit(f"Build {binary} first using scripts/check-ui")
    artifacts = TARGET / "scenarios"
    artifacts.mkdir(parents=True, exist_ok=True)
    output = Path(tempfile.mkdtemp(prefix=f"{scenario}-", dir=artifacts))
    print(f"Artifacts: {output}", flush=True)
    log = output / "fixture.log"
    with log.open("wb") as stderr:
        proc = subprocess.Popen(
            [app, "--remote", "--virtual-clock", "--window", "1120x800@2", "--seed", "1"],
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
    if scenario == "button":
        print("PASS: M0 geometry, sizes, activation, Tab / Shift+Tab, dynamic disable and re-enable")
    return output


if __name__ == "__main__":
    main()

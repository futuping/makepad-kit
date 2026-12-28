"""Probe one hidden native Gallery from the same checkout as makepad-remote.

Run after building both binaries: direnv exec . python3 tests/scenarios/button.py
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


def wait_for_socket(proc, log):
    # Restrict the test to the endpoint announced by this process. Never search by app name.
    deadline = time.monotonic() + 45
    while proc.poll() is None and time.monotonic() < deadline:
        match = re.search(rb"\[makepad-remote\] pid=\d+ .*?socket=(\S+)\n", log.read_bytes())
        if match:
            return os.fsdecode(match[1])
        time.sleep(0.05)
    raise RuntimeError(f"Gallery failed to start, exit code {proc.poll()}. See {log}")


def exercise(socket, output):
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
            remote("ui", "wait", "q=path=default_btn", "timeout_ms=750", "json=1")
            break
        except RuntimeError as error:
            if not any(s in str(error).lower() for s in ("no window", "no tree yet", "ui wait timed out")):
                raise
        if time.monotonic() >= deadline:
            raise RuntimeError("Gallery did not publish its Button tree")
        time.sleep(0.1)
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
    click("Outline")
    inspect("Outline", 1)


def main():
    for binary in (GALLERY, REMOTE):
        if not binary.is_file():
            raise SystemExit(f"Build {binary} first (or set GALLERY_BIN / MAKEPAD_REMOTE_BIN)")
    artifacts = TARGET / "scenarios"
    artifacts.mkdir(parents=True, exist_ok=True)
    output = Path(tempfile.mkdtemp(prefix="button-", dir=artifacts))
    print(f"Artifacts: {output}", flush=True)
    log = output / "gallery.log"
    with log.open("wb") as stderr:
        proc = subprocess.Popen(
            [GALLERY, "--remote", "--virtual-clock", "--window", "1120x800@2", "--seed", "1"],
            env=dict(os.environ, MAKEPAD_HIDE_WINDOWS="1", MAKEPAD_MUTE="1"),
            cwd=ROOT,
            start_new_session=True,
            stdout=stderr,
            stderr=stderr,
        )
        socket = None
        try:
            socket = wait_for_socket(proc, log)
            exercise(socket, output)
        finally:
            try:
                if socket and proc.poll() is None:
                    subprocess.run([REMOTE, "app", socket, "quit"], timeout=5, capture_output=True)
                proc.wait(timeout=5)
            except subprocess.TimeoutExpired:
                if proc.poll() is None:
                    os.killpg(proc.pid, signal.SIGTERM)
                    proc.wait(timeout=5)
    print("PASS: six variants, four sizes, keyboard, disabled state, themes, Inspector and Reset")
    return output


if __name__ == "__main__":
    main()

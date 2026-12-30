"""Verify v0.3 Batch B6 end-to-end dual-window `Data Workbench` integration
(`tests/fixtures/kit-only/examples/workbench.rs`) across Light/Dark themes and
200% / 125% DPI scales:
1. Tree leaf selection -> opens duplicate-named `query.sql` tabs (`leaf_east` & `leaf_eu`),
   edits `10,000 × 12` `KitDataGrid` (`R42/C3`), resizes column `C2`, switches Light/Dark/Light
   themes while keeping selection/edits bound to stable `(TabId, RowId)`.
2. Unified `CommandId` (`cmd.export_row`) executed from `KitToolbar`, `KitContextMenu`,
   `KitCommandPalette`, and keyboard shortcut (`4` identical `(command_id, target_id, window_id)`
   invocations when enabled, `0` when disabled); `KitShortcutRecorder` conflict + cancel preserves
   the original shortcut.
3. `KitDockLayout` save -> reopen -> missing plugin recovery keeping primary `editor` visible,
   workspace-local reset leaving Window B untouched, and cross-window popup menu + `Escape`
   isolation + `10,000`-item virtualized `KitComboBox` bounded row count (`<= 20`).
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
APP = TARGET / "debug/examples/workbench"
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
    raise RuntimeError(f"workbench failed to start, exit code {proc.poll()}. See {log}")


def parse_pool(label_text):
    m = re.search(r"grid=(\d+)\s+vlist=(\d+)\s+combo=(\d+)", label_text)
    if not m:
        raise AssertionError(f"Cannot parse pool counts from {label_text!r}")
    return int(m.group(1)), int(m.group(2)), int(m.group(3))


def run_scale(scale):
    for binary in (APP, REMOTE):
        if not binary.is_file():
            raise SystemExit(f"Build {binary} first")
    artifacts = TARGET / "scenarios"
    artifacts.mkdir(parents=True, exist_ok=True)
    tag = str(scale).replace(".", "p")
    output = Path(tempfile.mkdtemp(prefix=f"workbench-b6-{tag}x-", dir=artifacts))
    print(f"Artifacts ({scale}x): {output}", flush=True)
    log = output / "workbench.log"

    with log.open("wb") as stderr:
        proc = subprocess.Popen(
            [APP, "--remote", "--virtual-clock", "--window", f"1180x780@{scale}", "--seed", "1"],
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
                    [REMOTE, "app", socket, *args], capture_output=True, text=True, timeout=45
                )
                if res.returncode:
                    raise RuntimeError(f"{args}: {res.stdout} {res.stderr}")
                return json.loads(res.stdout)

            def settle(max_iters=6):
                remote("step", "frames=4", "wait_loads=1")
                for _ in range(max_iters):
                    st = remote("settled")
                    if st["settled"]:
                        return
                    remote("step", "frames=4", "wait_loads=1")

            def all_trees():
                return remote("ui", "json=1")["trees"]

            def nodes():
                return [n for t in all_trees() for n in t["nodes"]]

            def by_suffix(suffix):
                hits = [
                    n
                    for n in nodes()
                    if n.get("path", "") == suffix or n.get("path", "").endswith(f".{suffix}")
                ]
                if len(hits) != 1:
                    raise AssertionError(f"Expected one {suffix!r}, found {len(hits)}")
                return hits[0]

            def click_node(node, win_id=None):
                x, y, w, h = node["bounds"]
                extra = [f"w={win_id}"] if win_id is not None else []
                remote("click", *extra, f"x={x + w / 2}", f"y={y + h / 2}", "wait=1")
                settle()

            def click_button(name):
                hits = [n for n in nodes() if n["role"] == "button" and n["name"] == name]
                if len(hits) != 1:
                    raise AssertionError(f"Expected one {name!r} button, found {len(hits)}")
                click_node(hits[0])

            def press(code, win_id=None):
                extra = [f"w={win_id}"] if win_id is not None else []
                remote("key", *extra, "k=press", f"c={code}", "wait=1")
                remote("step", "frames=6", "wait_loads=1")
                settle()

            def window_id_for_suffix(suffix):
                for t in all_trees():
                    for n in t["nodes"]:
                        p = n.get("path", "")
                        if p == suffix or p.endswith(f".{suffix}"):
                            return t["window"]
                raise AssertionError(f"Could not find window for {suffix!r}")

            deadline = time.monotonic() + 35
            while True:
                try:
                    remote("step", "frames=4", "wait_loads=1")
                    remote("ui", "wait", "q=path=wb_dock_a", "timeout_ms=900", "json=1")
                    break
                except RuntimeError as error:
                    if not any(
                        s in str(error).lower()
                        for s in ("no window", "no tree yet", "ui wait timed out")
                    ):
                        raise
                if time.monotonic() >= deadline:
                    raise RuntimeError("workbench did not publish its UI tree")
                time.sleep(0.1)

            # Verify dual windows (`wb_dock_a` in Window A and `wb_dock_b` in Window B)
            by_suffix("wb_dock_a")
            by_suffix("wb_dock_b")

            # Check bounded 10k pools (`10k × 12` DataGrid & `10k` VirtualList)
            gm, vm, cm = parse_pool(by_suffix("wb_pool_status")["name"])
            if not (4 <= gm <= 16):
                raise AssertionError(f"Expected bounded DataGrid pool (4..=16), got {gm}")
            if not (3 <= vm <= 20):
                raise AssertionError(f"Expected bounded VirtualList pool (3..=20), got {vm}")

            # 1. Resting Light & Dark screenshots + pixel ink check on 10k×12 `wb_grid`!
            for theme in ("light", "dark"):
                shot = output / f"{theme}.png"
                remote("grab", f"out={shot}")
                img = srgb(shot)
                expected_w = round(1180 * scale)
                expected_h = round(780 * scale)
                if img.size != (expected_w, expected_h):
                    raise AssertionError(f"{theme}@{scale}: expected {expected_w}x{expected_h}, got {img.size}")
                gx, gy, gw, gh = by_suffix("wb_grid")["bounds"]
                if gw < 300 or gh < 180:
                    raise AssertionError(f"{theme}@{scale}: wb_grid collapsed ({gw}x{gh})")
                bg = (255, 255, 255) if theme == "light" else (10, 10, 10)
                px_data = img.load()
                ink = 0
                for py in range(max(0, int(gy * scale)), min(img.height, int((gy + gh) * scale)), 3):
                    for px in range(max(0, int(gx * scale)), min(img.width, int((gx + gw) * scale)), 3):
                        if max(abs(c - b) for c, b in zip(px_data[px, py], bg)) >= 10:
                            ink += 1
                if ink < 120:
                    raise AssertionError(f"{theme}@{scale}: wb_grid lacks visible ink ({ink})")
                click_button("Toggle theme")

            # 2. Edit R42/C3 in `leaf_east`, widen C2, open 2nd duplicate `"query.sql"` tab (`leaf_eu`),
            #    toggle Light -> Dark -> Light, switch back to `leaf_east`, verify stable IDs!
            click_button("Edit R42/C3")
            click_node(by_suffix("wb_resize_c2_btn"))
            st1 = by_suffix("wb_grid_status")["name"]
            if "Tab: leaf_east" not in st1 or "R42Val: EDITED_EAST_R42" not in st1 or "ColC2: 140" not in st1:
                raise AssertionError(f"Edit/Resize on leaf_east failed: {st1}")

            click_button("Open EU query.sql")
            st_eu = by_suffix("wb_grid_status")["name"]
            if "Tab: leaf_eu" not in st_eu or "R42Val: EU_R42_C3" not in st_eu or "ColC2: 116" not in st_eu:
                raise AssertionError(f"Duplicate tab `leaf_eu` leaked `leaf_east` state: {st_eu}")

            # Toggle theme while on `leaf_eu`, then click the first `"query.sql"` tab pill to return to `leaf_east`!
            click_button("Toggle theme")
            click_button("Toggle theme")
            dup_tabs = [n for n in nodes() if n["role"] == "tab" and "query.sql" in n.get("name", "")]
            if len(dup_tabs) < 2:
                raise AssertionError(f"Expected 2 duplicate 'query.sql' tabs, found {dup_tabs}")
            click_node(dup_tabs[0])
            st_back = by_suffix("wb_grid_status")["name"]
            if "Tab: leaf_east" not in st_back or "R42Val: EDITED_EAST_R42" not in st_back or "ColC2: 140" not in st_back:
                raise AssertionError(f"Returning to `leaf_east` after theme toggle lost state: {st_back}")

            # 3. Unified CommandId (`cmd.export_row`) across all 4 entry points:
            #    (a) Toolbar button
            tb_export = [
                n for n in nodes()
                if n["role"] == "button" and n.get("name") == "Export Row" and ".wb_toolbar." in n.get("path", "")
            ]
            if len(tb_export) != 1:
                raise AssertionError(f"Expected Toolbar Export Row button, found {tb_export}")
            click_node(tb_export[0])

            #    (b) ContextMenu item (`Open Context` -> click `"Export Row"` `menu_item`)
            click_button("Open Context")
            ctx_items = [
                n for n in nodes()
                if n["role"] in ("menu_item", "menuitem") and "Export Row" in n.get("name", "")
            ]
            if len(ctx_items) != 1:
                raise AssertionError(f"Expected ContextMenu Export Row menu_item, found {ctx_items}")
            click_node(ctx_items[0])

            #    (c) CommandPalette (`Open Palette` -> `ReturnKey` on highlighted first command `Export Row`)
            click_button("Open Palette")
            press("ReturnKey")

            #    (d) Keyboard shortcut (`Fire Hotkey` -> resolves `⌘E` via `CommandRegistry::resolve_shortcut`)
            click_button("Fire Hotkey")

            cmd_st = by_suffix("wb_cmd_status")["name"]
            if "count=4 same4=true" not in cmd_st or "target=leaf_east:R42 win=main-win" not in cmd_st:
                raise AssertionError(f"Expected 4 identical unified command invocations, got: {cmd_st}")

            # Disable `cmd.export_row` and attempt all 4 entry points -> count MUST stay 4!
            dis_sw = [n for n in nodes() if n["role"] == "switch" and "Disable Export" in n.get("name", "")]
            if len(dis_sw) != 1:
                raise AssertionError("Missing Disable Export switch")
            click_node(dis_sw[0])

            click_node(tb_export[0])
            click_button("Open Context")
            press("ReturnKey")
            press("Escape")
            click_button("Open Palette")
            press("ReturnKey")
            press("Escape")
            click_button("Fire Hotkey")

            cmd_dis_st = by_suffix("wb_cmd_status")["name"]
            if "count=4 " not in cmd_dis_st:
                raise AssertionError(f"Disabled command executed unexpectedly: {cmd_dis_st}")

            # Re-enable `cmd.export_row`, test ShortcutRecorder conflict (`Shift+Cmd+P`) + cancel -> original `⌘E` still fires (#5)!
            click_node(dis_sw[0])
            click_button("Conflict + Cancel")
            click_button("Fire Hotkey")
            cmd_after_cancel = by_suffix("wb_cmd_status")["name"]
            if "count=5 " not in cmd_after_cancel:
                raise AssertionError(f"Original ⌘E shortcut failed after conflict cancel: {cmd_after_cancel}")

            # 4. 10,000-item Virtualized ComboBox bounded mount + Dual-Window Menu & Escape Isolation!
            win_a_id = window_id_for_suffix("wb_dock_a")
            win_b_id = window_id_for_suffix("wb_dock_b")
            if win_a_id == win_b_id:
                raise AssertionError(f"Expected distinct OS window IDs, got {win_a_id}")

            # Open 10,000-item virtualized ComboBox popup in Window A via its Toggle options chevron
            combo_toggles = [
                n for n in nodes()
                if n["role"] in ("button", "icon_button")
                and n.get("name") == "Toggle options"
                and ".wb_combo." in n.get("path", "")
            ]
            if len(combo_toggles) != 1:
                raise AssertionError(f"Expected wb_combo Toggle options button, found {combo_toggles}")
            click_node(combo_toggles[0])

            _, _, combo_mounted = parse_pool(by_suffix("wb_pool_status")["name"])
            if not (8 <= combo_mounted <= 20):
                raise AssertionError(f"Expected 10k ComboBox virtualized rows in 8..=20, got {combo_mounted}")
            combo_opts = [n for n in nodes() if n["role"] == "option"]
            if len(combo_opts) > 25:
                raise AssertionError(f"Expected virtualized semantic option count <= 25, got {len(combo_opts)}")
            press("Escape")

            # Open `KitSelect` menus in BOTH Window A (`wb_main_select`) and Window B (`wb_aux_select`) simultaneously!
            press("F8")
            iso_both = by_suffix("wb_iso_status")["name"]
            if "menuA=true menuB=true" not in iso_both:
                raise AssertionError(f"Expected both windows' menus open simultaneously, got {iso_both}")

            # Focus Window B and dispatch global Escape across Root -> closes ONLY Window B's menu (`menuA=true menuB=false`)!
            press("F9")
            iso_after_esc_b = by_suffix("wb_iso_status")["name"]
            if "menuA=true menuB=false" not in iso_after_esc_b:
                raise AssertionError(f"Escape in Window B leaked into Window A: {iso_after_esc_b}")

            # Focus Window A and dispatch global Escape across Root -> closes Window A's menu (`menuA=false menuB=false`)!
            press("F10")
            iso_after_esc_a = by_suffix("wb_iso_status")["name"]
            if "menuA=false menuB=false" not in iso_after_esc_a:
                raise AssertionError(f"Escape in Window A did not close Window A menu: {iso_after_esc_a}")

            # 5. DockLayout save -> reopen -> remove plugin degraded recovery -> workspace-local reset!
            click_button("Split Win B")
            click_button("Save Dock")
            click_button("Reopen Dock")
            iso_reopen = by_suffix("wb_iso_status")["name"]
            if "dockA=3 primA=true rawA=false dockB=3" not in iso_reopen:
                raise AssertionError(f"Dock save/reopen failed: {iso_reopen}")

            click_button("Remove Plugin")
            remote("grab", f"out={output / 'workbench_degraded_recovery_light.png'}")
            iso_deg = by_suffix("wb_iso_status")["name"]
            if "primA=true rawA=true dockB=3" not in iso_deg:
                raise AssertionError(f"Dock missing-plugin recovery failed: {iso_deg}")

            click_button("Reset Win A Dock")
            iso_reset = by_suffix("wb_iso_status")["name"]
            if "dockA=2 primA=true rawA=false dockB=3" not in iso_reset:
                raise AssertionError(f"Resetting Window A Dock leaked into Window B: {iso_reset}")

        finally:
            if proc.poll() is None:
                os.killpg(proc.pid, signal.SIGTERM)
                try:
                    proc.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    os.killpg(proc.pid, signal.SIGKILL)

    log_text = log.read_text(errors="replace")
    if "\n[E] " in log_text or log_text.startswith("[E] "):
        raise AssertionError(f"Runtime script/log error in workbench ({scale}x):\n{log_text}")
    return output


def main():
    out2 = None
    for scale in (2.0, 1.25):
        res = run_scale(scale)
        if scale == 2.0:
            out2 = res
    print("workbench (B6): PASS (2.0x & 1.25x)", flush=True)
    return out2


if __name__ == "__main__":
    main()

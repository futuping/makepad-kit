"""Verify v0.3 Batch B3 `data` controls (`K-034 KitVirtualList` and `K-035 KitTreeView`)
in the standalone `kit-only` consumer (`--features data` solo!) across Light/Dark themes
and 200% / 125% DPI scales.
"""

from io import BytesIO
import json
import math
import os
from pathlib import Path
import re
import signal
import subprocess
import sys
import tempfile
import time

from PIL import Image, ImageCms


ROOT = Path(__file__).resolve().parents[2]
TARGET = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")).resolve()
APP = TARGET / "debug/examples/data_controls"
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
    raise RuntimeError(f"data_controls failed to start, exit code {proc.poll()}. See {log}")


def has_state(node, state):
    raw = node.get("states", "")
    tokens = raw.split(",") if isinstance(raw, str) else list(raw)
    return state in tokens


def check_pixels_and_semantics(image_path, nodes, scale, theme):
    img = srgb(image_path)
    expected_w = round(960 * scale)
    expected_h = round(720 * scale)
    if img.size != (expected_w, expected_h):
        raise AssertionError(f"{theme}@{scale}: expected {expected_w}x{expected_h}, got {img.size}")
    pixels = img.load()
    bg = (255, 255, 255) if theme == "light" else (10, 10, 10)
    corner = pixels[2, 2]
    if max(abs(c - b) for c, b in zip(corner, bg)) > 4:
        raise AssertionError(f"{theme}@{scale}: expected bg {bg} at corner, got {corner}")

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

    tv = by_suffix("tv_main")
    if tv["role"] != "tree" or tv.get("value") != "bill-idx" or has_ink(tv["bounds"], min_delta=8) < 80:
        raise AssertionError(f"{theme}@{scale}: tv_main expected tree=bill-idx, got {tv}")

    vl = by_suffix("vl_main")
    if vl["role"] != "list" or vl.get("value") != "row-0" or has_ink(vl["bounds"], min_delta=8) < 80:
        raise AssertionError(f"{theme}@{scale}: vl_main expected list=row-0, got {vl}")

    # Crucial bounded-virtualization assertion: 10,000 rows MUST mount <= 20 list_item nodes!
    list_items = [n for n in nodes if n["role"] == "list_item" and ".vl_main." in n.get("path", "")]
    if not (5 <= len(list_items) <= 20):
        raise AssertionError(
            f"{theme}@{scale}: 10k KitVirtualList mounted {len(list_items)} list_items (expected 5..=20)"
        )

    for dis_id in ("tv_disabled", "vl_disabled"):
        dn = by_suffix(dis_id)
        if not has_state(dn, "disabled") or has_state(dn, "focusable"):
            raise AssertionError(f"{dis_id} expected disabled & !focusable: {dn}")


def run_scale(scale):
    for binary in (APP, REMOTE):
        if not binary.is_file():
            raise SystemExit(f"Build {binary} first")
    artifacts = TARGET / "scenarios"
    artifacts.mkdir(parents=True, exist_ok=True)
    tag = str(scale).replace(".", "p")
    output = Path(tempfile.mkdtemp(prefix=f"data-b3-{tag}x-", dir=artifacts))
    print(f"Artifacts ({scale}x): {output}", flush=True)
    log = output / "data_controls.log"

    with log.open("wb") as stderr:
        proc = subprocess.Popen(
            [APP, "--remote", "--virtual-clock", "--window", f"960x720@{scale}", "--seed", "1"],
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

            deadline = time.monotonic() + 30
            while True:
                try:
                    remote("step", "frames=2", "wait_loads=1")
                    remote("ui", "wait", "q=path=vl_main", "timeout_ms=750", "json=1")
                    break
                except RuntimeError as error:
                    if not any(
                        s in str(error).lower()
                        for s in ("no window", "no tree yet", "ui wait timed out")
                    ):
                        raise
                if time.monotonic() >= deadline:
                    raise RuntimeError("data_controls did not publish its UI tree")
                time.sleep(0.1)

            # 1. Resting Light & Dark screenshots + pixel & bounded-mount assertions
            for theme in ("light", "dark"):
                shot = output / f"{theme}.png"
                remote("grab", f"out={shot}")
                snap = nodes()
                (output / f"{theme}.json").write_text(
                    json.dumps(snap, ensure_ascii=False, indent=2)
                )
                check_pixels_and_semantics(shot, snap, scale, theme)
                click_button("Toggle theme")

            # 2. K-034 VirtualList: 10k rapid roundtrip -> anchor row-4200+12 -> head/tail insert + late height growth -> recycle at 9800 -> empty CTA!
            click_button("VL End")
            if not any(
                n["role"] == "list_item" and n.get("value") == "row-9999" for n in nodes()
            ):
                raise AssertionError("Expected row-9999 mounted at VL End")
            click_button("VL Top")
            if not any(n["role"] == "list_item" and n.get("value") == "row-0" for n in nodes()):
                raise AssertionError("Expected row-0 mounted at VL Top")

            click_button("Anchor 4200")
            if "anc=row-4200+12 sel=row-4200" not in by_suffix("vl_status")["name"]:
                raise AssertionError(f"Anchor 4200 failed: {by_suffix('vl_status')}")
            remote("grab", f"out={output / 'vlist_anchored_4200_light.png'}")

            click_button("Insert+Grow")
            if (
                "total=10002" not in by_suffix("vl_status")["name"]
                or "anc=row-4200+12" not in by_suffix("vl_status")["name"]
            ):
                raise AssertionError(
                    f"Head/tail insert + late growth shifted ScrollAnchor: {by_suffix('vl_status')}"
                )

            click_button("Recycle 9800")
            mounted_9800 = [
                n for n in nodes() if n["role"] == "list_item" and ".vl_main." in n.get("path", "")
            ]
            if not (5 <= len(mounted_9800) <= 20):
                raise AssertionError(f"Unexpected mounted count at 9800: {len(mounted_9800)}")
            leaked = [
                n
                for n in mounted_9800
                if has_state(n, "selected") or has_state(n, "focused") or has_state(n, "invalid")
            ]
            if leaked:
                raise AssertionError(f"Recycled VirtualList rows leaked state: {leaked}")

            click_button("Clear VL")
            if "total=0 mounted=0" not in by_suffix("vl_status")["name"]:
                raise AssertionError(f"Expected empty VL, got {by_suffix('vl_status')}")
            click_button("Reload 10k")
            if "total=10000" not in by_suffix("vl_status")["name"]:
                raise AssertionError("Empty CTA Reload 10k failed")

            # 3. K-035 TreeView: duplicate-name reorder (`bill-idx` -> `svc-auth`), collapse focus retreat,
            #    keyboard ArrowRight/ArrowLeft, lazy failure + retry + stale response discard!
            click_button("Reorder Dup")
            if "sel=bill-idx foc=bill-idx" not in by_suffix("tv_status")["name"]:
                raise AssertionError(f"Duplicate-name reorder lost NodeId: {by_suffix('tv_status')}")

            click_button("Collapse Auth")
            if "sel=bill-idx foc=svc-auth" not in by_suffix("tv_status")["name"]:
                raise AssertionError(
                    f"Collapsing branch failed to retreat focus to svc-auth while keeping sel=bill-idx: {by_suffix('tv_status')}"
                )

            # Focus TreeView, press ArrowRight twice (expand svc-auth -> focus bill-idx), then ArrowLeft (focus svc-auth)!
            tv_row_auth = [
                n for n in nodes() if n["role"] == "tree_item" and n.get("value") == "svc-auth"
            ][0]
            click_node(tv_row_auth)
            press("ArrowRight")  # Expands svc-auth
            press("ArrowRight")  # Enters first child bill-idx
            if "foc=bill-idx" not in by_suffix("tv_status")["name"]:
                raise AssertionError(f"ArrowRight failed to enter child bill-idx: {by_suffix('tv_status')}")
            press("ArrowLeft")  # Retreats to parent svc-auth
            if "foc=svc-auth" not in by_suffix("tv_status")["name"]:
                raise AssertionError(f"ArrowLeft failed to retreat to parent svc-auth: {by_suffix('tv_status')}")

            # Lazy load error -> retry -> stale epoch discard!
            click_node(by_suffix("tv_fail_sw"))
            lazy_row = [
                n for n in nodes() if n["role"] == "tree_item" and n.get("value") == "svc-archive"
            ][0]
            # Click chevron of `svc-archive` (left side) to trigger failed lazy load!
            lx, ly, lw, lh = lazy_row["bounds"]
            remote("click", f"x={lx + 14.0}", f"y={ly + lh * 0.5}", "wait=1")
            settle()
            err_row = [
                n for n in nodes() if n["role"] == "tree_item" and n.get("value") == "svc-archive"
            ][0]
            if not has_state(err_row, "invalid") or "Retry" not in err_row["name"]:
                raise AssertionError(f"Expected lazy load error + Retry, got {err_row}")
            remote("grab", f"out={output / 'tree_lazy_error_light.png'}")

            # Click Retry (right side of `svc-archive` row) -> loads `arch-2026`!
            ex, ey, ew, eh = err_row["bounds"]
            remote("click", f"x={ex + ew - 18.0}", f"y={ey + eh * 0.5}", "wait=1")
            settle()
            if not any(
                n["role"] == "tree_item" and n.get("value") == "arch-2026" for n in nodes()
            ):
                raise AssertionError("Lazy retry failed to attach arch-2026")

            click_button("Send Stale")
            if "stale=1" not in by_suffix("tv_status")["name"]:
                raise AssertionError(f"Stale lazy response was not discarded: {by_suffix('tv_status')}")

            # Theme reload + zero programmatic echo + Tab disabled-skip audit on Stage B3
            press("F3")
            press("F3")
            click_button("Reset")
            if by_suffix("echo_status")["name"] != "Echoes: 0":
                raise AssertionError(f"Programmatic reset leaked echo: {by_suffix('echo_status')}")

            for _ in range(16):
                press("Tab")
                fn = focused_node()
                if fn and has_state(fn, "disabled"):
                    raise AssertionError(f"Disabled control focused during Tab: {fn}")
            for _ in range(16):
                press("Tab", shift=True)
                fn = focused_node()
                if fn and has_state(fn, "disabled"):
                    raise AssertionError(f"Disabled control focused during Shift+Tab: {fn}")

            # 4. Stage B4: K-036 KitTable, K-037 KitDataGrid (10,000 × 12), K-039 KitPagination!
            click_button("Switch B4")
            for theme in ("light", "dark"):
                b4_shot = output / f"b4_{theme}.png"
                remote("grab", f"out={b4_shot}")
                b4_img = srgb(b4_shot)
                bg = (255, 255, 255) if theme == "light" else (10, 10, 10)
                if max(abs(c - b) for c, b in zip(b4_img.load()[2, 2], bg)) > 4:
                    raise AssertionError(f"B4 {theme}@{scale}: unexpected bg")
                click_button("Toggle theme")

            # Verify 10,000 × 12 DataGrid mounts <= 16 row nodes!
            dg_rows = [n for n in nodes() if n["role"] == "row" and ".dg_main." in n.get("path", "")]
            if not (4 <= len(dg_rows) <= 16):
                raise AssertionError(
                    f"10k × 12 KitDataGrid mounted {len(dg_rows)} rows (expected 4..=16)"
                )
            dg_dis = by_suffix("dg_disabled")
            if not has_state(dg_dis, "disabled") or has_state(dg_dis, "focusable"):
                raise AssertionError(f"dg_disabled expected disabled & !focusable: {dg_dis}")

            # K-036 Table: long CJK/Latin cell preserves full accessible value & never overlaps Inspect button;
            # keyboard Enter triggers row action; Empty Table keeps all 3 ColumnHeaders!
            long_cells = [
                n
                for n in nodes()
                if n["role"] == "cell"
                and ".tbl_main." in n.get("path", "")
                and "超长多语言描述" in n.get("value", "")
            ]
            if len(long_cells) != 1:
                raise AssertionError(f"Expected full accessible long cell in tbl_main, got {long_cells}")
            inspect_btns = [
                n
                for n in nodes()
                if n["role"] == "button"
                and ".tbl_main." in n.get("path", "")
                and n.get("name") == "Inspect"
            ]
            if len(inspect_btns) != 1:
                raise AssertionError(f"Expected 1 Inspect button in tbl_main, got {inspect_btns}")
            cx0, _, cw0, _ = long_cells[0]["bounds"]
            bx0, _, _, _ = inspect_btns[0]["bounds"]
            if cx0 + cw0 > bx0 + 0.5:
                raise AssertionError(
                    f"Long table cell overlapped Inspect button: cell={long_cells[0]['bounds']}, btn={inspect_btns[0]['bounds']}"
                )
            click_node(inspect_btns[0])
            if "act=sh-01:inspect" not in by_suffix("tbl_status")["name"]:
                raise AssertionError(f"Table row action failed: {by_suffix('tbl_status')}")

            click_button("TBL Empty")
            remote("grab", f"out={output / 'b4_table_empty_light.png'}")
            empty_headers = [
                n["name"]
                for n in nodes()
                if n["role"] == "column_header" and ".tbl_main." in n.get("path", "")
            ]
            if empty_headers != ["Shard", "Description", "QPS"]:
                raise AssertionError(f"Empty table lost column headers: {empty_headers}")
            click_button("TBL Fill")

            # K-037 DataGrid: edit R42/C3 -> sort off-screen -> confirm mutates ONLY R42, leaving R9957 intact!
            click_button("DG SortMidEdit")
            remote("grab", f"out={output / 'b4_grid_offscreen_edit_light.png'}")
            click_button("DG Commit")
            dg_st = by_suffix("dg_status")["name"]
            if "R42=SORTED_R42_OK" not in dg_st or "R9957=R9957_C3" not in dg_st:
                raise AssertionError(f"Sort-mid-edit mutated wrong row: {dg_st}")

            click_button("DG Conflict")
            if "R42=SERVER_V8" not in by_suffix("dg_status")["name"] or "note=rev_conflict" not in by_suffix("dg_status")["name"]:
                raise AssertionError(f"Revision conflict guard failed: {by_suffix('dg_status')}")

            click_button("DG DelMid")
            if "note=row_deleted" not in by_suffix("dg_status")["name"]:
                raise AssertionError(f"Deleted row mid-edit guard failed: {by_suffix('dg_status')}")

            # K-039 Pagination: 21 items @ Page 3 -> Delete #21 requests Page 2 strictly ONCE + rejects stale epoch!
            click_button("PG Del21")
            if "p=2/2 ps=10 reqs=1 stale=1" not in by_suffix("pg_status")["name"]:
                raise AssertionError(f"Pagination delete-last failed: {by_suffix('pg_status')}")
            click_button("PG Unknown")
            if "p=2/unk" not in by_suffix("pg_status")["name"] or by_suffix("echo_status")["name"] != "Echoes: 0":
                raise AssertionError(
                    f"Pagination unknown-total sync failed or echoed: {by_suffix('pg_status')} / {by_suffix('echo_status')}"
                )

            # Tab disabled-skip audit on Stage B4
            for _ in range(18):
                press("Tab")
                fn = focused_node()
                if fn and has_state(fn, "disabled"):
                    raise AssertionError(f"Disabled control focused on B4 Tab: {fn}")
            click_button("Switch B3")

        finally:
            if proc.poll() is None:
                os.killpg(proc.pid, signal.SIGTERM)
                try:
                    proc.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    os.killpg(proc.pid, signal.SIGKILL)
    log_text = log.read_text(errors="replace")
    if "\n[E] " in log_text or log_text.startswith("[E] "):
        raise AssertionError(f"Runtime script/log error in data_controls ({scale}x):\n{log_text}")
    return output


def main():
    out2 = None
    for scale in (2.0, 1.25):
        res = run_scale(scale)
        if scale == 2.0:
            out2 = res
    print("data_controls (B3 & B4): PASS (2.0x & 1.25x)", flush=True)
    return out2


if __name__ == "__main__":
    main()

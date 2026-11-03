"""HTML report page for tools/imgdiff.py: one self-contained file (pictures embedded as data URIs unless asked not to).

`render(verdict, images, embed)` returns the page text. `verdict` is the dictionary written to verdict.json,
`images` maps a/b/overlay/heatmap to PNG paths in the report folder.
"""
import base64
import html
from pathlib import Path

STYLE = """
:root{--bg:#fafafa;--fg:#1d1d1f;--mute:#666;--card:#fff;--line:#d8d8dc;--ok:#1a7f37;--bad:#c62828;--warn:#9a6700;--acc:#0b5fff}
@media (prefers-color-scheme:dark){:root:not([data-theme=light]){--bg:#17181b;--fg:#e6e6e8;--mute:#9a9aa2;--card:#202226;--line:#34363c;--ok:#4cc26a;--bad:#ff6b6b;--warn:#e0b341;--acc:#6ea0ff}}
:root[data-theme=dark]{--bg:#17181b;--fg:#e6e6e8;--mute:#9a9aa2;--card:#202226;--line:#34363c;--ok:#4cc26a;--bad:#ff6b6b;--warn:#e0b341;--acc:#6ea0ff}
*{box-sizing:border-box}body{margin:0;background:var(--bg);color:var(--fg);font:14px/1.45 system-ui,sans-serif}
main{max-width:1400px;margin:0 auto;padding:16px}h1{font-size:20px;margin:0 0 4px}h2{font-size:16px;margin:24px 0 8px}
.mute{color:var(--mute)}.ok{color:var(--ok)}.bad{color:var(--bad)}.warn{color:var(--warn)}
.card{background:var(--card);border:1px solid var(--line);border-radius:8px;padding:12px;margin:8px 0}
.badge{display:inline-block;padding:2px 10px;border-radius:12px;font-weight:600;border:1px solid currentColor}
table{border-collapse:collapse;width:100%}th,td{padding:4px 8px;border-bottom:1px solid var(--line);text-align:left;vertical-align:top}
td.n,th.n{text-align:right;font-variant-numeric:tabular-nums}code{font-family:ui-monospace,monospace;font-size:13px}
.tabs button{background:var(--card);color:var(--fg);border:1px solid var(--line);padding:4px 12px;border-radius:6px;cursor:pointer;margin-right:4px}
.tabs button.on{border-color:var(--acc);color:var(--acc);font-weight:600}
.stage{position:relative;display:inline-block;max-width:100%;line-height:0;border:1px solid var(--line)}
.stage img{max-width:100%;height:auto;display:block;image-rendering:pixelated}
.stage .top{position:absolute;left:0;top:0}
.cell{position:absolute;border:1px solid rgba(255,255,255,.35);font:11px/1.2 ui-monospace,monospace;color:#fff;text-shadow:0 0 3px #000,0 0 3px #000;padding:2px;pointer-events:none}
.cell.named{border:1px dashed #0ff}
.pane{display:none}.pane.on{display:block}
input[type=range]{width:100%;max-width:600px}
.scroll{max-height:420px;overflow:auto}
"""

SCRIPT = """
function show(id){document.querySelectorAll('.pane').forEach(p=>p.classList.toggle('on',p.id===id));
document.querySelectorAll('.tabs button').forEach(b=>b.classList.toggle('on',b.dataset.pane===id));}
function swipe(v){var t=document.getElementById('swipetop');t.style.clipPath='inset(0 '+(100-v)+'% 0 0)';}
document.querySelectorAll('.tabs button').forEach(b=>b.addEventListener('click',()=>show(b.dataset.pane)));
show('p-swipe');swipe(50);
"""


def esc(value):
    return html.escape(str(value))


def number(value, digits=3):
    return "n/a" if value is None else f"{value:.{digits}f}"


def image_source(path, embed):
    if not embed:
        return esc(Path(path).name)
    return "data:image/png;base64," + base64.b64encode(Path(path).read_bytes()).decode("ascii")


def verdict_badge(verdict):
    state = verdict["pass"]
    word, css = {True: ("PASS", "ok"), False: ("FAIL", "bad"), None: ("REPORT ONLY", "warn")}[state]
    return f'<span class="badge {css}">{word}</span>'


def checks_table(verdict):
    if not verdict["checks"]:
        return '<p class="mute">No limits were given: this page only reports.</p>'
    rows = "".join(
        f'<tr><td class="{"ok" if c["pass"] else "bad"}">{"ok" if c["pass"] else "FAIL"}</td><td>{esc(c["name"])}</td>'
        f'<td class="n">{esc(number(c["value"], 4) if isinstance(c["value"], (int, float)) else c["value"])}</td>'
        f'<td class="n">{esc(c["direction"])} {esc(c["limit"])}</td><td>{esc(c["detail"])}</td></tr>'
        for c in verdict["checks"])
    return f"<table><tr><th></th><th>check</th><th class=n>value</th><th class=n>limit</th><th>where</th></tr>{rows}</table>"


def metrics_table(verdict):
    m = verdict["metrics"]
    if not m:
        return ""
    by_channel = " / ".join(f"{v:.2f}" for v in m["rmse_percent_by_channel"])
    rows = [("RMSE (percent of range)", number(m["rmse_percent"])), ("RMSE per channel R / G / B", by_channel),
            ("mean absolute difference (percent)", number(m["mean_abs_percent"])),
            ("SSIM (luma, 8x8 windows, 1 = identical)", number(m["ssim"], 4)),
            (f"changed pixels (channel diff above {verdict['pixel_tol']}), percent", number(m["changed_percent"], 2)),
            ("largest channel difference", m["max_channel_diff"]), ("pixels", m["pixels"])]
    return "<table>" + "".join(f"<tr><td>{esc(k)}</td><td class=n>{esc(v)}</td></tr>" for k, v in rows) + "</table>"


def region_overlay(verdict, heat_src, named):
    """The heatmap with every region outlined and labelled with its RMSE, positioned in percent of the image."""
    width, height = verdict["size_a"]
    cells = []
    for name, r in verdict["regions"].items():
        css = "cell named" if name in named else "cell"
        cells.append(f'<div class="{css}" style="left:{100 * r["x"] / width:.3f}%;top:{100 * r["y"] / height:.3f}%;'
                     f'width:{100 * r["w"] / width:.3f}%;height:{100 * r["h"] / height:.3f}%">{esc(name)}<br>'
                     f'{r["rmse_percent"]:.2f}%</div>')
    return f'<div class="stage"><img src="{heat_src}" alt="heatmap">{"".join(cells)}</div>'


def region_table(verdict):
    rows = "".join(
        f'<tr><td>{esc(n)}</td><td class=n>{r["x"]},{r["y"]} {r["w"]}x{r["h"]}</td><td class=n>{r["rmse_percent"]:.3f}</td>'
        f'<td class=n>{number(r["ssim"], 4)}</td><td class=n>{r["changed_percent"]:.2f}</td></tr>'
        for n, r in sorted(verdict["regions"].items(), key=lambda item: -item[1]["rmse_percent"]))
    return ("<div class=scroll><table><tr><th>region</th><th class=n>x,y w x h</th><th class=n>rmse %</th>"
            f"<th class=n>ssim</th><th class=n>changed %</th></tr>{rows}</table></div>")


def positions_section(verdict):
    p = verdict["positions"]
    if p is None:
        sidecars = verdict.get("sidecars") or {}
        why = "turned off" if not sidecars else "need a sidecar JSON beside both images"
        return f'<p class="mute">No sidecar comparison ({esc(why)}).</p>'
    summary = (f'<p>{p["matched"]} points matched, <b class="{"bad" if p["nonzero"] else "ok"}">{p["nonzero"]}</b> differ, '
               f'largest difference {p["max_distance_px"]:.3f} px; {len(p["only_in_a"])} only in A, {len(p["only_in_b"])} only in B.</p>')
    cam = verdict_differences("camera", p["camera_differences"]) + verdict_differences("scene", p["scene_differences"])
    rows = "".join(
        f'<tr><td>{esc(r["label"])}</td><td class=n>{r["x"]},{r["y"]},{r["z"]}</td><td class=n>{r["a"][0]:g}, {r["a"][1]:g}</td>'
        f'<td class=n>{r["b"][0]:g}, {r["b"][1]:g}</td><td class="n {"bad" if r["distance"] else ""}">{r["dx"]:+g}, {r["dy"]:+g}</td>'
        f'<td class=n>{r["exact_dx"]:+g}, {r["exact_dy"]:+g}</td></tr>' for r in p["points"])
    missing = "".join(f"<li>only in A: {esc(x)}</li>" for x in p["only_in_a"][:50]) + \
              "".join(f"<li>only in B: {esc(x)}</li>" for x in p["only_in_b"][:50])
    table = ("<div class=scroll><table><tr><th>label</th><th class=n>square x,y,z</th><th class=n>A pixel x, y</th>"
             f"<th class=n>B pixel x, y</th><th class=n>B - A (px)</th><th class=n>B - A (exact, zoomed px)</th></tr>{rows}</table></div>")
    return summary + cam + (f"<ul>{missing}</ul>" if missing else "") + table


def verdict_differences(title, differences):
    if not differences:
        return ""
    items = "".join(f"<li><code>{esc(k)}</code>: A {esc(v[0])}, B {esc(v[1])}</li>" for k, v in differences.items())
    return f'<p class="warn">{esc(title)} values differ:</p><ul>{items}</ul>'


def render(verdict, images, embed=True):
    sources = {name: image_source(path, embed) for name, path in images.items()}
    head = (f'<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">'
            f'<title>imgdiff {esc(verdict["id"])}</title><style>{STYLE}</style></head><body><main>')
    title = (f'<h1>Image diff {verdict_badge(verdict)}</h1><p class="mute">A (reference): <code>{esc(verdict["a"])}</code><br>'
             f'B (candidate): <code>{esc(verdict["b"])}</code><br>{esc(verdict["created_utc"])}, size A {verdict["size_a"][0]}x{verdict["size_a"][1]}, '
             f'size B {verdict["size_b"][0]}x{verdict["size_b"][1]}</p>')
    if not verdict["metrics"]:
        return head + title + f'<div class="card">{checks_table(verdict)}</div></main></body></html>'
    named = {n for n in verdict["regions"] if not (n.startswith("r") and "c" in n and n[1:2].isdigit())}
    pictures = (
        '<div class="tabs"><button data-pane="p-swipe">Swipe A | B</button><button data-pane="p-overlay">Overlay</button>'
        '<button data-pane="p-heat">Heatmap and regions</button></div>'
        f'<div id="p-swipe" class="pane"><div class="stage"><img src="{sources["b"]}" alt="B">'
        f'<img id="swipetop" class="top" src="{sources["a"]}" alt="A"></div><br>'
        '<input type="range" min="0" max="100" value="50" oninput="swipe(this.value)"> <span class="mute">left part shows A, right part B; drag to the ends to see one image whole</span></div>'
        f'<div id="p-overlay" class="pane"><div class="stage"><img src="{sources["overlay"]}" alt="overlay"></div>'
        '<p class="mute">Half-and-half blend, darkened; red = pixels over the tolerance; green circle = A point, magenta cross = B point, yellow line = their offset.</p></div>'
        f'<div id="p-heat" class="pane">{region_overlay(verdict, sources["heatmap"], named)}'
        f'<p class="mute">Black = equal, white = RMS channel difference of {verdict["heat_full_scale"] * 100:.0f} percent or more. Labels: region and its RMSE; dashed = named region.</p></div>'
)
    body = (f'<div class="card">{checks_table(verdict)}</div><div class="card">{metrics_table(verdict)}</div>'
            f'<h2>Pictures</h2>{pictures}<h2>Regions</h2>{region_table(verdict)}<h2>Sidecar positions</h2>{positions_section(verdict)}')
    return head + title + body + f"<script>{SCRIPT}</script></main></body></html>"

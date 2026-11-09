"""HTML for tools/dashboard.py: `render(data)` turns the collected dictionary into one self-contained page."""
import html

STYLE = """
:root{--bg:#fafafa;--fg:#1d1d1f;--mute:#666;--card:#fff;--line:#d8d8dc;--ok:#1a7f37;--bad:#c62828;--warn:#9a6700;--acc:#0b5fff;--bar:#9fb7f5}
@media (prefers-color-scheme:dark){:root{--bg:#17181b;--fg:#e6e6e8;--mute:#9a9aa2;--card:#202226;--line:#34363c;--ok:#4cc26a;--bad:#ff6b6b;--warn:#e0b341;--acc:#6ea0ff;--bar:#3a5190}}
*{box-sizing:border-box}body{margin:0;background:var(--bg);color:var(--fg);font:14px/1.45 system-ui,sans-serif}
main{max-width:1300px;margin:0 auto;padding:16px}h1{font-size:22px;margin:0}h2{font-size:17px;margin:28px 0 8px;border-bottom:1px solid var(--line);padding-bottom:4px}
h3{font-size:14px;margin:16px 0 4px}.mute{color:var(--mute)}.ok{color:var(--ok)}.bad{color:var(--bad)}.warn{color:var(--warn)}
nav a{margin-right:12px;color:var(--acc);text-decoration:none}a{color:var(--acc)}
.banner{border:1px solid var(--bad);background:color-mix(in srgb,var(--bad) 12%,transparent);border-radius:8px;padding:8px 12px;margin:12px 0}
.card{background:var(--card);border:1px solid var(--line);border-radius:8px;padding:10px 12px;margin:8px 0;overflow-x:auto}
table{border-collapse:collapse;width:100%}th,td{padding:3px 8px;border-bottom:1px solid var(--line);text-align:left;vertical-align:top}
th{position:sticky;top:0;background:var(--card)}td.n,th.n{text-align:right;font-variant-numeric:tabular-nums}
code{font-family:ui-monospace,monospace;font-size:12.5px}
.pill{display:inline-block;padding:0 8px;border-radius:10px;font-size:12px;border:1px solid currentColor;white-space:nowrap}
.bar{display:inline-block;height:10px;background:var(--bar);border-radius:2px;vertical-align:middle}
.filters{display:flex;flex-wrap:wrap;gap:8px;margin:8px 0}.filters input,.filters select{padding:4px 6px;background:var(--card);color:var(--fg);border:1px solid var(--line);border-radius:6px}
.scroll{max-height:520px;overflow:auto}.small{font-size:12.5px}
"""

SCRIPT = """
const rows=[...document.querySelectorAll('#ledger tbody tr')];
const ctl={q:document.getElementById('f-q'),area:document.getElementById('f-area'),status:document.getElementById('f-status'),tier:document.getElementById('f-tier'),origin:document.getElementById('f-origin')};
function apply(){const q=ctl.q.value.toLowerCase();let n=0;
for(const r of rows){const d=r.dataset;const ok=(!ctl.area.value||d.area===ctl.area.value)&&(!ctl.status.value||d.status===ctl.status.value)&&(!ctl.tier.value||d.tier===ctl.tier.value)&&(!ctl.origin.value||d.origin===ctl.origin.value)&&(!q||r.textContent.toLowerCase().includes(q));
r.style.display=ok?'':'none';if(ok)n++;}
document.getElementById('f-count').textContent=n+' of '+rows.length+' rows';}
Object.values(ctl).forEach(c=>c.addEventListener('input',apply));apply();
"""

STATUS_CLASS = {"verified": "ok", "done": "ok", "pass": "ok", "up to date": "ok", "fail": "bad", "blocked": "bad",
                "implemented": "warn", "in progress": "warn", "specified": "warn", "stale": "warn", "paused": "warn"}


def esc(value):
    return html.escape("" if value is None else str(value))


def pill(text):
    css = STATUS_CLASS.get(str(text).split(":")[0].lower(), "mute")
    return f'<span class="pill {css}">{esc(text)}</span>'


def short(text, limit):
    text = str(text)
    return text if len(text) <= limit else text[:limit - 1] + "..."


def table(headers, rows, numeric=()):
    head = "".join(f'<th class="{"n" if i in numeric else ""}">{esc(h)}</th>' for i, h in enumerate(headers))
    body = "".join("<tr>" + "".join(f'<td class="{"n" if i in numeric else ""}">{cell}</td>' for i, cell in enumerate(row)) + "</tr>"
                   for row in rows)
    return f"<table><thead><tr>{head}</tr></thead><tbody>{body}</tbody></table>"


# ---------------------------------------------------------------- sections

def warnings_section(data):
    if not data["warnings"]:
        return ""
    items = "".join(f"<li>{esc(w)}</li>" for w in data["warnings"])
    return f'<div class="banner"><b class="bad">Warnings</b><ul>{items}</ul></div>'


def ledger_counts_section(ledger):
    order = list(ledger["status_order"])
    extra = sorted({s for counts in ledger["counts"].values() for s in counts} - set(order))
    columns = order + extra
    rows = []
    for area, counts in sorted(ledger["counts"].items()):
        total = sum(counts.values())
        cells = [esc(area)] + [str(counts.get(s, 0)) for s in columns] + [str(total), bar(counts.get("verified", 0), total)]
        rows.append(cells)
    totals = [sum(c.get(s, 0) for c in ledger["counts"].values()) for s in columns]
    grand = sum(totals)
    rows.append(["<b>all</b>"] + [f"<b>{t}</b>" for t in totals] + [f"<b>{grand}</b>", bar(totals[columns.index("verified")] if "verified" in columns else 0, grand)])
    return table(["area"] + columns + ["total", "verified share"], rows, numeric=range(1, len(columns) + 2))


def bar(part, total):
    width = 0 if not total else round(100 * part / total)
    return f'<span class="bar" style="width:{width}px"></span> <span class="mute small">{width}%</span>'


def option_list(values):
    return "".join(f'<option value="{esc(v)}">{esc(v)}</option>' for v in sorted(values))


def ledger_table_section(rows):
    facets = {name: {r.get(name, "") for r in rows} for name in ("area", "status", "tier", "origin")}
    filters = ('<div class="filters"><input id="f-q" type="search" placeholder="search id, behaviour, notes">'
               + "".join(f'<select id="f-{n}"><option value="">{n}: all</option>{option_list(v)}</select>' for n, v in facets.items())
               + '<span id="f-count" class="mute"></span></div>')
    body = "".join(
        f'<tr data-area="{esc(r.get("area"))}" data-status="{esc(r.get("status"))}" data-tier="{esc(r.get("tier"))}" '
        f'data-origin="{esc(r.get("origin"))}"><td><code>{esc(r.get("id"))}</code></td><td>{esc(r.get("behaviour"))}</td>'
        f'<td>{pill(r.get("status", ""))}</td><td>{esc(r.get("tier"))}</td><td>{esc(r.get("harness"))}</td><td>{esc(r.get("origin"))}</td>'
        f'<td class="small mute">{esc(short(r.get("notes", ""), 400))}</td></tr>' for r in rows)
    head = "".join(f"<th>{h}</th>" for h in ("id", "behaviour", "status", "tier", "harness", "origin", "notes"))
    return f'{filters}<div class="card scroll"><table id="ledger"><thead><tr>{head}</tr></thead><tbody>{body}</tbody></table></div>'


def harness_section(data):
    note = "" if data["runner_status_ran"] else '<p class="warn">The runner status call gave nothing (skipped or failed); showing recorded results only.</p>'
    rows = []
    for h in data["harnesses"]:
        if "problem" in h:
            rows.append([esc(h["name"]), "", pill("fail"), esc(h["problem"]), "", "", "", ""])
            continue
        elapsed = "" if h["elapsed_s"] is None else f'{h["elapsed_s"]:.1f} s'
        result = pill(h["result"] + (" (retried)" if h["retried"] else "")) if h["result"] else '<span class="mute">never run</span>'
        rows.append([f'<code>{esc(h["name"])}</code>', esc(h["tier"]), result, pill(h["state"].split(":")[0]) + f' <span class="small mute">{esc(short(h["state"].partition(":")[2], 160))}</span>' if h["state"] else "",
                     esc(h["at"]), esc(elapsed), f'<code>{esc(h["golden"])}</code>', f'<code>{esc(h["key"])}</code> {esc(h["pass_at"])}'])
    return note + '<div class="card">' + table(["harness", "tier", "last result", "cache state now", "last run", "took", "golden", "pass key, time"], rows) + "</div>"


def roadmap_section(data):
    road = data["roadmap"]
    counts = " ".join(f'{pill(s)} {n}' for s, n in sorted(data["roadmap_counts"].items()))
    miles = table(["milestone", "done when (visible proof)", "steps and tools"],
                  [[f"<b>{esc(m['name'])}</b>", esc(m["proof"]), esc(short(m["steps"], 260))] for m in road["milestones"]])
    phases = ""
    for phase in road["phases"]:
        if not phase["steps"]:
            continue
        rows = [[f'<code>{esc(s["id"])}</code>', esc(s["title"]), pill(s["status"]), f'<span class="small mute">{esc(short(s["note"], 220))}</span>']
                for s in phase["steps"]]
        phases += f"<h3>{esc(phase['title'])}</h3>" + table(["step", "title", "status", "note"], rows)
    log = f'<p class="mute">Log: {road["log_entries"]} dated entries, latest {esc(road["last_log_date"])}.</p>'
    return f'<p>Steps: {counts}</p><div class="card">{miles}</div><div class="card">{phases}</div>{log}'


def imgdiff_section(reports):
    if not reports:
        return '<p class="mute">No reports yet. Run <code>python3 tools/imgdiff.py A.png B.png</code>.</p>'
    rows = []
    for r in reports:
        verdict = {True: "pass", False: "fail", None: "report only"}[r["pass"]]
        rmse = "" if r["rmse"] is None else f'{r["rmse"]:.3f}'
        ssim = "" if r["ssim"] is None else f'{r["ssim"]:.4f}'
        rows.append([f'<a href="{esc(r["link"])}">{esc(r["id"])}</a>', pill(verdict), rmse, ssim, esc(", ".join(r["failed"])), esc(r["created"])])
    return '<div class="card">' + table(["report", "verdict", "rmse %", "ssim", "failed checks", "created (UTC)"], rows, numeric=(2, 3)) + "</div>"


def crates_section(crates):
    total_lines = sum(c["lines"] for c in crates)
    biggest = max((c["lines"] for c in crates), default=1) or 1
    rows = []
    for group in dict.fromkeys(c.get("group", "") for c in crates):
        members = [c for c in crates if c.get("group", "") == group]
        rows.append([f"<b>{esc(group)}</b>", f"{len(members)} packages", f'<b>{sum(c["files"] for c in members)}</b>',
                     f'<b>{sum(c["lines"] for c in members):,}</b>', ""])
        rows += [[f'<code>{esc(c["name"])}</code>', esc(c["dir"]), str(c["files"]), f'{c["lines"]:,}',
                  f'<span class="bar" style="width:{round(200 * c["lines"] / biggest)}px"></span>'] for c in members]
    rows.append(["<b>total</b>", f"{len(crates)} packages", f'<b>{sum(c["files"] for c in crates)}</b>', f"<b>{total_lines:,}</b>", ""])
    return '<div class="card">' + table(["package", "folder", "files", "lines", ""], rows, numeric=(2, 3)) + "</div>"


def processes_section(data):
    processes = data["processes"]
    if processes:
        rows = [[str(p["pid"]), esc(p["kind"]), f'{p["age_s"] // 3600}h {p["age_s"] % 3600 // 60:02d}m', esc(p["scratch"]),
                 " ".join(f'<span class="pill bad">{f}</span>' for f in p["flags"]), f'<code class="small">{esc(short(p["args"], 150))}</code>']
                for p in sorted(processes, key=lambda p: -p["age_s"])]
        listing = table(["pid", "kind", "running", "scratch folder", "flags", "command"], rows, numeric=(0,))
    else:
        listing = '<p class="mute">No game, display or tool processes of the project are running.</p>'
    lock_rows = [[f'<code>{esc(l["path"])}</code>', esc(l["text"] or "(empty)"),
                  "" if l["text_pid_alive"] is None else pill("alive" if l["text_pid_alive"] else "DEAD"),
                  esc(", ".join(map(str, l["holders"])) or "none"), f'<span class="bad">{esc(l["warning"])}</span>'] for l in data["locks"]]
    locks = table(["lock file", "content", "named pid", "held by (flock)", "warning"], lock_rows) if lock_rows else '<p class="mute">No lock files.</p>'
    return f'<div class="card">{listing}</div><h3>Lock files</h3><div class="card">{locks}</div>'


def render(data):
    sections = [
        ("ledger", "Ledger", ledger_counts_section(data["ledger"]) + f'<h3>Rows</h3>' + ledger_table_section(data["ledger"]["rows"])),
        ("harnesses", "Parity harnesses", harness_section(data)),
        ("roadmap", "Roadmap", roadmap_section(data)),
        ("imgdiff", "Recent image diffs", imgdiff_section(data["imgdiff"])),
        ("crates", "Crates", crates_section(data["crates"])),
        ("processes", "Processes and locks", processes_section(data)),
    ]
    nav = "".join(f'<a href="#{i}">{t}</a>' for i, t, _ in sections)
    body = "".join(f'<section id="{i}"><h2>{t}</h2>{content}</section>' for i, t, content in sections)
    return (f'<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">'
            f'<title>pzr dashboard</title><style>{STYLE}</style></head><body><main><h1>pzr dashboard</h1>'
            f'<p class="mute">Generated {esc(data["generated"])} from the working tree. Private; contains no game material.</p>'
            f'{warnings_section(data)}<nav>{nav}</nav>{body}<script>{SCRIPT}</script></main></body></html>')

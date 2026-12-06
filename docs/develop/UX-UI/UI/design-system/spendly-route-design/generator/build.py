import os, json, re, shutil, datetime
from html.parser import HTMLParser
from lib import *
import pages1 as p1, pages2 as p2

OUT = '/home/claude/ds-build/canvas/out'
shutil.rmtree(OUT, ignore_errors=True)
os.makedirs(OUT + '/project')

groups = [
 ('Palette and tokens', [p1.board_palette]),
 ('Auth and system states', [lambda: p1.board_login(), p1.board_register, lambda: p1.board_status('offline'), lambda: p1.board_status('403'), lambda: p1.board_status('404'), lambda: p1.board_login(dark=True)]),
 ('Dashboard and insights', [lambda: p1.board_dashboard(), lambda: p1.board_dashboard(True), p1.board_insights]),
 ('Transactions and capture', [lambda: p1.board_transactions(), lambda: p1.board_transactions(True), p1.board_tx_new, p1.board_tx_detail, p1.board_capture]),
 ('Investments', [p2.board_inv, p2.board_inv_new, p2.board_inv_detail]),
 ('Data: imports, integrations and reconciliation', [p2.board_imports, p2.board_import_detail, p2.board_integrations, p2.board_integration_detail, p2.board_recon, p2.board_exports]),
 ('Plan', [p2.board_recurring, p2.board_budgets, p2.board_goals, p2.board_comparison]),
 ('Settings and admin', [p2.board_settings, p2.board_security, p2.board_admin, p2.board_admin_users, p2.board_catalogs, p2.board_catalog_kind]),
 ('Mobile', [lambda: p1.board_login(mob=True), lambda: p1.board_dashboard_mobile(), lambda: p1.board_dashboard_mobile(True), p1.board_transactions_mobile, p1.board_tx_new_mobile, p1.board_capture_mobile, p2.board_inv_mobile]),
]

boards, order, notes = {}, [], {}
y = 0
for gi, (gname, fns) in enumerate(groups):
    items = []
    for fn in fns:
        use(LIGHT)
        items.append(fn())
    mobile_row = items[0][2] < 500
    per = 6 if mobile_row else 3
    # title
    rowx_w = 0
    start_y = y + 300
    cur_y = start_y
    for r in range(0, len(items), per):
        chunk = items[r:r + per]
        x = 0
        rh = 0
        for stem, title, w, h, html in chunk:
            if stem == 'Main':
                h = 1640
            fn = f"{stem}.dc.html"
            if fn == 'Main.dc.html':
                pass
            fh = wrap_file(title, html, w, h)
            open(f"{OUT}/project/{fn}", 'w').write(fh)
            boards[fn] = {"x": x, "y": cur_y, "w": w, "h": h, "title": title}
            order.append(fn)
            x += w + 80
            rh = max(rh, h)
        rowx_w = max(rowx_w, x - 80)
        cur_y += rh + 120
    notes[f"g{gi}"] = {"x": 0, "y": start_y - 260, "text": gname, "kind": "title1", "maxW": max(rowx_w, 1200)}
    y = cur_y + 40

# order: Main first
order = ['Main.dc.html'] + [o for o in order if o != 'Main.dc.html']
now = datetime.datetime.utcnow().strftime('%Y-%m-%dT%H:%M:%SZ')
canvas = {"v": 3, "createdOnFiles": {"v": 1, "at": now}, "title": "Spendly: all route designs", "launch": {"view": "canvas"}, "pages": [], "boards": boards, "order": order, "notes": notes, "designSystems": []}
open(OUT + '/project/canvas.json', 'w').write(json.dumps(canvas, ensure_ascii=False, indent=1))

# sanity: balanced tags
VOID = {'meta', 'link', 'br', 'img', 'input', 'hr', 'path', 'rect', 'circle', 'polyline', 'line', 'g_'}
class P(HTMLParser):
    def __init__(s): super().__init__(); s.st = []; s.err = []
    def handle_starttag(s, t, a):
        if t not in VOID: s.st.append(t)
    def handle_startendtag(s, t, a): pass
    def handle_endtag(s, t):
        if t in VOID: return
        if s.st and s.st[-1] == t: s.st.pop()
        else: s.err.append((t, s.st[-3:]))
bad = 0
for fn in order:
    src = open(f"{OUT}/project/{fn}").read()
    p = P(); p.feed(src)
    if p.err or p.st:
        bad += 1; print('UNBALANCED', fn, p.err[:3], p.st[:5])
    sz = len(src)
    print(f"{fn:42s} {sz:7d} chars  {boards[fn]['w']}x{boards[fn]['h']}")
print('boards', len(order), 'bad', bad)

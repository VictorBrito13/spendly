import sys, json, os
sys.path.insert(0, '/home/claude/ds-build')
import ramps as _ramps

RAMPS = _ramps.build()

LIGHT = dict(
 bg='#f3f7fc', fg='#030d1e', card='#ffffff', primary='#2b5dd7', primaryFg='#ffffff',
 secondary='#ecf0f7', secondaryFg='#1d2c41', muted='#ecf0f7', mutedFg='#4d5c72',
 accent='#f0f5ff', accentFg='#15378b', destructive='#be222a', destructiveFg='#ffffff',
 border='#dde3ec', input='#7d899a', ring='#4b7ef4',
 success='#0aac23', successSub='#e8f9e7', successTx='#006c10',
 warning='#fbb315', warningSub='#fff2dd', warningTx='#775403',
 info='#2b5dd7', infoSub='#e2ecff', infoTx='#1d47b1',
 destSub='#fef0ee', destTx='#b71824',
 fab='#f1ad04', fabFg='#030d1e',
 mIn='#006c10', mOut='#030d1e', mTr='#4d5c72', mDef='#b71824',
 sidebar='#ffffff', sidebarFg='#1d2c41', sidebarAcc='#f0f5ff', sidebarAccFg='#15378b', sidebarBorder='#dde3ec',
 ch=['#257de0','#f47230','#00b894','#f2a600','#ee7fac','#008a17','#6a4ce2','#ec4647'],
 grid='#dde3ec', axis='#c7d0dd',
 seq=['#cce3fd','#9dc8f7','#6aabf1','#338ced','#2370cd','#1757ac','#0e3d7e'],
 stGood='#0aac23', stWarn='#fbb315', stSer='#f18a59', stCrit='#dc3c3d',
 dark=False,
)
DARK = dict(
 bg='#030d1e', fg='#f3f7fc', card='#0d1a2d', primary='#76a2fe', primaryFg='#030d1e',
 secondary='#1d2c41', secondaryFg='#ecf0f7', muted='#1d2c41', mutedFg='#c7d0dd',
 accent='#1d2c41', accentFg='#f3f7fc', destructive='#f75d59', destructiveFg='#030d1e',
 border='#1d2c41', input='#68758a', ring='#76a2fe',
 success='#0aac23', successSub='#163017', successTx='#53c556',
 warning='#fbb315', warningSub='#3c2a07', warningTx='#fbb315',
 info='#76a2fe', infoSub='#0a1a40', infoTx='#a7c4fe',
 destSub='#421c19', destTx='#ff8a83',
 fab='#ffbe3f', fabFg='#030d1e',
 mIn='#53c556', mOut='#f3f7fc', mTr='#c7d0dd', mDef='#ff8a83',
 sidebar='#030d1e', sidebarFg='#ecf0f7', sidebarAcc='#1d2c41', sidebarAccFg='#f3f7fc', sidebarBorder='#1d2c41',
 ch=['#338ced','#e76624','#00a888','#d28e05','#e24d8b','#0aac23','#9887ef','#eb6263'],
 grid='#1d2c41', axis='#2f3f56',
 seq=['#0e3d7e','#1757ac','#2370cd','#338ced','#6aabf1','#9dc8f7','#cce3fd'],
 stGood='#0aac23', stWarn='#fbb315', stSer='#f18a59', stCrit='#dc3c3d',
 dark=True,
)
K = dict(LIGHT)

def use(theme):
    K.clear(); K.update(theme)

FONT = "'IBM Plex Sans','Inter',system-ui,sans-serif"
NUM = "font-variant-numeric:tabular-nums;font-feature-settings:'tnum' 1;"

ICONS = {
 'dashboard': "<rect width='7' height='9' x='3' y='3' rx='1'/><rect width='7' height='5' x='14' y='3' rx='1'/><rect width='7' height='9' x='14' y='12' rx='1'/><rect width='7' height='5' x='3' y='16' rx='1'/>",
 'receipt': "<path d='M4 2v20l2-1 2 1 2-1 2 1 2-1 2 1 2-1 2 1V2l-2 1-2-1-2 1-2-1-2 1-2-1-2 1Z'/><path d='M16 8h-6a2 2 0 1 0 0 4h4a2 2 0 1 1 0 4H8'/><path d='M12 17.5v-11'/>",
 'trending': "<polyline points='22 7 13.5 15.5 8.5 10.5 2 17'/><polyline points='16 7 22 7 22 13'/>",
 'chart': "<path d='M3 3v18h18'/><path d='M18 17V9'/><path d='M13 17V5'/><path d='M8 17v-3'/>",
 'upload': "<path d='M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4'/><polyline points='17 8 12 3 7 8'/><line x1='12' x2='12' y1='3' y2='15'/>",
 'download': "<path d='M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4'/><polyline points='7 10 12 15 17 10'/><line x1='12' x2='12' y1='15' y2='3'/>",
 'plug': "<path d='M12 22v-5'/><path d='M9 8V2'/><path d='M15 8V2'/><path d='M18 8v5a4 4 0 0 1-4 4h-4a4 4 0 0 1-4-4V8Z'/>",
 'swap': "<path d='m16 3 4 4-4 4'/><path d='M20 7H4'/><path d='m8 21-4-4 4-4'/><path d='M4 17h16'/>",
 'repeat': "<path d='m17 2 4 4-4 4'/><path d='M3 11v-1a4 4 0 0 1 4-4h14'/><path d='m7 22-4-4 4-4'/><path d='M21 13v1a4 4 0 0 1-4 4H3'/>",
 'wallet': "<path d='M19 7V4a1 1 0 0 0-1-1H5a2 2 0 0 0 0 4h15a1 1 0 0 1 1 1v4h-3a2 2 0 0 0 0 4h3a1 1 0 0 0 1-1v-2a1 1 0 0 0-1-1'/><path d='M3 5v14a2 2 0 0 0 2 2h15a1 1 0 0 0 1-1v-4'/>",
 'target': "<circle cx='12' cy='12' r='10'/><circle cx='12' cy='12' r='6'/><circle cx='12' cy='12' r='2'/>",
 'sliders': "<path d='M4 21v-7M4 10V3M12 21v-9M12 8V3M20 21v-5M20 12V3M2 14h4M10 8h4M18 16h4'/>",
 'shield': "<path d='M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z'/>",
 'users': "<path d='M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2'/><circle cx='9' cy='7' r='4'/><path d='M22 21v-2a4 4 0 0 0-3-3.87'/><path d='M16 3.13a4 4 0 0 1 0 7.75'/>",
 'plus': "<path d='M5 12h14M12 5v14'/>",
 'search': "<circle cx='11' cy='11' r='8'/><path d='m21 21-4.3-4.3'/>",
 'chevL': "<path d='m15 18-6-6 6-6'/>", 'chevR': "<path d='m9 18 6-6-6-6'/>", 'chevD': "<path d='m6 9 6 6 6-6'/>",
 'check': "<path d='M20 6 9 17l-5-5'/>",
 'alert': "<path d='m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3'/><path d='M12 9v4'/><path d='M12 17h.01'/>",
 'x': "<path d='M18 6 6 18M6 6l12 12'/>",
 'wifioff': "<path d='M12 20h.01'/><path d='M8.5 16.429a5 5 0 0 1 7 0'/><path d='M5 12.859a10 10 0 0 1 5.17-2.69'/><path d='M19 12.859a10 10 0 0 0-2.007-1.523'/><path d='M2 8.82a15 15 0 0 1 4.177-2.643'/><path d='M22 8.82a15 15 0 0 0-11.288-3.764'/><path d='m2 2 20 20'/>",
 'lock': "<rect width='18' height='11' x='3' y='11' rx='2'/><path d='M7 11V7a5 5 0 0 1 10 0v4'/>",
 'camera': "<path d='M14.5 4h-5L7 7H4a2 2 0 0 0-2 2v9a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2V9a2 2 0 0 0-2-2h-3l-2.5-3z'/><circle cx='12' cy='13' r='3'/>",
 'menu': "<path d='M4 6h16M4 12h16M4 18h16'/>",
 'dots': "<circle cx='5' cy='12' r='1.5'/><circle cx='12' cy='12' r='1.5'/><circle cx='19' cy='12' r='1.5'/>",
 'user': "<path d='M19 21v-2a4 4 0 0 0-4-4H9a4 4 0 0 0-4 4v2'/><circle cx='12' cy='7' r='4'/>",
 'moon': "<path d='M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z'/>",
 'up': "<path d='M12 19V5M5 12l7-7 7 7'/>", 'down': "<path d='M12 5v14M19 12l-7 7-7-7'/>",
 'refresh': "<path d='M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8'/><path d='M21 3v5h-5'/><path d='M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16'/><path d='M8 16H3v5'/>",
 'file': "<path d='M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z'/><path d='M14 2v4a2 2 0 0 0 2 2h4'/>",
 'clock': "<circle cx='12' cy='12' r='10'/><polyline points='12 6 12 12 16 14'/>",
 'trash': "<path d='M3 6h18'/><path d='M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6'/><path d='M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2'/>",
 'pencil': "<path d='M17 3a2.85 2.83 0 1 1 4 4L7.5 20.5 2 22l1.5-5.5Z'/>",
 'ok': "<circle cx='12' cy='12' r='10'/><path d='m9 12 2 2 4-4'/>",
 'info': "<circle cx='12' cy='12' r='10'/><path d='M12 16v-4'/><path d='M12 8h.01'/>",
 'layers': "<path d='m12 2 10 5-10 5L2 7Z'/><path d='m2 17 10 5 10-5'/><path d='m2 12 10 5 10-5'/>",
 'cal': "<rect width='18' height='18' x='3' y='4' rx='2'/><path d='M16 2v4M8 2v4M3 10h18'/>",
 'home': "<path d='M15 21v-8a1 1 0 0 0-1-1h-4a1 1 0 0 0-1 1v8'/><path d='M3 10a2 2 0 0 1 .709-1.528l7-5.999a2 2 0 0 1 2.582 0l7 5.999A2 2 0 0 1 21 10v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z'/>",
 'eye': "<path d='M2.062 12.348a1 1 0 0 1 0-.696 10.75 10.75 0 0 1 19.876 0 1 1 0 0 1 0 .696 10.75 10.75 0 0 1-19.876 0'/><circle cx='12' cy='12' r='3'/>",
 'image': "<rect width='18' height='18' x='3' y='3' rx='2'/><circle cx='9' cy='9' r='2'/><path d='m21 15-3.086-3.086a2 2 0 0 0-2.828 0L6 21'/>",
 'external': "<path d='M15 3h6v6'/><path d='M10 14 21 3'/><path d='M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6'/>",
}

def ic(name, size=18, color='currentColor', sw=2):
    return (f"<svg aria-hidden='true' width='{size}' height='{size}' viewBox='0 0 24 24' fill='none' stroke='{color}' "
            f"stroke-width='{sw}' stroke-linecap='round' stroke-linejoin='round' style='flex:none'>{ICONS[name]}</svg>")

def d(style, *ch, tag='div', attrs=''):
    return f"<{tag} style=\"{style}\" {attrs}>" + ''.join(ch) + f"</{tag}>"

def txt(s, size=14, w=400, color=None, extra='', tag='span'):
    color = color or K['fg']
    return f"<{tag} style=\"font-size:{size}px;font-weight:{w};color:{color};line-height:1.4;{extra}\">{s}</{tag}>"

def muted(s, size=13, extra=''):
    return txt(s, size, 400, K['mutedFg'], extra)

def h1(s, size=26):
    return f"<h1 style=\"margin:0;font-size:{size}px;font-weight:600;letter-spacing:-0.01em;color:{K['fg']};line-height:1.2\">{s}</h1>"

def h2(s, size=16):
    return f"<h2 style=\"margin:0;font-size:{size}px;font-weight:600;color:{K['fg']};line-height:1.3\">{s}</h2>"

def money(v, kind='out', size=14, w=500, plus=True, extra=''):
    col = {'in': K['mIn'], 'out': K['mOut'], 'tr': K['mTr'], 'def': K['mDef']}[kind]
    s = f"{abs(v):,.2f}"
    if kind == 'in' and plus: sign = '+'
    elif kind in ('out', 'def'): sign = '−'
    else: sign = ''
    return f"<span style=\"font-size:{size}px;font-weight:{w};color:{col};{NUM}white-space:nowrap;{extra}\">{sign}${s}</span>"

TONES = lambda: {
 'neutral': (K['secondary'], K['secondaryFg']),
 'success': (K['successSub'], K['successTx']),
 'warning': (K['warningSub'], K['warningTx']),
 'info': (K['infoSub'], K['infoTx']),
 'danger': (K['destSub'], K['destTx']),
}

def badge(s, tone='neutral', icon=None, dot=None):
    bg, fg = TONES()[tone]
    pre = ''
    if icon: pre = ic(icon, 12, fg, 2.2)
    if dot: pre = f"<span style='width:8px;height:8px;border-radius:50%;background:{dot};flex:none'></span>"
    return d(f"display:inline-flex;align-items:center;gap:6px;padding:2px 9px;border-radius:999px;background:{bg};color:{fg};font-size:12px;font-weight:500;line-height:18px;white-space:nowrap", pre, s)

def btn(s, variant='primary', icon=None, size='md', full=False, trailing=None):
    pad = {'sm': '0 12px', 'md': '0 16px', 'lg': '0 20px'}[size]
    hh = {'sm': 32, 'md': 40, 'lg': 48}[size]
    fs = 14 if size != 'lg' else 15
    base = f"display:inline-flex;align-items:center;justify-content:center;gap:8px;height:{hh}px;padding:{pad};border-radius:8px;font-size:{fs}px;font-weight:500;white-space:nowrap;font-family:inherit;box-sizing:border-box;"
    if full: base += 'width:100%;'
    v = {
     'primary': f"background:{K['primary']};color:{K['primaryFg']};border:1px solid {K['primary']};",
     'outline': f"background:{K['card']};color:{K['fg']};border:1px solid {K['input']};",
     'ghost': f"background:transparent;color:{K['fg']};border:1px solid transparent;",
     'danger': f"background:{K['destructive']};color:{K['destructiveFg']};border:1px solid {K['destructive']};",
     'dangerOutline': f"background:{K['card']};color:{K['destTx']};border:1px solid {K['destructive']};",
    }[variant]
    return f"<button style=\"{base}{v}\">" + (ic(icon, 16) if icon else '') + s + (ic(trailing, 16) if trailing else '') + "</button>"

def field(label, value='', placeholder='', icon=None, w='100%', error=None, hint=None, big=False, select=False, suffix=None, disabled=False, id=None):
    shown = value if value else f"<span style='color:{K['mutedFg']}'>{placeholder}</span>"
    bc = K['destructive'] if error else K['input']
    h = 52 if big else 40
    fs = 24 if big else 14
    fw = 600 if big else 400
    inner = d(f"display:flex;align-items:center;gap:8px;height:{h}px;padding:0 12px;border:1px solid {bc};border-radius:8px;background:{K['card']};box-sizing:border-box;font-size:{fs}px;font-weight:{fw};color:{K['fg']};{NUM}",
              (ic(icon, 16, K['mutedFg']) if icon else ''),
              d('flex:1;min-width:0;white-space:nowrap;overflow:hidden;text-overflow:ellipsis', shown),
              (muted(suffix) if suffix else ''),
              (ic('chevD', 16, K['mutedFg']) if select else ''))
    foot = ''
    if error: foot = d(f"display:flex;gap:6px;align-items:center;font-size:12px;color:{K['destTx']}", ic('alert', 14, K['destTx']), error)
    elif hint: foot = d(f"font-size:12px;color:{K['mutedFg']}", hint)
    lab = f"<label style=\"font-size:13px;font-weight:500;color:{K['fg']}\">{label}</label>" if label else ''
    return d(f"display:flex;flex-direction:column;gap:6px;width:{w};min-width:0", lab, inner, foot)

def segmented(opts, active=0, w='100%'):
    cells = ''
    for i, o in enumerate(opts):
        on = i == active
        cells += d(f"flex:1;text-align:center;padding:8px 12px;border-radius:6px;font-size:14px;font-weight:500;"
                   + (f"background:{K['card']};color:{K['fg']};border:1px solid {K['border']}" if on else f"color:{K['mutedFg']};border:1px solid transparent"), o)
    return d(f"display:flex;gap:2px;padding:3px;border-radius:9px;background:{K['secondary']};width:{w};box-sizing:border-box", cells)

def switch(on=True):
    bg = K['primary'] if on else K['input']
    pos = 'right:3px' if on else 'left:3px'
    return d(f"position:relative;width:40px;height:24px;border-radius:999px;background:{bg};flex:none", d(f"position:absolute;top:3px;{pos};width:18px;height:18px;border-radius:50%;background:{K['primaryFg'] if on else '#ffffff'}"))

def card(*ch, pad=20, style='', title=None, action=None, gap=14):
    head = ''
    if title:
        head = d('display:flex;align-items:center;justify-content:space-between;gap:12px', h2(title), action or '')
    return d(f"background:{K['card']};border:1px solid {K['border']};border-radius:12px;padding:{pad}px;display:flex;flex-direction:column;gap:{gap}px;box-sizing:border-box;min-width:0;{style}", head, *ch)

def tbl(cols, rows, widths=None, align=None, pad='11px 14px'):
    n = len(cols)
    widths = widths or ['1fr'] * n
    align = align or ['left'] * n
    tpl = ' '.join(widths)
    def cellrow(cells, head=False):
        out = ''
        for i, c in enumerate(cells):
            jc = {'left': 'flex-start', 'right': 'flex-end', 'center': 'center'}[align[i]]
            out += d(f"display:flex;align-items:center;justify-content:{jc};min-width:0;font-size:{12.5 if head else 14}px;font-weight:{500 if head else 400};color:{K['mutedFg'] if head else K['fg']}", c)
        return d(f"display:grid;grid-template-columns:{tpl};gap:12px;padding:{pad};border-bottom:1px solid {K['border']};align-items:center", out)
    body = cellrow(cols, True) + ''.join(cellrow(r) for r in rows)
    return d(f"border:1px solid {K['border']};border-radius:12px;background:{K['card']};overflow:hidden;border-bottom-width:0;box-sizing:border-box", body)

def logo(size=28):
    s = size
    return (f"<svg aria-hidden='true' width='{s}' height='{s}' viewBox='0 0 32 32' style='flex:none'>"
            f"<rect width='32' height='32' rx='8' fill='{K['primary']}'/>"
            f"<g stroke='{K['primaryFg']}' stroke-width='2.6' stroke-linecap='round'><path d='M9 8v16M14 8v16M19 8v16M24 8v16' opacity='.0'/>"
            f"<path d='M8.5 9v14M13.5 9v14M18.5 9v14M23.5 9v14'/><path d='M5.5 21 26.5 11' stroke-width='2.4'/></g></svg>")

def wordmark(size=18):
    return d('display:flex;align-items:center;gap:10px', logo(28), txt('Spendly', size, 600, K['fg'], 'letter-spacing:-0.01em'))

def avatar(init='MR', size=32):
    return d(f"width:{size}px;height:{size}px;border-radius:50%;background:{K['accent']};color:{K['accentFg']};display:flex;align-items:center;justify-content:center;font-size:{size*0.38:.0f}px;font-weight:600;flex:none", init)

def month_sel(label='Dec 2026'):
    return d(f"display:flex;align-items:center;gap:4px;height:36px;padding:0 6px;border:1px solid {K['border']};border-radius:8px;background:{K['card']}",
             d('width:24px;height:24px;display:flex;align-items:center;justify-content:center', ic('chevL', 16, K['mutedFg'])),
             txt(label, 14, 500, K['fg'], 'min-width:64px;text-align:center'),
             d('width:24px;height:24px;display:flex;align-items:center;justify-content:center', ic('chevR', 16, K['mutedFg'])))

def trend(pct, up=True, bad=False, neutral=False):
    col = K['mDef'] if (not up) else K['mIn']
    if neutral: col = K['fg']
    return d(f"display:inline-flex;align-items:center;gap:3px;color:{col};font-size:13px;font-weight:500;{NUM}", ic('up' if up else 'down', 14, col, 2.4), f"{pct}%")

def kpi(label, value_html, delta=None, hero=False, pad=18):
    big = 34 if hero else 24
    return card(muted(label, 13),
                d('display:flex;align-items:baseline;gap:10px;flex-wrap:wrap', value_html, delta or ''),
                pad=pad, gap=8, style=('grid-column:span 2;' if hero else ''))

def page_header(title, sub=None, actions=''):
    return d('display:flex;align-items:flex-end;justify-content:space-between;gap:16px;flex-wrap:wrap',
             d('display:flex;flex-direction:column;gap:4px', h1(title), muted(sub, 14) if sub else ''),
             d('display:flex;gap:10px;align-items:center', actions))

def empty(title, body, action='', icon='file'):
    return d('display:flex;flex-direction:column;align-items:center;gap:10px;padding:28px 16px;text-align:center',
             d(f"width:44px;height:44px;border-radius:12px;background:{K['secondary']};display:flex;align-items:center;justify-content:center", ic(icon, 22, K['mutedFg'])),
             txt(title, 15, 600), muted(body, 13, 'max-width:320px'), action)

def dropzone(title, sub, h=150, icon='upload'):
    return d(f"display:flex;flex-direction:column;align-items:center;justify-content:center;gap:8px;height:{h}px;border:1.5px dashed {K['input']};border-radius:12px;background:{K['card']};text-align:center;padding:12px;box-sizing:border-box",
             ic(icon, 26, K['primary']), txt(title, 15, 600), muted(sub, 13))

# --- charts -----------------------------------------------------------------
def bars_pairs(months, a, b, h=200, la='Income', lb='Expenses'):
    mx = max(max(a), max(b)) * 1.1
    lines = ''
    for i in range(4):
        y = i / 3
        lines += d(f"position:absolute;left:0;right:0;bottom:{y*100:.1f}%;border-top:1px solid {K['grid']}")
    cols = ''
    for m, x, y in zip(months, a, b):
        cols += d('flex:1;display:flex;flex-direction:column;align-items:center;gap:8px;height:100%;justify-content:flex-end',
                  d(f"display:flex;align-items:flex-end;gap:4px;height:{h}px",
                    d(f"width:18px;height:{x/mx*h:.0f}px;background:{K['ch'][0]};border-radius:4px 4px 0 0"),
                    d(f"width:18px;height:{y/mx*h:.0f}px;background:{K['ch'][1]};border-radius:4px 4px 0 0")),
                  muted(m, 12))
    plot = d(f"position:relative;height:{h+28}px;display:flex;align-items:flex-end;gap:6px", d(f"position:absolute;left:0;right:0;top:0;height:{h}px", lines), cols)
    legend = d('display:flex;gap:16px;align-items:center',
               d('display:flex;gap:6px;align-items:center', d(f"width:10px;height:10px;border-radius:3px;background:{K['ch'][0]}"), muted(la)),
               d('display:flex;gap:6px;align-items:center', d(f"width:10px;height:10px;border-radius:3px;background:{K['ch'][1]}"), muted(lb)))
    return d('display:flex;flex-direction:column;gap:12px', legend, plot)

def line_chart(vals, w=520, h=160, color=None, fill=True, area_label=None, extra_line=None, dash=None):
    color = color or K['ch'][0]
    mn, mx = min(vals + (extra_line or [])) * 0.95, max(vals + (extra_line or [])) * 1.04
    def pts(v):
        return [(i / (len(v) - 1) * w, h - (x - mn) / (mx - mn) * h) for i, x in enumerate(v)]
    p = pts(vals)
    path = 'M' + ' L'.join(f"{x:.1f},{y:.1f}" for x, y in p)
    area = path + f" L{w},{h} L0,{h} Z"
    grid = ''.join(f"<line x1='0' x2='{w}' y1='{h*i/3:.1f}' y2='{h*i/3:.1f}' stroke='{K['grid']}' stroke-width='1'/>" for i in range(4))
    ex = ''
    if extra_line:
        q = pts(extra_line)
        ex = f"<path d='M{' L'.join(f'{x:.1f},{y:.1f}' for x, y in q)}' fill='none' stroke='{K['ch'][2]}' stroke-width='2' stroke-dasharray='6 5' stroke-linecap='round'/>"
    lastx, lasty = p[-1]
    svg = (f"<svg role='img' aria-label='Line chart' width='100%' height='{h}' viewBox='0 0 {w} {h}' preserveAspectRatio='none' style='display:block;overflow:visible'>"
           f"{grid}"
           + (f"<path d='{area}' fill='{color}' opacity='.10'/>" if fill else '')
           + f"<path d='{path}' fill='none' stroke='{color}' stroke-width='2' stroke-linejoin='round' stroke-linecap='round' vector-effect='non-scaling-stroke'/>"
           + ex + "</svg>")
    return svg

def stacked(parts, h=14):
    tot = sum(v for _, v, _ in parts)
    segs = ''.join(d(f"width:{v/tot*100:.2f}%;height:{h}px;background:{c};margin-right:2px;border-radius:3px") for _, v, c in parts)
    return d(f"display:flex;width:100%;overflow:hidden", segs)

def progress(pct, color=None, h=8):
    color = color or K['primary']
    return d(f"height:{h}px;border-radius:999px;background:{K['secondary']};overflow:hidden", d(f"width:{min(pct,100)}%;height:100%;background:{color};border-radius:999px"))

def hbar_list(rows, maxv=None, color_i=None):
    mx = maxv or max(v for _, v, _ in rows)
    out = ''
    for i, (name, v, col) in enumerate(rows):
        out += d('display:grid;grid-template-columns:120px 1fr 88px;gap:12px;align-items:center',
                 txt(name, 14), d(f"height:12px;border-radius:0 4px 4px 0;background:{col};width:{v/mx*100:.1f}%"), money(v, 'out', 14, plus=False, extra='text-align:right'))
    return d('display:flex;flex-direction:column;gap:12px', out)

def status(kind, label):
    col = {'good': K['stGood'], 'warn': K['stWarn'], 'ser': K['stSer'], 'crit': K['stCrit']}[kind]
    icn = {'good': 'ok', 'warn': 'alert', 'ser': 'alert', 'crit': 'x'}[kind]
    return d(f"display:inline-flex;align-items:center;gap:6px;font-size:13px;font-weight:500;color:{K['fg']}", ic(icn, 16, col, 2.4), label)

CAT = lambda: {'Necessary': K['ch'][0], 'Want': K['ch'][1], 'Savings': K['ch'][2], 'Investment': K['ch'][6]}
def catbadge(name):
    c = CAT().get(name)
    if not c: return muted('—')
    return d(f"display:inline-flex;align-items:center;gap:8px;font-size:13.5px;color:{K['fg']}", f"<span style='width:10px;height:10px;border-radius:3px;background:{c};flex:none'></span>", name)

def srcbadge(name):
    return badge(name, 'neutral')

def tx_row_mobile(note, sub, amt_html, cat=None):
    return d(f"display:flex;align-items:center;justify-content:space-between;gap:12px;padding:12px 0;border-bottom:1px solid {K['border']}",
             d('display:flex;flex-direction:column;gap:2px;min-width:0', txt(note, 15, 500), muted(sub, 12.5)), amt_html)

# --- shells -----------------------------------------------------------------
NAV = [
 ('Main', [('Dashboard', 'dashboard'), ('Transactions', 'receipt'), ('Investments', 'trending'), ('Insights', 'chart')]),
 ('Plan', [('Budgets', 'wallet'), ('Goals', 'target'), ('Recurring', 'repeat'), ('Comparison', 'swap')]),
 ('Data', [('Capture', 'camera'), ('Imports', 'upload'), ('Integrations', 'plug'), ('Reconciliation', 'layers'), ('Export', 'download')]),
]

def sidebar(active, admin=False):
    groups = ''
    for g, items in NAV:
        its = ''
        for name, icn in items:
            on = name == active
            bg = K['sidebarAcc'] if on else 'transparent'
            fg = K['sidebarAccFg'] if on else K['sidebarFg']
            its += d(f"display:flex;align-items:center;gap:10px;height:34px;padding:0 10px;border-radius:8px;background:{bg};color:{fg};font-size:14px;font-weight:{500 if on else 400}", ic(icn, 17, fg), name)
        groups += d('display:flex;flex-direction:column;gap:2px', d(f"padding:6px 10px 4px;font-size:12px;color:{K['mutedFg']};font-weight:500", g), its)
    bottom = ''
    for name, icn in [('Settings', 'sliders')] + ([('Admin', 'shield')] if admin else []):
        on = name == active
        bg = K['sidebarAcc'] if on else 'transparent'
        fg = K['sidebarAccFg'] if on else K['sidebarFg']
        bottom += d(f"display:flex;align-items:center;gap:10px;height:34px;padding:0 10px;border-radius:8px;background:{bg};color:{fg};font-size:14px;font-weight:{500 if on else 400}", ic(icn, 17, fg), name)
    return d(f"width:256px;flex:none;background:{K['sidebar']};border-right:1px solid {K['sidebarBorder']};padding:16px 12px;display:flex;flex-direction:column;gap:6px;box-sizing:border-box",
             d('padding:4px 10px 12px', wordmark()), groups, d('flex:1'),
             d(f"border-top:1px solid {K['sidebarBorder']};padding-top:8px;display:flex;flex-direction:column;gap:2px", bottom))

def topbar(crumb):
    return d(f"height:56px;flex:none;border-bottom:1px solid {K['border']};background:{K['card']};display:flex;align-items:center;justify-content:space-between;padding:0 32px;box-sizing:border-box",
             muted(crumb, 14),
             d('display:flex;align-items:center;gap:12px', month_sel(),
               d(f"width:36px;height:36px;border:1px solid {K['border']};border-radius:8px;display:flex;align-items:center;justify-content:center", ic('moon', 17, K['mutedFg'])),
               avatar()))

def desktop(active, crumb, body, w=1280, h=860, admin=False, pad='28px 32px', gap=22):
    main = d('flex:1;min-width:0;display:flex;flex-direction:column', topbar(crumb),
             d(f"flex:1;padding:{pad};display:flex;flex-direction:column;gap:{gap};min-height:0;overflow:hidden", body))
    return d(f"width:{w}px;height:{h}px;display:flex;background:{K['bg']};color:{K['fg']};font-family:{FONT};overflow:hidden", sidebar(active, admin), main)

def mobile(active_tab, title, body, h=844, fab=True, pad='16px 16px 150px', back=False, bottom=True):
    left = d('display:flex;align-items:center;gap:8px', ic('chevL', 20, K['fg']) if back else logo(26), txt(title, 17, 600))
    top = d(f"height:56px;flex:none;display:flex;align-items:center;justify-content:space-between;padding:0 16px;background:{K['card']};border-bottom:1px solid {K['border']};box-sizing:border-box",
            left, d('display:flex;gap:8px;align-items:center', avatar('MR', 30)))
    tabs = ''
    for name, icn in [('Dashboard', 'dashboard'), ('Movs', 'receipt'), ('Investment', 'trending'), ('Insights', 'chart'), ('More', 'menu')]:
        on = name == active_tab
        col = K['primary'] if on else K['mutedFg']
        tabs += d(f"flex:1;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:3px;color:{col};font-size:11.5px;font-weight:{600 if on else 500}", ic(icn, 22, col, 2.2 if on else 1.9), name)
    tabbar = d(f"position:absolute;left:0;right:0;bottom:0;height:68px;background:{K['card']};border-top:1px solid {K['border']};display:flex;padding-bottom:4px;box-sizing:border-box", tabs) if bottom else ''
    fabel = d(f"position:absolute;right:18px;bottom:86px;width:56px;height:56px;border-radius:50%;background:{K['fab']};color:{K['fabFg']};border:1px solid {K['border']};display:flex;align-items:center;justify-content:center", ic('plus', 28, K['fabFg'], 2.4)) if fab else ''
    return d(f"position:relative;width:390px;height:{h}px;background:{K['bg']};color:{K['fg']};font-family:{FONT};overflow:hidden;display:flex;flex-direction:column",
             top, d(f"flex:1;padding:{pad};display:flex;flex-direction:column;gap:16px;overflow:hidden;min-height:0", body), tabbar, fabel)

def centered(body, w=1280, h=760, maxw=420):
    return d(f"width:{w}px;height:{h}px;background:{K['bg']};color:{K['fg']};font-family:{FONT};display:flex;flex-direction:column;align-items:center;justify-content:center;gap:24px;overflow:hidden;padding:24px;box-sizing:border-box",
             wordmark(22), d(f"width:100%;max-width:{maxw}px;display:flex;flex-direction:column;gap:16px", body))

def wrap_file(title, root_html, w, h, lang='en'):
    head = (f"<!doctype html>\n<html lang=\"{lang}\">\n<head>\n<meta charset=\"utf-8\">\n<title>{title}</title>\n<script src=\"./support.js\"></script>\n</head>\n<body>\n<x-dc>\n<helmet>\n"
            "<link rel=\"preconnect\" href=\"https://fonts.googleapis.com\">\n"
            "<link href=\"https://fonts.googleapis.com/css2?family=IBM+Plex+Sans:wght@400;500;600&display=swap\" rel=\"stylesheet\">\n"
            "<style>\nbody{margin:0}\nbutton{cursor:default}\n</style>\n</helmet>\n")
    tail = (f"\n</x-dc>\n<script type=\"text/x-dc\" data-dc-script data-props='{{\"$preview\":{{\"width\":{w},\"height\":{h}}}}}'>\n"
            "class Component extends DCLogic {\nrenderVals() {\nreturn {};\n}\n}\n</script>\n</body>\n</html>\n")
    return head + root_html + tail

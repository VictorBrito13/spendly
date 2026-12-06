from lib import *

def grid(cols, gap=16, style=''):
    return f"display:grid;grid-template-columns:repeat({cols},minmax(0,1fr));gap:{gap}px;{style}"

# ============================================================ palette board
def swatch(name, hexv, fgc=None, w=None, sub=None):
    fgc = fgc or ('#ffffff' if sum(int(hexv[i:i+2], 16) for i in (1, 3, 5)) < 380 else '#030d1e')
    return d(f"background:{hexv};color:{fgc};border-radius:8px;padding:10px 12px;display:flex;flex-direction:column;gap:2px;min-height:56px;box-sizing:border-box;border:1px solid rgba(128,140,160,.28)",
             txt(name, 12.5, 600, fgc), txt(hexv, 12, 400, fgc, NUM))

def palette_panel(theme, label):
    use(theme)
    t = theme
    sw = lambda n, k: swatch(n, t[k])
    surfaces = d(grid(4, 10), sw('background', 'bg'), sw('card', 'card'), sw('secondary', 'secondary'), sw('border', 'border'),
                 sw('foreground', 'fg'), sw('muted-foreground', 'mutedFg'), sw('input', 'input'), sw('ring', 'ring'))
    actions = d(grid(4, 10), sw('primary', 'primary'), sw('accent', 'accent'), sw('destructive', 'destructive'), sw('fab', 'fab'))
    state = d(grid(4, 10), *[swatch(n, t[k], t[fk]) for n, k, fk in [
        ('success-subtle', 'successSub', 'successTx'), ('warning-subtle', 'warningSub', 'warningTx'), ('info-subtle', 'infoSub', 'infoTx'), ('destructive-subtle', 'destSub', 'destTx')]])
    money_rows = d('display:flex;flex-direction:column;gap:0', *[
        d(f"display:flex;justify-content:space-between;align-items:center;padding:9px 0;border-bottom:1px solid {t['border']}", txt(n, 14), m)
        for n, m in [('Payroll', money(13000, 'in')), ('Food', money(145, 'out')), ('Bitso withdrawal', money(1000, 'tr')), ('Month balance', money(312.5, 'def'))]])
    charts = d('display:flex;gap:6px', *[d(f"flex:1;height:34px;border-radius:6px;background:{c}") for c in t['ch']])
    seq = d('display:flex;gap:4px', *[d(f"flex:1;height:22px;border-radius:5px;background:{c}") for c in t['seq']])
    badges = d('display:flex;gap:8px;flex-wrap:wrap', badge('Paid', 'success', 'check'), badge('Pending', 'warning', 'clock'), badge('Synced', 'info', 'refresh'), badge('Error', 'danger', 'alert'), badge('Manual', 'neutral'))
    btns = d('display:flex;gap:8px;flex-wrap:wrap', btn('Save'), btn('Cancel', 'outline'), btn('Delete', 'danger'))
    sub = lambda s: txt(s, 13, 500, t['mutedFg'])
    panel = d(f"flex:1;background:{t['bg']};border:1px solid {t['border']};border-radius:16px;padding:28px;display:flex;flex-direction:column;gap:18px;font-family:{FONT};min-width:0;box-sizing:border-box",
              h2(label, 20), sub('Surfaces and text'), surfaces, sub('Actions'), actions, d('display:flex;gap:10px;flex-wrap:wrap', btns),
              sub('States'), state, badges,
              sub('Money: expenses in ink, income in green with +, deficit in red'),
              d(f"background:{t['card']};border:1px solid {t['border']};border-radius:12px;padding:6px 16px", money_rows),
              sub('Charts: 8 categorical and sequential slots'), charts, seq)
    return panel

def board_palette():
    use(LIGHT); p1 = palette_panel(LIGHT, 'Light')
    use(DARK); p2 = palette_panel(DARK, 'Dark')
    use(LIGHT)
    def ramp(name):
        return d('display:flex;flex-direction:column;gap:6px', txt(name, 13, 600), d('display:flex;gap:4px', *[
            d(f"flex:1;height:48px;border-radius:6px;background:{h};display:flex;align-items:flex-end;padding:4px 6px;box-sizing:border-box;border:1px solid rgba(128,140,160,.25)",
              txt(str(s), 10.5, 500, '#ffffff' if int(s) >= 500 and name != 'marigold' else '#030d1e')) for s, h in RAMPS[name].items()]))
    head = d('display:flex;flex-direction:column;gap:6px', f"<h1 style=\"margin:0;font-size:36px;font-weight:600;color:#030d1e;letter-spacing:-0.02em;font-family:{FONT}\">Notebook: Spendly palette</h1>",
             txt('Blue-white paper, near-black ink, talavera cobalt for actions. Marigold yellow lives only in the floating "+" button.', 15, 400, '#4d5c72'))
    ramps = d('display:flex;flex-direction:column;gap:12px;background:#ffffff;border:1px solid #dde3ec;border-radius:16px;padding:24px;font-family:' + FONT,
              h2('Base ramps (not used directly in components)', 16), ramp('ink'), ramp('cobalt'), ramp('marigold'))
    root = d(f"width:1480px;background:#ffffff;padding:40px;display:flex;flex-direction:column;gap:24px;box-sizing:border-box;font-family:{FONT}", head,
             d('display:flex;gap:24px', p1, p2), ramps)
    return ('Main', 'Notebook: palette and tokens', 1480, 1560, root)

# ============================================================ auth & system
def board_login(dark=False, mob=False):
    use(DARK if dark else LIGHT)
    f = d('display:flex;flex-direction:column;gap:16px',
          d('display:flex;flex-direction:column;gap:4px', h1('Sign in to your account', 22), muted('Your expenses, income and investments in one place.')),
          field('Email', 'marina@email.com', icon='user'),
          field('Password', '••••••••••', icon='lock', hint='At least 12 characters.'),
          btn('Sign in', 'primary', size='lg', full=True),
          d(f"text-align:center;font-size:14px;color:{K['mutedFg']}", "Don't have an account? ", txt('Create account', 14, 500, K['primary'])))
    c = card(f, pad=28, gap=0)
    if mob:
        root = d(f"width:390px;height:844px;background:{K['bg']};font-family:{FONT};display:flex;flex-direction:column;justify-content:center;gap:24px;padding:20px;box-sizing:border-box;align-items:stretch", d('display:flex;justify-content:center', wordmark(22)), c)
        return ('auth-login-mobile', '/login (mobile)', 390, 844, root)
    return ('auth-login-dark' if dark else 'auth-login', '/login' + (' (dark)' if dark else ''), 1280, 760, centered(c))

def board_register():
    use(LIGHT)
    f = d('display:flex;flex-direction:column;gap:14px',
          d('display:flex;flex-direction:column;gap:4px', h1('Create your account', 22), muted('Get started in less than a minute.')),
          field('Name', 'Marina Ruiz'), field('Email', 'marina@email', icon='user', error='Enter a valid email, like name@domain.com'),
          field('Password', '••••••••••••', icon='lock', hint='12 characters or more. No strange rules: a long passphrase works.'),
          field('Repeat password', '', placeholder='Type it again', icon='lock'),
          btn('Create account', 'primary', size='lg', full=True),
          d(f"text-align:center;font-size:14px;color:{K['mutedFg']}", 'Already have an account? ', txt('Sign in', 14, 500, K['primary'])))
    return ('auth-register', '/register', 1280, 860, centered(card(f, pad=28, gap=0), h=860))

def board_status(kind):
    use(LIGHT)
    cfg = {
     'offline': ('wifioff', 'No connection', "We couldn't connect. Your saved transactions are still here; changes will be sent when you're back online.", 'Retry', 'info', '/offline'),
     '403': ('lock', "You don't have access", 'This section is for administrators only. If you think this is a mistake, ask whoever manages your account for access.', 'Back to dashboard', 'warning', '/403'),
     '404': ('search', "We couldn't find that page", 'The link may be broken or the transaction no longer exists.', 'Go to dashboard', 'neutral', '/404'),
    }[kind]
    icn, t, body, cta, tone, route = cfg
    bg, fg = TONES()[tone]
    c = card(d('display:flex;flex-direction:column;align-items:center;gap:14px;text-align:center;padding:12px 0',
               d(f"width:56px;height:56px;border-radius:16px;background:{bg};display:flex;align-items:center;justify-content:center", ic(icn, 28, fg)),
               h1(t, 22), muted(body, 14, 'max-width:340px'), btn(cta, 'primary', size='lg')), pad=28, gap=0)
    return (f'sys-{kind}', route, 1280, 640, centered(c, h=640, maxw=440))

# ============================================================ dashboard
def dash_body(mob=False):
    ahorro = money(7042, 'in', 34, 600)
    kp = d(grid(6, 14),
           kpi('Savings this month', ahorro, trend(12), hero=True),
           kpi('Income', money(13000, 'in', 24, 600, plus=False), None),
           kpi('Expenses', money(5958, 'out', 24, 600), None),
           kpi('Savings rate', txt('54.2%', 24, 600, K['fg'], NUM), None),
           kpi('Liquid balance', txt('$3,500.00', 24, 600, K['fg'], NUM), None))
    cash = card(bars_pairs(['Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'], [11800, 12400, 12000, 13000, 12600, 13000], [6900, 7400, 6100, 8300, 5300, 5958], h=170),
                title='Income vs expenses, 6 months', action=btn('Table', 'outline', size='sm'), style='grid-column:span 8')
    port = card(d('display:flex;flex-direction:column;gap:2px', muted('Total value'), txt('$48,320.15', 26, 600, K['fg'], NUM)),
                stacked([('Crypto', 52, K['ch'][6]), ('ETF', 30, K['ch'][0]), ('Funds', 14, K['ch'][2]), ('Cash', 4, K['ch'][3])]),
                d('display:flex;flex-direction:column;gap:8px', *[
                    d('display:flex;justify-content:space-between;align-items:center', d('display:flex;gap:8px;align-items:center', f"<span style='width:10px;height:10px;border-radius:3px;background:{c}'></span>", txt(n, 14)), txt(p, 14, 500, K['fg'], NUM))
                    for n, p, c in [('Crypto', '52%', K['ch'][6]), ('ETF', '30%', K['ch'][0]), ('Funds', '14%', K['ch'][2]), ('Cash', '4%', K['ch'][3])]]),
                title='Portfolio', style='grid-column:span 4')
    rec = card(*[d(f"display:flex;align-items:center;justify-content:space-between;gap:12px;padding:10px 0;border-bottom:1px solid {K['border']}",
                   d('display:flex;flex-direction:column;gap:2px', txt(n, 14, 500), muted(s, 12.5)), m) for n, s, m in [
                       ('Food', '05 Dec · Necessary', money(145, 'out')), ('Bitso withdrawal', '05 Dec · Transfer', money(1000, 'tr')),
                       ('Mercado Pago · Groceries', '04 Dec · Necessary', money(482.3, 'out')), ('Payroll', '03 Dec · Income', money(13000, 'in'))]],
               btn('View all', 'ghost', size='sm'), title='Recent transactions', style='grid-column:span 6', gap=4)
    nw = card(d('display:flex;gap:10px;align-items:baseline', txt('$51,820.15', 26, 600, K['fg'], NUM), trend(3.1)), line_chart([38, 39.5, 41, 40.2, 43, 45.1, 47.6, 49, 51.8], h=110),
              d('display:flex;justify-content:space-between', muted('Apr'), muted('Dec')), title='Net worth', style='grid-column:span 6')
    return d('display:flex;flex-direction:column;gap:16px', page_header('Dashboard', 'December 2026', btn('Add transaction', 'primary', 'plus')), kp,
             d(grid(12, 16), cash, port), d(grid(12, 16), rec, nw))

def board_dashboard(dark=False):
    use(DARK if dark else LIGHT)
    return ('app-dashboard-dark' if dark else 'app-dashboard', '/ Dashboard' + (' (dark)' if dark else ''), 1280, 1060,
            desktop('Dashboard', 'Dashboard', dash_body(), h=1060))

def board_dashboard_mobile(dark=False):
    use(DARK if dark else LIGHT)
    body = d('display:flex;flex-direction:column;gap:14px',
             d('display:flex;justify-content:space-between;align-items:center', h1('December', 22), month_sel('Dec 2026')),
             card(muted('Savings this month'), d('display:flex;align-items:baseline;gap:10px', money(7042, 'in', 32, 600), trend(12)), pad=16, gap=6),
             d(grid(2, 10), card(muted('Income', 12.5), money(13000, 'in', 19, 600, plus=False), pad=14, gap=4), card(muted('Expenses', 12.5), money(5958, 'out', 19, 600), pad=14, gap=4),
               card(muted('Savings rate', 12.5), txt('54.2%', 19, 600, K['fg'], NUM), pad=14, gap=4), card(muted('Liquid balance', 12.5), txt('$3,500.00', 19, 600, K['fg'], NUM), pad=14, gap=4)),
             card(bars_pairs(['Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'], [11800, 12400, 12000, 13000, 12600, 13000], [6900, 7400, 6100, 8300, 5300, 5958], h=96), title='Income vs expenses', pad=16),
             card(tx_row_mobile('Food', '05 Dec · Necessary', money(145, 'out')), tx_row_mobile('Bitso withdrawal', '05 Dec · Transfer', money(1000, 'tr')), title='Recent transactions', pad=16, gap=0))
    return ('app-dashboard-mobile' + ('-dark' if dark else ''), '/ Dashboard (mobile' + (', dark)' if dark else ')'), 390, 844, mobile('Dashboard', 'Spendly', body, pad='14px 16px 150px'))

# ============================================================ insights
def board_insights():
    use(LIGHT)
    cats = hbar_list([('Necessary', 3120, K['ch'][0]), ('Want', 1480, K['ch'][1]), ('Savings', 900, K['ch'][2]), ('Investment', 458, K['ch'][6])])
    fc = card(d('display:flex;gap:12px;align-items:end;justify-content:space-between',
                d('display:flex;flex-direction:column;gap:2px', muted('If I save each month'), txt('$6,500.00', 26, 600, K['fg'], NUM)), d('width:260px', segmented(['6 m', '12 m', '24 m'], 1))),
              line_chart([3.5, 10, 16.5, 23, 29.5, 36, 42.5, 49, 55.5, 62, 68.5, 75, 81.5], w=640, h=190, extra_line=[3.5, 8.5, 13.5, 18.5, 23.5, 28.5, 33.5, 38.5, 43.5, 48.5, 53.5, 58.5, 63.5]),
              d('display:flex;gap:18px', d('display:flex;gap:6px;align-items:center', "<span style='width:18px;height:3px;border-radius:2px;background:" + K['ch'][0] + "'></span>", muted('With your current savings')),
                d('display:flex;gap:6px;align-items:center', "<span style='width:18px;border-top:3px dashed " + K['ch'][2] + "'></span>", muted('With $5,000 per month'))),
              d(f"padding:12px 14px;border-radius:10px;background:{K['infoSub']};display:flex;gap:10px;color:{K['infoTx']};font-size:14px", ic('info', 18, K['infoTx']),
                "In 12 months you'd have approximately $81,500 if you keep saving $6,500 per month. It's a projection, not a guarantee."),
              title='Savings forecast', style='grid-column:span 7')
    ins = d('grid-column:span 5;display:flex;flex-direction:column;gap:14px',
            card(d('display:flex;justify-content:space-between', txt('Your "Want" expenses went up', 14, 600), badge('Attention', 'warning', 'alert')),
                 muted('Leisure and eating out are 18% above the average of the last 3 months.', 14), pad=16, gap=8),
            card(d('display:flex;justify-content:space-between', txt('Steady savings rate', 14, 600), badge('Good', 'success', 'check')),
                 muted("You've been above 50% for 4 months.", 14), pad=16, gap=8),
            card(d('display:flex;justify-content:space-between', txt('Highest expense this month', 14, 600), badge('Data', 'info')),
                 muted('Mercado Pago · Groceries, $482.30 on Dec 4.', 14), pad=16, gap=8),
            card(txt('Spending by category', 15, 600), cats, pad=16, gap=14))
    body = d('display:flex;flex-direction:column;gap:16px', page_header('Insights', 'What happened and what could happen', btn('Export', 'outline', 'download')), d(grid(12, 16), fc, ins))
    return ('app-insights', '/insights Insights', 1280, 860, desktop('Insights', 'Insights', body))

# ============================================================ transactions
TX = [
 ('05/12', 'Food', 'Necessary', 'Manual', money(145, 'out'), None),
 ('05/12', 'Bitso withdrawal', None, 'Bitso', money(1000, 'tr'), 'Transfer'),
 ('04/12', 'Groceries', 'Necessary', 'Mercado Pago', money(482.3, 'out'), None),
 ('03/12', 'Payroll', None, 'Manual', money(13000, 'in'), None),
 ('03/12', 'Netflix', 'Want', 'Revolut', money(219, 'out'), None),
 ('02/12', 'Round-trip tickets', 'Necessary', 'Manual', money(24, 'out'), None),
 ('01/12', 'Coffee with Ana', None, 'Manual', money(68, 'out'), 'pend'),
 ('30/11', 'BTC purchase', 'Investment', 'Bitso', money(2000, 'tr'), 'Transfer'),
]

def board_transactions(dark=False):
    use(DARK if dark else LIGHT)
    rows = []
    for dt, n, c, s, m, flag in TX:
        extra = ''
        if flag == 'Transfer': extra = ' ' + badge('Transfer', 'neutral', 'swap')
        if flag == 'pend': extra = ' ' + badge('Pending', 'warning', 'clock')
        rows.append([muted(dt, 14), d('display:flex;gap:8px;align-items:center', txt(n, 14, 500), extra), catbadge(c) if c else muted('—'), srcbadge(s), m])
    t = tbl(['Date', 'Note', 'Category', 'Source', 'Amount'], rows, ['80px', '1.6fr', '1fr', '1fr', '130px'], ['left', 'left', 'left', 'left', 'right'])
    filt = d('display:flex;gap:10px;flex-wrap:wrap', field('', '', 'Search by note', icon='search', w='300px'), field('', '1–31 Dec', icon='cal', w='160px', select=True),
             field('', 'Category', select=True, w='160px'), field('', 'Source', select=True, w='160px'))
    banner = d(f"display:flex;align-items:center;gap:10px;padding:10px 14px;border-radius:10px;background:{K['warningSub']};color:{K['warningTx']};font-size:14px", ic('clock', 16, K['warningTx']), '1 transaction needs a category.')
    body = d('display:flex;flex-direction:column;gap:16px', page_header('Transactions', 'Income, expenses and transfers', btn('New transaction', 'primary', 'plus')), filt, banner, t,
             d('display:flex;justify-content:center', btn('Load more', 'outline')))
    return ('app-transactions-dark' if dark else 'app-transactions', '/transactions Transactions' + (' (dark)' if dark else ''), 1280, 860, desktop('Transactions', 'Transactions', body))

def board_transactions_mobile():
    use(LIGHT)
    body = d('display:flex;flex-direction:column;gap:12px',
             d('display:flex;gap:8px', field('', '', 'Search', icon='search', w='100%'), d(f"width:40px;height:40px;flex:none;border:1px solid {K['input']};border-radius:8px;display:flex;align-items:center;justify-content:center;background:{K['card']}", ic('sliders', 18, K['fg']))),
             d('display:flex;gap:8px', badge('Dec 2026', 'info'), badge('All', 'neutral')),
             card(*[tx_row_mobile(n, f"{dt} · {s}", m) for dt, n, c, s, m, f in TX[:6]], pad=14, gap=0))
    return ('app-transactions-mobile', '/transactions (mobile)', 390, 844, mobile('Movs', 'Transactions', body))

def board_tx_new(mob=False):
    use(LIGHT)
    form = card(segmented(['Expense', 'Income', 'Transfer'], 0),
                field('Amount', '145.00', icon=None, big=True, suffix='MXN'),
                d(grid(2, 14), field('Date', '05 Dec 2026', icon='cal'), field('Category', 'Necessary', select=True)),
                d(grid(2, 14), field('Account', 'Revolut', select=True), field('Note', 'Food')),
                d('display:flex;gap:10px;justify-content:flex-end;padding-top:6px', btn('Cancel', 'outline'), btn('Save transaction', 'primary', 'check')), pad=24, gap=18)
    side = card(txt("How it's counted", 15, 600), d('display:flex;flex-direction:column;gap:10px',
                *[d('display:flex;gap:10px;align-items:flex-start', ic('check', 16, K['mIn'], 2.4), muted(s, 14)) for s in
                  ['Expenses add to the month\'s "Expenses".', 'Income adds to "Income" and to your savings.', "Transfers move money between accounts and don't count as expenses."]]), pad=20, style='align-self:flex-start')
    body = d('display:flex;flex-direction:column;gap:16px', page_header('New transaction', 'Log it in seconds'), d('display:grid;grid-template-columns:minmax(0,640px) minmax(0,320px);gap:20px', form, side))
    return ('app-transactions-new', '/transactions/new', 1280, 760, desktop('Transactions', 'Transactions / New', body, h=760))

def board_tx_new_mobile():
    use(LIGHT)
    body = d('display:flex;flex-direction:column;gap:14px', segmented(['Expense', 'Income', 'Transf.'], 0), field('Amount', '145.00', big=True, suffix='MXN'),
             field('Category', 'Necessary', select=True), field('Account', 'Revolut', select=True), field('Date', 'Today, 05 Dec', icon='cal'), field('Note', 'Food'))
    foot = d(f"position:absolute;left:0;right:0;bottom:0;padding:12px 16px;background:{K['card']};border-top:1px solid {K['border']};box-sizing:border-box", btn('Save transaction', 'primary', size='lg', full=True))
    root = mobile('Movs', 'New transaction', body, fab=False, bottom=False, back=True, pad='16px 16px 100px')
    root = root[:-6] + foot + '</div>'
    return ('app-transactions-new-mobile', '/transactions/new (mobile)', 390, 844, root)

def board_tx_detail():
    use(LIGHT)
    def row(k, v): return d(f"display:flex;justify-content:space-between;padding:12px 0;border-bottom:1px solid {K['border']};font-size:14px", muted(k, 14), v)
    det = card(d('display:flex;flex-direction:column;gap:4px', muted('Expense · Necessary'), money(145, 'out', 38, 600)),
               d('display:flex;flex-direction:column', row('Date', txt('05 Dec 2026', 14, 500)), row('Note', txt('Food', 14, 500)), row('Category', catbadge('Necessary')), row('Account', txt('Revolut', 14, 500)),
                 row('Source', srcbadge('Manual')), row('Created', txt('05 Dec 2026, 14:22', 14, 500))), pad=24, gap=10)
    hist = card(h2('History'), *[d('display:flex;gap:10px;align-items:flex-start', ic('clock', 16, K['mutedFg']), d('display:flex;flex-direction:column', txt(a, 14, 500), muted(b, 12.5))) for a, b in
               [('Category changed to Necessary', '05 Dec, 14:30'), ('Transaction created', '05 Dec, 14:22')]], pad=20, style='align-self:flex-start')
    body = d('display:flex;flex-direction:column;gap:16px', page_header('Food', 'Transaction from December 5', btn('Edit', 'outline', 'pencil') + btn('Delete', 'dangerOutline', 'trash')),
             d('display:grid;grid-template-columns:minmax(0,640px) minmax(0,320px);gap:20px', det, hist))
    return ('app-transactions-detail', '/transactions/[id]', 1280, 760, desktop('Transactions', 'Transactions / Food', body, h=760))

# ============================================================ capture
def board_capture(mob=False):
    use(LIGHT)
    parsed = tbl(['Date', 'Note', 'Category', 'Amount'], [
        [muted('05/12'), txt('Uber Eats', 14, 500), field('', 'Want', select=True, w='140px'), money(238, 'out')],
        [muted('05/12'), txt('Oxxo', 14, 500), field('', 'Necessary', select=True, w='140px'), money(52, 'out')],
        [muted('04/12'), txt('Spotify', 14, 500), field('', 'Want', select=True, w='140px'), money(129, 'out')]], ['80px', '1fr', '170px', '110px'], ['left', 'left', 'left', 'right'], pad='8px 14px')
    left = d('display:flex;flex-direction:column;gap:12px', dropzone('Drag a screenshot here', 'PNG or JPG from Mercado Pago, Revolut or your bank', 200, 'image'),
             d('display:flex;gap:10px', btn('Take photo', 'outline', 'camera'), btn('Enter manually', 'ghost', 'pencil')))
    right = card(d('display:flex;justify-content:space-between;align-items:center', h2('Review before saving'), badge('3 transactions', 'info')), parsed,
                 d('display:flex;justify-content:flex-end;gap:10px', btn('Discard', 'outline'), btn('Save 3 transactions', 'primary', 'check')), pad=20)
    body = d('display:flex;flex-direction:column;gap:16px', page_header('Capture', 'Upload a screenshot and review what we detect'), d('display:grid;grid-template-columns:minmax(0,380px) minmax(0,1fr);gap:20px', left, right))
    return ('app-capture', '/capture', 1280, 760, desktop('Capture', 'Capture', body, h=760))

def board_capture_mobile():
    use(LIGHT)
    body = d('display:flex;flex-direction:column;gap:14px', dropzone('Tap to upload a screenshot', 'PNG or JPG', 150, 'image'),
             btn('Take photo', 'outline', 'camera', full=True),
             card(txt('We detected 3 transactions', 15, 600), tx_row_mobile('Uber Eats', '05/12 · Want', money(238, 'out')), tx_row_mobile('Oxxo', '05/12 · Necessary', money(52, 'out')), pad=14, gap=0),
             btn('Save 3 transactions', 'primary', size='lg', full=True))
    return ('app-capture-mobile', '/capture (mobile)', 390, 844, mobile('More', 'Capture', body, fab=False))

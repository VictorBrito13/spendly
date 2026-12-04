from lib import *
from pages1 import grid

def gain(v, pct):
    pos = v >= 0
    col = K['mIn'] if pos else K['mDef']
    s = f"{'+' if pos else '−'}${abs(v):,.2f}"
    return d('display:flex;flex-direction:column;align-items:flex-end;gap:0', txt(s, 14, 500, col, NUM), txt(f"{'+' if pos else '−'}{abs(pct):.1f}%", 12.5, 400, col, NUM))

# ============================================================ investments
def board_inv():
    use(LIGHT)
    top = d(grid(12, 16),
            card(d('display:flex;justify-content:space-between;align-items:flex-start', d('display:flex;flex-direction:column;gap:4px', muted('Portfolio value'), txt('$48,320.15', 32, 600, K['fg'], NUM), d('display:flex;gap:8px;align-items:center', money(6120.4, 'in', 14), trend(14.5))), segmented(['1 m', '6 m', '1 y', 'All'], 2, '220px')),
                 line_chart([30, 32, 31.5, 35, 36.8, 36, 39.5, 41, 40, 44, 46, 48.3], w=640, h=150), style='grid-column:span 8'),
            card(txt('Allocation', 15, 600), stacked([('', 52, K['ch'][6]), ('', 30, K['ch'][0]), ('', 14, K['ch'][2]), ('', 4, K['ch'][3])]),
                 d('display:flex;flex-direction:column;gap:9px', *[d('display:flex;justify-content:space-between;align-items:center', d('display:flex;gap:8px;align-items:center', f"<span style='width:10px;height:10px;border-radius:3px;background:{c}'></span>", txt(n, 14)), txt(p, 14, 500, K['fg'], NUM)) for n, p, c in [('Crypto', '52%', K['ch'][6]), ('ETF', '30%', K['ch'][0]), ('Funds', '14%', K['ch'][2]), ('Cash', '4%', K['ch'][3])]]), style='grid-column:span 4'))
    t = tbl(['Asset', 'Custodian', 'Quantity', 'Value', 'Return'], [
        [d('display:flex;flex-direction:column', txt('Bitcoin', 14, 500), muted('BTC', 12.5)), srcbadge('Bitso'), txt('0.0412', 14, 400, K['fg'], NUM), txt('$62,150.00', 14, 500, K['fg'], NUM), gain(8120.4, 15.0)],
        [d('display:flex;flex-direction:column', txt('Ethereum', 14, 500), muted('ETH', 12.5)), srcbadge('Tangem'), txt('1.35', 14, 400, K['fg'], NUM), txt('$78,300.00', 14, 500, K['fg'], NUM), gain(-1200, 1.5)],
        [d('display:flex;flex-direction:column', txt('S&P 500 ETF', 14, 500), muted('VOO', 12.5)), srcbadge('Revolut'), txt('4.2', 14, 400, K['fg'], NUM), txt('$40,320.15', 14, 500, K['fg'], NUM), gain(3200, 8.6)],
        [d('display:flex;flex-direction:column', txt('28-day CETES', 14, 500), muted('CETES', 12.5)), srcbadge('Mercado Pago'), txt('20 units', 14, 400, K['fg'], NUM), txt('$12,000.00', 14, 500, K['fg'], NUM), gain(210, 1.8)]],
        ['1.4fr', '1fr', '1fr', '1fr', '120px'], ['left', 'left', 'right', 'right', 'right'])
    body = d('display:flex;flex-direction:column;gap:16px', page_header('Investments', 'Positions across all your custodians', btn('New trade', 'primary', 'plus')), top, t)
    return ('app-investments', '/investments', 1280, 860, desktop('Investments', 'Investments', body))

def board_inv_mobile():
    use(LIGHT)
    body = d('display:flex;flex-direction:column;gap:14px',
             card(muted('Portfolio value'), txt('$48,320.15', 30, 600, K['fg'], NUM), d('display:flex;gap:8px;align-items:center', money(6120.4, 'in', 14), trend(14.5)), line_chart([30, 32, 31.5, 35, 36.8, 36, 39.5, 41, 40, 44, 46, 48.3], w=320, h=90), pad=16, gap=8),
             card(*[d(f"display:flex;justify-content:space-between;align-items:center;padding:11px 0;border-bottom:1px solid {K['border']}", d('display:flex;flex-direction:column', txt(n, 15, 500), muted(s, 12.5)), g) for n, s, g in [
                 ('Bitcoin', 'Bitso · 0.0412 BTC', gain(8120.4, 15.0)), ('Ethereum', 'Tangem · 1.35 ETH', gain(-1200, 1.5)), ('S&P 500 ETF', 'Revolut · 4.2 VOO', gain(3200, 8.6))]], title='Positions', pad=16, gap=0))
    return ('app-investments-mobile', '/investments (mobile)', 390, 844, mobile('Investment', 'Investments', body))

def board_inv_new():
    use(LIGHT)
    form = card(segmented(['Buy', 'Sell', 'Dividend'], 0), field('Asset', 'Bitcoin (BTC)', select=True, icon='search'),
                d(grid(3, 14), field('Quantity', '0.0100'), field('Price per unit', '1,508,000.00', suffix='MXN'), field('Fee', '45.00', suffix='MXN')),
                d(grid(2, 14), field('Custodian', 'Bitso', select=True), field('Date', '30 Nov 2026', icon='cal')),
                d(f"display:flex;justify-content:space-between;align-items:center;padding:14px 16px;border-radius:10px;background:{K['secondary']}", muted('Trade total', 14), txt('$15,125.00', 20, 600, K['fg'], NUM)),
                d('display:flex;gap:10px;justify-content:flex-end', btn('Cancel', 'outline'), btn('Save trade', 'primary', 'check')), pad=24, gap=18)
    body = d('display:flex;flex-direction:column;gap:16px', page_header('New trade', 'Buys, sells and dividends'), d('display:grid;grid-template-columns:minmax(0,720px) minmax(0,1fr);gap:20px', form, ''))
    return ('app-investments-new', '/investments/new', 1280, 760, desktop('Investments', 'Investments / New trade', body, h=760))

def board_inv_detail():
    use(LIGHT)
    head = card(d('display:flex;justify-content:space-between;align-items:flex-start', d('display:flex;flex-direction:column;gap:4px', muted('Current position · 0.0412 BTC'), txt('$62,150.00', 32, 600, K['fg'], NUM), d('display:flex;gap:8px;align-items:center', money(8120.4, 'in', 14), trend(15))), d('display:flex;flex-direction:column;align-items:flex-end;gap:2px', muted('Average cost'), txt('$1,309,000.00', 15, 500, K['fg'], NUM))),
                line_chart([1.2, 1.25, 1.18, 1.3, 1.42, 1.38, 1.5, 1.45, 1.52, 1.51], w=900, h=170), pad=22)
    ops = tbl(['Date', 'Type', 'Quantity', 'Price', 'Total'], [
        [muted('30/11'), badge('Buy', 'info'), txt('0.0100', 14, 400, K['fg'], NUM), txt('$1,508,000', 14, 400, K['fg'], NUM), txt('$15,125.00', 14, 500, K['fg'], NUM)],
        [muted('12/10'), badge('Buy', 'info'), txt('0.0200', 14, 400, K['fg'], NUM), txt('$1,320,000', 14, 400, K['fg'], NUM), txt('$26,445.00', 14, 500, K['fg'], NUM)],
        [muted('03/09'), badge('Buy', 'info'), txt('0.0112', 14, 400, K['fg'], NUM), txt('$1,190,000', 14, 400, K['fg'], NUM), txt('$13,340.00', 14, 500, K['fg'], NUM)]],
        ['1fr', '1fr', '1fr', '1fr', '1fr'], ['left', 'left', 'right', 'right', 'right'])
    body = d('display:flex;flex-direction:column;gap:16px', page_header('Bitcoin', 'BTC · held at Bitso', btn('New trade', 'primary', 'plus')), head, h2('Trades'), ops)
    return ('app-investments-detail', '/investments/[id]', 1280, 860, desktop('Investments', 'Investments / Bitcoin', body))

# ============================================================ imports
def board_imports():
    use(LIGHT)
    t = tbl(['File', 'Source', 'Period', 'Rows', 'Status'], [
        [d('display:flex;gap:10px;align-items:center', ic('file', 18, K['mutedFg']), txt('mp-nov-2026.csv', 14, 500)), srcbadge('Mercado Pago'), muted('Nov 2026', 14), txt('142', 14, 400, K['fg'], NUM), badge('Imported', 'success', 'check')],
        [d('display:flex;gap:10px;align-items:center', ic('file', 18, K['mutedFg']), txt('bitso-trades.csv', 14, 500)), srcbadge('Bitso'), muted('Oct–Nov 2026', 14), txt('38', 14, 400, K['fg'], NUM), badge('Needs review', 'warning', 'clock')],
        [d('display:flex;gap:10px;align-items:center', ic('file', 18, K['mutedFg']), txt('revolut-oct.csv', 14, 500)), srcbadge('Revolut'), muted('Oct 2026', 14), txt('77', 14, 400, K['fg'], NUM), badge('3 errors', 'danger', 'alert')]],
        ['1.5fr', '1fr', '1fr', '70px', '140px'], ['left', 'left', 'left', 'right', 'left'])
    body = d('display:flex;flex-direction:column;gap:16px', page_header('Imports', 'Upload CSV statements'), dropzone('Drag a CSV or choose a file', 'Mercado Pago, Bitso and Revolut. Duplicates are detected automatically.', 130), h2('History'), t)
    return ('app-imports', '/imports', 1280, 760, desktop('Imports', 'Imports', body, h=760))

def board_import_detail():
    use(LIGHT)
    sumr = d(grid(4, 14), *[card(muted(k, 13), txt(v, 24, 600, c, NUM), pad=16, gap=6) for k, v, c in [('Rows read', '38', K['fg']), ('New', '31', K['successTx']), ('Duplicates', '5', K['mutedFg']), ('With errors', '2', K['destTx'])]])
    t = tbl(['Date', 'Description', 'Amount', 'Result'], [
        [muted('28/11'), txt('BTC purchase', 14, 500), money(15125, 'tr'), badge('New', 'success', 'check')],
        [muted('12/10'), txt('BTC purchase', 14, 500), money(26445, 'tr'), badge('Duplicate', 'neutral')],
        [muted('11/10'), txt('SPEI withdrawal', 14, 500), money(1000, 'tr'), badge('New', 'success', 'check')],
        [muted('—'), txt('Row 14', 14, 500), muted('—'), badge('Invalid date', 'danger', 'alert')]], ['90px', '1fr', '130px', '170px'], ['left', 'left', 'right', 'left'])
    body = d('display:flex;flex-direction:column;gap:16px', page_header('bitso-trades.csv', 'Bitso · Oct–Nov 2026', btn('Discard', 'outline') + btn('Import 31 rows', 'primary', 'check')), sumr, t)
    return ('app-imports-detail', '/imports/[id]', 1280, 760, desktop('Imports', 'Imports / bitso-trades.csv', body, h=760))

# ============================================================ settings
def board_settings():
    use(LIGHT)
    def row(title, sub, right): return d(f"display:flex;align-items:center;justify-content:space-between;gap:16px;padding:14px 0;border-bottom:1px solid {K['border']}", d('display:flex;flex-direction:column;gap:2px', txt(title, 14, 500), muted(sub, 13)), right)
    prefs = card(h2('Preferences'), row('Theme', 'Light, dark, or system', d('width:260px', segmented(['Light', 'Dark', 'System'], 0))),
                 row('Main currency', 'For totals and charts', field('', 'MXN · Mexican peso', select=True, w='220px')),
                 row('First day of month', 'Defines when your month closes', field('', '1', select=True, w='100px')),
                 row('Daily reminder', "We'll remind you if you didn't log anything", switch(True)), pad=22, gap=0)
    prof = card(h2('Profile'), d(grid(2, 14), field('Name', 'Marina Ruiz'), field('Email', 'marina@email.com')), d('display:flex;justify-content:flex-end', btn('Save changes', 'primary')), pad=22)
    sec = card(d('display:flex;align-items:center;justify-content:space-between', d('display:flex;gap:12px;align-items:center', ic('shield', 20, K['primary']), d('display:flex;flex-direction:column', txt('Security', 15, 600), muted('Password and active sessions', 13))), btn('Open', 'outline', trailing='chevR')), pad=18)
    body = d('display:flex;flex-direction:column;gap:16px;max-width:760px', page_header('Settings', 'Your account and preferences'), prof, prefs, sec)
    return ('app-settings', '/settings', 1280, 900, desktop('Settings', 'Settings', body, h=900))

def board_security():
    use(LIGHT)
    pw = card(h2('Change password'), field('Current password', '••••••••••••', icon='lock'), d(grid(2, 14), field('New password', '', placeholder='12 characters or more', icon='lock'), field('Repeat new password', '', placeholder='Type it again', icon='lock')), d('display:flex;justify-content:flex-end', btn('Update password', 'primary')), pad=22)
    ses = card(h2('Active sessions'), tbl(['Device', 'Last activity', ''], [
        [d('display:flex;gap:10px;align-items:center', txt('Chrome on macOS', 14, 500), badge('This session', 'success')), muted('Now', 14), ''],
        [txt('Safari on iPhone', 14, 500), muted('2 days ago', 14), btn('Sign out', 'outline', size='sm')]], ['1.5fr', '1fr', '100px'], ['left', 'left', 'right']), pad=22)
    dz = card(d('display:flex;align-items:center;justify-content:space-between;gap:16px', d('display:flex;flex-direction:column;gap:2px', txt('Delete account', 15, 600, K['destTx']), muted("Deletes your transactions and integrations. This can't be undone.", 13)), btn('Delete account', 'dangerOutline', 'trash')), pad=20, style=f"border-color:{K['destructive']}")
    body = d('display:flex;flex-direction:column;gap:16px;max-width:760px', page_header('Security', 'Password and sessions'), pw, ses, dz)
    return ('app-settings-security', '/settings/security', 1280, 900, desktop('Settings', 'Settings / Security', body, h=900))

# ============================================================ admin
def board_admin():
    use(LIGHT)
    st = d(grid(4, 14), *[card(muted(k, 13), txt(v, 26, 600, K['fg'], NUM), pad=18, gap=6) for k, v in [('Users', '12'), ('Syncs today', '184'), ('Queued jobs', '3'), ('Failures in 24 h', '2')]])
    health = card(h2('System status'), tbl(['Service', 'Status', 'Last check'], [
        [txt('API', 14, 500), status('good', 'Operational'), muted('1 min ago', 14)],
        [txt('Sync worker', 14, 500), status('warn', 'Delayed'), muted('3 min ago', 14)],
        [txt('Bitso (static IP)', 14, 500), status('crit', 'No response'), muted('8 min ago', 14)],
        [txt('Mercado Pago', 14, 500), status('good', 'Operational'), muted('2 min ago', 14)]], ['1.4fr', '1fr', '1fr']), pad=22)
    links = d(grid(2, 14), card(d('display:flex;gap:12px;align-items:center', ic('users', 20, K['primary']), d('display:flex;flex-direction:column', txt('Users', 15, 600), muted('Roles and statuses', 13))), pad=18), card(d('display:flex;gap:12px;align-items:center', ic('layers', 20, K['primary']), d('display:flex;flex-direction:column', txt('Catalogs', 15, 600), muted('Categories, custodians and assets', 13))), pad=18))
    body = d('display:flex;flex-direction:column;gap:16px', page_header('Admin', 'Health and catalogs'), st, health, links)
    return ('app-admin', '/admin', 1280, 860, desktop('Admin', 'Admin', body, admin=True))

def board_admin_users():
    use(LIGHT)
    t = tbl(['User', 'Role', 'Status', 'Last access', ''], [
        [d('display:flex;gap:10px;align-items:center', avatar('MR', 30), d('display:flex;flex-direction:column', txt('Marina Ruiz', 14, 500), muted('marina@email.com', 12.5))), badge('Administrator', 'info'), badge('Active', 'success', 'check'), muted('Today', 14), ic('dots', 18, K['mutedFg'])],
        [d('display:flex;gap:10px;align-items:center', avatar('LP', 30), d('display:flex;flex-direction:column', txt('Luis Pérez', 14, 500), muted('luis@email.com', 12.5))), badge('User', 'neutral'), badge('Active', 'success', 'check'), muted('2 days ago', 14), ic('dots', 18, K['mutedFg'])],
        [d('display:flex;gap:10px;align-items:center', avatar('AG', 30), d('display:flex;flex-direction:column', txt('Ana García', 14, 500), muted('ana@email.com', 12.5))), badge('User', 'neutral'), badge('Suspended', 'danger', 'x'), muted('3 weeks ago', 14), ic('dots', 18, K['mutedFg'])]],
        ['1.6fr', '1fr', '1fr', '1fr', '40px'], ['left', 'left', 'left', 'left', 'right'])
    body = d('display:flex;flex-direction:column;gap:16px', page_header('Users', '12 accounts', btn('Invite user', 'primary', 'plus')), field('', '', 'Search by name or email', icon='search', w='320px'), t)
    return ('app-admin-users', '/admin/users', 1280, 760, desktop('Admin', 'Admin / Users', body, admin=True, h=760))

def board_catalogs():
    use(LIGHT)
    def c(n, sub, cnt, icn): return card(d('display:flex;justify-content:space-between;align-items:flex-start', d(f"width:40px;height:40px;border-radius:10px;background:{K['accent']};display:flex;align-items:center;justify-content:center", ic(icn, 20, K['accentFg'])), badge(cnt, 'neutral')), d('display:flex;flex-direction:column;gap:2px', txt(n, 16, 600), muted(sub, 13)), pad=20, gap=14)
    body = d('display:flex;flex-direction:column;gap:16px', page_header('Catalogs', 'Lists used by every form'),
             d(grid(3, 16), c('Categories', 'Necessary, Want, Savings…', '6 items', 'layers'), c('Custodians', 'Revolut, Mercado Pago, Bitso…', '6 items', 'wallet'), c('Assets', 'BTC, ETH, VOO, CETES…', '14 items', 'trending')))
    return ('app-admin-catalogs', '/admin/catalogs', 1280, 640, desktop('Admin', 'Admin / Catalogs', body, admin=True, h=640))

def board_catalog_kind():
    use(LIGHT)
    cats = [('Necessary', K['ch'][0]), ('Want', K['ch'][1]), ('Savings', K['ch'][2]), ('Investment', K['ch'][6]), ('Income', K['ch'][5])]
    t = tbl(['Name', 'Color', 'Transactions', 'Status', ''], [
        [txt(n, 14, 500), d('display:flex;gap:8px;align-items:center', f"<span style='width:16px;height:16px;border-radius:5px;background:{c}'></span>", muted(f'Slot {i+1}', 13)), txt(str(v), 14, 400, K['fg'], NUM), badge('Active', 'success', 'check'), ic('pencil', 16, K['mutedFg'])]
        for i, ((n, c), v) in enumerate(zip(cats, [212, 96, 18, 9, 24]))], ['1.4fr', '1fr', '1fr', '1fr', '40px'], ['left', 'left', 'right', 'left', 'right'])
    body = d('display:flex;flex-direction:column;gap:16px', page_header('Categories', 'Each category uses a fixed color in charts', btn('New category', 'primary', 'plus')), t,
             d(f"font-size:13px;color:{K['mutedFg']}", "The color follows the category, not its position in the list."))
    return ('app-admin-catalog-kind', '/admin/catalogs/[kind]', 1280, 760, desktop('Admin', 'Admin / Catalogs / Categories', body, admin=True, h=760))

# ============================================================ integrations
def board_integrations():
    use(LIGHT)
    def cardi(name, sub, st, last, btnl, icn):
        return card(d('display:flex;justify-content:space-between;align-items:flex-start', d(f"width:44px;height:44px;border-radius:12px;background:{K['secondary']};display:flex;align-items:center;justify-content:center", ic(icn, 22, K['fg'])), st),
                    d('display:flex;flex-direction:column;gap:2px', txt(name, 17, 600), muted(sub, 13.5)), muted(last, 13), btn(btnl, 'outline', full=True), pad=20, gap=14)
    body = d('display:flex;flex-direction:column;gap:16px', page_header('Integrations', 'Read-only connections'),
             d(grid(3, 16), cardi('Mercado Pago', 'Payments and transactions from the last 12 months', status('good', 'Connected'), 'Last sync: today 09:12', 'Manage', 'wallet'),
               cardi('Bitso', 'Buy and sell trades', status('crit', 'Access error'), 'Last sync: 3 days ago', 'Reconnect', 'trending'),
               cardi('Tangem', 'Balances and transfers by public address', status('warn', 'Pending'), 'Missing addresses', 'Add addresses', 'shield')),
             d(f"display:flex;gap:12px;align-items:flex-start;padding:14px 16px;border-radius:12px;background:{K['infoSub']};color:{K['infoTx']};font-size:14px", ic('info', 18, K['infoTx']), 'Spendly only reads your transactions. It can never move money or place orders.'))
    return ('app-integrations', '/integrations', 1280, 700, desktop('Integrations', 'Integrations', body, h=700))

def board_integration_detail():
    use(LIGHT)
    left = d('display:flex;flex-direction:column;gap:16px',
             card(d('display:flex;justify-content:space-between;align-items:center', h2('Bitso connection'), status('crit', 'Access error')),
                  d(f"display:flex;gap:10px;padding:12px 14px;border-radius:10px;background:{K['destSub']};color:{K['destTx']};font-size:14px", ic('alert', 18, K['destTx']), 'Bitso rejected the key. Generate a new one and reconnect.'),
                  field('API key', 'PkQ8…x7Zc', icon='lock'), field('Secret', '••••••••••••••••', icon='lock', hint='Stored encrypted. We never show it again.'),
                  d('display:flex;gap:10px', btn('Save and test', 'primary', 'refresh'), btn('Disconnect', 'dangerOutline')), pad=22),
             card(h2('Recent syncs'), tbl(['Date', 'Result', 'New'], [[muted('30/11 08:00', 14), badge('Error', 'danger', 'alert'), txt('0', 14, 400, K['fg'], NUM)], [muted('29/11 08:00', 14), badge('Success', 'success', 'check'), txt('4', 14, 400, K['fg'], NUM)], [muted('28/11 08:00', 14), badge('Success', 'success', 'check'), txt('0', 14, 400, K['fg'], NUM)]], ['1fr', '1fr', '80px'], ['left', 'left', 'right']), pad=22))
    right = card(txt('Recommended permissions', 15, 600), *[d('display:flex;gap:10px;align-items:flex-start', ic('check', 16, K['mIn'], 2.4), muted(s, 14)) for s in ['View balances and trades', 'No permission to withdraw', 'No permission to place orders']],
                 d(f"padding:12px;border-radius:10px;background:{K['warningSub']};color:{K['warningTx']};font-size:13.5px", 'Bitso requires an authorized static IP. Add Spendly\'s outbound IP to the API key.'), pad=20, style='align-self:flex-start')
    body = d('display:flex;flex-direction:column;gap:16px', page_header('Bitso', 'Read-only integration', btn('Sync now', 'outline', 'refresh')), d('display:grid;grid-template-columns:minmax(0,1fr) minmax(0,340px);gap:20px', left, right))
    return ('app-integrations-detail', '/integrations/[source]', 1280, 900, desktop('Integrations', 'Integrations / Bitso', body, h=900))

# ============================================================ planning & data
def board_recon():
    use(LIGHT)
    t = tbl(['Custodian', 'According to Spendly', 'Actual balance', 'Difference', ''], [
        [txt('Revolut', 14, 500), txt('$18,420.00', 14, 400, K['fg'], NUM), txt('$18,420.00', 14, 400, K['fg'], NUM), status('good', 'Matches'), ''],
        [txt('Mercado Pago', 14, 500), txt('$3,500.00', 14, 400, K['fg'], NUM), txt('$3,312.50', 14, 400, K['fg'], NUM), money(187.5, 'def'), btn('Reconcile', 'outline', size='sm')],
        [txt('Bitso', 14, 500), txt('$62,150.00', 14, 400, K['fg'], NUM), txt('$62,150.00', 14, 400, K['fg'], NUM), status('good', 'Matches'), ''],
        [txt('Unassigned', 14, 500), txt('$0.00', 14, 400, K['fg'], NUM), muted('—'), badge('2 transactions', 'warning', 'clock'), btn('Assign', 'outline', size='sm')]], ['1.2fr', '1fr', '1fr', '1fr', '110px'], ['left', 'right', 'right', 'right', 'right'])
    body = d('display:flex;flex-direction:column;gap:16px', page_header('Reconciliation', 'Compare what Spendly says with your actual balances'), t,
             d(f"display:flex;gap:12px;padding:14px 16px;border-radius:12px;background:{K['infoSub']};color:{K['infoTx']};font-size:14px", ic('info', 18, K['infoTx']), 'Reconciling creates a "Reconciliation adjustment" for the difference, so your totals match the actual balance.'))
    return ('app-reconciliation', '/reconciliation', 1280, 700, desktop('Reconciliation', 'Reconciliation', body, h=700))

def board_recurring():
    use(LIGHT)
    t = tbl(['Concept', 'Frequency', 'Next charge', 'Amount', 'Status'], [
        [txt('Rent', 14, 500), muted('Monthly', 14), muted('01 Jan', 14), money(5500, 'out'), badge('Active', 'success', 'check')],
        [txt('Netflix', 14, 500), muted('Monthly', 14), muted('03 Jan', 14), money(219, 'out'), badge('Active', 'success', 'check')],
        [txt('Payroll', 14, 500), muted('Biweekly', 14), muted('15 Dec', 14), money(6500, 'in'), badge('Active', 'success', 'check')],
        [txt('Gym', 14, 500), muted('Monthly', 14), muted('—', 14), money(450, 'out'), badge('Paused', 'neutral')]], ['1.4fr', '1fr', '1fr', '1fr', '120px'], ['left', 'left', 'left', 'right', 'left'])
    body = d('display:flex;flex-direction:column;gap:16px', page_header('Recurring', 'Logged automatically on schedule', btn('New recurring', 'primary', 'plus')),
             d(grid(3, 14), card(muted('Fixed expenses per month', 13), money(6169, 'out', 24, 600), pad=18, gap=6), card(muted('Fixed income per month', 13), money(13000, 'in', 24, 600, plus=False), pad=18, gap=6), card(muted('Due in 3 days', 13), txt('Payroll', 20, 600), pad=18, gap=6)), t)
    return ('app-recurring', '/recurring', 1280, 700, desktop('Recurring', 'Recurring', body, h=700))

def board_budgets():
    use(LIGHT)
    def b(name, spent, lim, col):
        pct = spent / lim * 100
        if pct >= 100: stt, kind = status('crit', 'Over budget'), K['stCrit']
        elif pct >= 80: stt, kind = status('warn', 'Near limit'), K['stWarn']
        else: stt, kind = status('good', 'On track'), K['stGood']
        return card(d('display:flex;justify-content:space-between;align-items:center', catbadge(name), stt), progress(pct, kind, 10),
                    d('display:flex;justify-content:space-between', txt(f"${spent:,.2f}", 14, 500, K['fg'], NUM), muted(f"of ${lim:,.2f}", 13, NUM)), pad=18, gap=12)
    body = d('display:flex;flex-direction:column;gap:16px', page_header('Budgets', 'Limits by category, Dec 2026', btn('New budget', 'primary', 'plus')),
             d(grid(2, 16), b('Necessary', 3120, 4500, 0), b('Want', 1480, 1600, 0), b('Savings', 900, 6000, 0), b('Investment', 458, 400, 0)))
    return ('app-budgets', '/budgets', 1280, 720, desktop('Budgets', 'Budgets', body, h=720))

def board_goals():
    use(LIGHT)
    def g(name, sub, cur, tot, tone):
        pct = cur / tot * 100
        return card(d('display:flex;justify-content:space-between;align-items:flex-start', d('display:flex;flex-direction:column;gap:2px', txt(name, 17, 600), muted(sub, 13)), badge(f"{pct:.0f}%", tone)),
                    progress(pct, K['primary'], 10), d('display:flex;justify-content:space-between', txt(f"${cur:,.2f}", 14, 500, K['fg'], NUM), muted(f"of ${tot:,.2f}", 13)), pad=20, gap=14)
    body = d('display:flex;flex-direction:column;gap:16px', page_header('Goals', 'Save for what comes next', btn('New goal', 'primary', 'plus')),
             d(grid(3, 16), g('Emergency fund', 'By June 2027', 28000, 60000, 'info'), g('Trip to Oaxaca', 'By April 2027', 9200, 12000, 'success'), g('New laptop', 'No date', 3000, 30000, 'neutral')))
    return ('app-goals', '/goals', 1280, 640, desktop('Goals', 'Goals', body, h=640))

def board_comparison():
    use(LIGHT)
    cats = ['Necessary', 'Want', 'Savings', 'Investment']
    a = [3300, 1100, 800, 400]; b = [3120, 1480, 900, 458]
    mx = 3600
    cols = ''
    for n, x, y in zip(cats, a, b):
        cols += d('flex:1;display:flex;flex-direction:column;align-items:center;gap:8px', d('display:flex;align-items:flex-end;gap:5px;height:190px', d(f"width:26px;height:{x/mx*190:.0f}px;background:{K['seq'][2]};border-radius:4px 4px 0 0"), d(f"width:26px;height:{y/mx*190:.0f}px;background:{K['ch'][0]};border-radius:4px 4px 0 0")), muted(n, 12.5))
    chart = card(d('display:flex;gap:16px', d('display:flex;gap:6px;align-items:center', f"<span style='width:10px;height:10px;border-radius:3px;background:{K['seq'][2]}'></span>", muted('Nov 2026')), d('display:flex;gap:6px;align-items:center', f"<span style='width:10px;height:10px;border-radius:3px;background:{K['ch'][0]}'></span>", muted('Dec 2026'))),
                 d('display:flex;gap:10px;align-items:flex-end;padding-top:6px', cols), title='Spending by category', style='grid-column:span 7')
    t = card(tbl(['Category', 'Nov', 'Dec', 'Change'], [[txt(n, 14, 500), txt(f"${x:,.0f}", 14, 400, K['fg'], NUM), txt(f"${y:,.0f}", 14, 400, K['fg'], NUM), trend(abs(round((y - x) / x * 100)), y >= x, neutral=True)] for n, x, y in zip(cats, a, b)], ['1fr', '1fr', '1fr', '1fr'], ['left', 'right', 'right', 'right']),
             title='In numbers', style='grid-column:span 5')
    body = d('display:flex;flex-direction:column;gap:16px', page_header('Comparison', 'This month vs last month', field('', 'Nov 2026 vs Dec 2026', icon='cal', select=True, w='240px')), d(grid(12, 16), chart, t))
    return ('app-comparison', '/comparison', 1280, 700, desktop('Comparison', 'Comparison', body, h=700))

def board_exports():
    use(LIGHT)
    form = card(h2('New export'), segmented(['CSV', 'Excel (.xlsx)'], 1, '260px'), d(grid(2, 14), field('From', '01 Jan 2026', icon='cal'), field('To', '31 Dec 2026', icon='cal')),
                d('display:flex;flex-direction:column;gap:10px', *[d(f"display:flex;align-items:center;gap:10px;font-size:14px;color:{K['fg']}", d(f"width:18px;height:18px;border-radius:5px;background:{K['primary']};display:flex;align-items:center;justify-content:center", ic('check', 13, K['primaryFg'], 3)), s) for s in ['Transactions', 'Investment trades', 'Categories and custodians']]),
                d('display:flex;justify-content:flex-end', btn('Export', 'primary', 'download')), pad=22)
    hist = card(h2('Recent downloads'), tbl(['File', 'Date', ''], [[d('display:flex;gap:10px;align-items:center', ic('file', 18, K['mutedFg']), txt('spendly-2026.xlsx', 14, 500)), muted('01 Dec', 14), btn('Download', 'outline', 'download', size='sm')], [d('display:flex;gap:10px;align-items:center', ic('file', 18, K['mutedFg']), txt('transactions-nov.csv', 14, 500)), muted('01 Nov', 14), btn('Download', 'outline', 'download', size='sm')]], ['1.5fr', '1fr', '140px'], ['left', 'left', 'right']), pad=22)
    body = d('display:flex;flex-direction:column;gap:16px', page_header('Export', 'Take your data with you anytime'), d('display:grid;grid-template-columns:minmax(0,520px) minmax(0,1fr);gap:20px', form, hist))
    return ('app-exports', '/exports', 1280, 640, desktop('Export', 'Export', body, h=640))

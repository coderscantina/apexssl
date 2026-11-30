import { execFileSync } from 'node:child_process'
import { mkdirSync } from 'node:fs'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'

import { expect, type Page, test } from '@playwright/test'

import { pathOf, personWithDevice, sideways } from './support'

/**
 * The redirect screens end to end: an admin adds a domain and sees its records, adds rules,
 * tries a link, edits in the grid, imports a CSV, and a viewer can't change anything. DNS can't
 * pass here, so the domain stays waiting for its records.
 *
 * The identity journey uses up the admin invite `scripts/e2e.sh` creates, so this one makes its
 * own with `apexssl invite --admin`, on the data directory the script exports.
 */
const root = fileURLToPath(new URL('../../..', import.meta.url))
const apexssl = join(process.env.CARGO_TARGET_DIR ?? join(root, 'target'), 'debug', 'apexssl')

test.skip(!process.env.APEXSSL_DATA_DIR, 'Run through scripts/e2e.sh, which starts a server on a fresh data directory.')

const adminInvite = () => execFileSync(apexssl, ['invite', '--admin'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] }).trim()

const widths = [
  { width: 1440, height: 900 },
  { width: 1024, height: 800 },
  { width: 768, height: 1000 },
  { width: 390, height: 844 },
] as const

/**
 * Checks a screen for horizontal overflow in dark and light at every reviewed width, and with
 * APEXSSL_E2E_SHOTS set saves each as `redirect-<name>-<scheme>-<width>.png`. Leaves the page
 * at 1440 px in dark.
 */
async function lookAt(page: Page, name: string): Promise<void> {
  const dir = process.env.APEXSSL_E2E_SHOTS
  if (dir) mkdirSync(dir, { recursive: true })
  // A sheet slides in for half a second; look at it once it has arrived.
  await page.evaluate(() =>
    Promise.all(document.getAnimations().map((animation) => animation.finished.catch(() => undefined)))
  )
  for (const colorScheme of ['dark', 'light'] as const) {
    await page.emulateMedia({ colorScheme })
    for (const size of widths) {
      await page.setViewportSize(size)
      await page.waitForTimeout(150)
      const { overflow, past } = await sideways(page)
      expect(overflow, `${name} scrolls sideways at ${size.width} px in ${colorScheme}: ${past}`).toBeLessThanOrEqual(0)
      if (dir) await page.screenshot({ path: join(dir, `redirect-${name}-${colorScheme}-${size.width}.png`), fullPage: true })
    }
  }
  await page.emulateMedia({ colorScheme: 'dark' })
  await page.setViewportSize(widths[0])
}

const csv = [
  'type,source,target,status,keep_path,keep_query,enabled',
  'exact,/wien,https://www.northwind.example/standorte/wien-neu,301,false,false,true',
  'prefix,/blog/*,https://www.northwind.example/magazin/*,301,true,false,true',
  'regex,^/p/(\\d+)$,https://www.northwind.example/produkt?id=$1,301,false,false,true',
  'regex,^/alt/(.*)$,https://www.northwind.example/$1,302,false,true,true',
  '',
].join('\n')

test('add a domain, see its records, maintain its rules, and a viewer only reads', async ({ browser }) => {
  const admin = await personWithDevice(browser)
  let domainPath = ''
  let viewerInvite = ''

  await test.step('an admin signs up and creates a project', async () => {
    await admin.goto(pathOf(adminInvite()))
    await admin.getByLabel('Your name').fill('Rita Redirect')
    await admin.getByLabel('Your email').fill('rita@example.test')
    await admin.getByRole('button', { name: 'Create passkey and join' }).click()
    await expect(admin).toHaveURL('/')
    await admin.goto('/settings/projects')
    await admin.getByRole('button', { name: 'New project' }).click()
    await admin.getByLabel('Name').fill('Northwind')
    await admin.getByRole('button', { name: 'Create project' }).click()
    await expect(admin.getByTestId('project-picker')).toHaveText(/Northwind/)
  })

  await test.step('home asks for the first domain', async () => {
    await admin.goto('/')
    await expect(admin.getByRole('heading', { name: 'Add your first domain' })).toBeVisible()
    await lookAt(admin, 'home-empty')
  })

  await test.step('adds a domain from home', async () => {
    await admin.getByLabel('Domain').fill('northwind.test')
    await admin.getByRole('button', { name: 'Add', exact: true }).click()
    await expect(admin.getByRole('heading', { name: 'Add a domain' })).toBeVisible()
    await expect(admin.getByLabel('Domain')).toHaveValue('northwind.test')
    await admin.getByLabel('Send visitors to').fill('https://www.northwind.example/')
    await lookAt(admin, 'add-domain')
    await admin.getByRole('button', { name: 'Add the domain' }).click()
    await expect(admin).toHaveURL(/\/domains\/[0-9a-f-]{36}$/)
    domainPath = new URL(admin.url()).pathname
  })

  await test.step('confirms the server address and sees the records to set', async () => {
    const address = admin.getByTestId('server-address')
    await expect(address).toBeVisible()
    const use = address.getByRole('button', { name: /^Use / })
    if (await use.isVisible()) await use.click()
    else {
      await address.getByLabel('Public IPv4 address').fill('203.0.113.10')
      await address.getByRole('button', { name: 'Save address' }).click()
    }
    await expect(admin.getByRole('heading', { name: 'Point northwind.test here' })).toBeVisible()
    await expect(admin.getByTestId('live-check')).toContainText(/Waiting for \d of \d records/)
    await expect(admin.getByTestId('dns-record').first()).toContainText('Add this record')
    await expect(admin.getByTestId('dns-value').first()).not.toBeEmpty()
    await expect(admin.getByRole('button', { name: 'Copy as a message' })).toBeVisible()
    await admin.getByRole('button', { name: 'Check now' }).click()
    await expect(admin.getByTestId('live-check')).toBeVisible()
    await lookAt(admin, 'onboarding')
  })

  await test.step('home and the domain list show the domain waiting for DNS', async () => {
    await admin.goto('/')
    await expect(admin.getByRole('heading', { name: 'One thing needs you' })).toBeVisible()
    await expect(admin.getByTestId('needs-you')).toContainText('Finish northwind.test')
    await expect(admin.getByTestId('domain-row')).toContainText('Needs a DNS change')
    await lookAt(admin, 'home')
    await admin.goto('/domains')
    await expect(admin.getByTestId('domain-row')).toHaveCount(1)
    await lookAt(admin, 'domains')
    await admin.goto(`${domainPath}/settings`)
    await expect(admin.getByRole('heading', { name: 'Settings for northwind.test' })).toBeVisible()
    await lookAt(admin, 'domain-settings')
  })

  await test.step('adds rules as sentences', async () => {
    await admin.goto(domainPath)
    await admin.getByRole('link', { name: 'Rules' }).first().click()
    await expect(admin.getByRole('heading', { name: 'northwind.test' })).toBeVisible()
    await expect(admin.getByText('No rules yet')).toBeVisible()

    await admin.getByRole('button', { name: 'Add a rule' }).click()
    const sheet = admin.getByRole('dialog')
    await sheet.getByLabel('When someone opens').fill('/wien')
    await sheet.getByLabel('Send them to').fill('https://www.northwind.example/standorte/wien')
    await sheet.getByRole('button', { name: 'Save rule' }).click()
    await expect(sheet).toBeHidden()

    await admin.getByRole('button', { name: 'Add a rule' }).click()
    await sheet.getByRole('radio', { name: 'Whole sections' }).click()
    await sheet.getByLabel('When a link starts with').fill('/blog/')
    await sheet.getByLabel('Send them to').fill('https://www.northwind.example/magazin/')
    await sheet.getByText('Keep the rest of the link').click()
    await sheet.getByRole('button', { name: 'Save rule' }).click()
    await expect(sheet).toBeHidden()

    await admin.getByRole('button', { name: 'Add a rule' }).click()
    await sheet.getByLabel('When someone opens').fill('/wien/')
    await sheet.getByLabel('Send them to').fill('https://www.northwind.example/x')
    await sheet.getByRole('button', { name: 'Save rule' }).click()
    await expect(sheet.getByRole('alert')).toContainText('There is already a rule for this link.')
    await admin.keyboard.press('Escape')

    const rows = admin.getByTestId('rule-row')
    await expect(rows).toHaveCount(2)
    await expect(rows.filter({ hasText: '/wien' })).toContainText(
      'When someone opens /wien, send them to www.northwind.example/standorte/wien'
    )
    await expect(rows.filter({ hasText: '/blog/' })).toContainText('and keep the rest of the link')
  })

  await test.step('tries a link on its own page', async () => {
    await lookAt(admin, 'rules')
    const rulesUrl = admin.url()
    await admin.getByRole('button', { name: 'More' }).click()
    await admin.getByRole('menuitem', { name: 'Try a link' }).click()
    await expect(admin).toHaveURL(/\/try\//)
    await admin.getByLabel('Try a link').fill('northwind.test/wien?utm_source=news')
    await expect(admin.getByTestId('tester-location')).toContainText('Goes to www.northwind.example/standorte/wien')
    await expect(admin.getByTestId('tester-reason')).toContainText('Permanently, by the rule for /wien.')
    await expect(admin.getByTestId('tester-reason')).toContainText('The query ?utm_source=news is left off.')
    await expect(admin.getByTestId('tester-rule')).toContainText('When someone opens /wien')
    await expect(admin.getByRole('button', { name: 'Change this rule' })).toBeVisible()

    await admin.getByLabel('Try a link').fill('/nowhere')
    await expect(admin.getByTestId('tester-rule')).toContainText('/nowhere goes to the default target.')
    await admin.getByRole('button', { name: 'Add a rule for it' }).click()
    await expect(admin.getByRole('dialog').getByLabel('When someone opens')).toHaveValue('/nowhere')
    await admin.keyboard.press('Escape')
    await lookAt(admin, 'try')
    await admin.goto(rulesUrl)
  })

  await test.step('edits in the grid and saves with Cmd+S', async () => {
    await admin.getByRole('radio', { name: 'Grid' }).click()
    await expect(admin).toHaveURL(/view=grid/)
    const grid = admin.getByTestId('rules-grid')
    const row = grid.getByTestId('grid-row').filter({ hasText: '/wien' })
    await row.getByRole('gridcell').nth(2).click()
    await admin.keyboard.press('Enter')
    await admin.keyboard.press('ControlOrMeta+a')
    await admin.keyboard.type('https://www.northwind.example/wien')
    await admin.keyboard.press('Enter')
    await expect(grid.getByTestId('unsaved-count')).toHaveText('1 unsaved change')
    await lookAt(admin, 'grid')
    await admin.keyboard.press('ControlOrMeta+s')
    await expect(grid.getByTestId('unsaved-count')).toHaveText('No unsaved changes')
    await expect(row).toContainText('www.northwind.example/wien')

    await admin.getByLabel('Find a rule').fill('wien')
    await grid.getByRole('button', { name: 'Add a row' }).click()
    await expect(grid.getByTestId('grid-row')).toHaveCount(2)
    await expect(grid.getByLabel('From')).toBeFocused()
    await admin.keyboard.type('/neu')
    await admin.keyboard.press('Enter')
    await expect(grid.getByTestId('grid-row').first()).toContainText('/neu')
    await grid.getByRole('button', { name: 'Discard' }).click()
    await expect(grid.getByTestId('unsaved-count')).toHaveText('No unsaved changes')
    await admin.getByLabel('Find a rule').fill('')
  })

  await test.step('imports a CSV after a dry run', async () => {
    await admin.getByRole('button', { name: 'More' }).click()
    await expect(admin.getByRole('menuitem', { name: 'Export CSV' })).toHaveAttribute(
      'href',
      /\/api\/v1\/domains\/[0-9a-f-]{36}\/rules\.csv$/
    )
    await admin.getByRole('menuitem', { name: 'Import CSV' }).click()
    const sheet = admin.getByRole('dialog')
    await sheet.getByTestId('import-file').setInputFiles({ name: 'rules.csv', mimeType: 'text/csv', buffer: Buffer.from(csv) })
    const counts = sheet.getByTestId('import-counts')
    await expect(counts).toContainText('2Added')
    await expect(counts).toContainText('1Changed')
    await expect(counts).toContainText('0Removed')
    await expect(sheet.getByTestId('import-changes')).toContainText('^/p/(\\d+)$')
    await lookAt(admin, 'import')
    await sheet.getByRole('button', { name: 'Import the changes' }).click()
    await expect(sheet.getByRole('status')).toContainText('Imported: 2 added, 1 changed, 0 removed.')
    await admin.keyboard.press('Escape')
    await expect(admin.getByTestId('rules-grid').getByTestId('grid-row')).toHaveCount(4)
  })

  await test.step('reorders the patterns by dragging', async () => {
    const grid = admin.getByTestId('rules-grid')
    const handles = grid.getByTestId('drag-handle')
    await expect(handles).toHaveCount(2)
    const first = grid.getByTestId('grid-row').filter({ hasText: '^/p/' })
    await handles.nth(1).dragTo(first)
    await expect(grid.getByTestId('unsaved-count')).toHaveText('1 unsaved change')
    await grid.getByRole('button', { name: 'Save' }).click()
    await expect(grid.getByTestId('unsaved-count')).toHaveText('No unsaved changes')
    await expect(grid.getByTestId('grid-row').filter({ hasText: '^/alt/' })).toContainText('1')
  })

  await test.step('invites a viewer', async () => {
    await admin.goto('/members')
    await admin.getByRole('button', { name: 'Invite someone' }).click()
    await admin.getByRole('radio', { name: /Viewer/ }).click()
    await admin.getByRole('button', { name: 'Create invite link' }).click()
    viewerInvite = (await admin.getByTestId('link-value').textContent())?.trim() ?? ''
    await admin.keyboard.press('Escape')
  })

  await test.step('the admin reads visits, searches, picks a project and opens the move', async () => {
    await admin.goto(domainPath)
    await admin.getByRole('link', { name: 'Visits' }).click()
    await expect(admin.getByRole('heading', { name: 'Visits to northwind.test' })).toBeVisible()
    await lookAt(admin, 'stats')

    await admin.goto('/settings/projects')
    await admin.getByRole('button', { name: 'New project' }).click()
    await admin.getByLabel('Name').fill('Fernhill')
    await admin.getByRole('button', { name: 'Create project' }).click()
    await expect(admin.getByRole('heading', { name: 'People in Fernhill' })).toBeVisible()

    await admin.getByTestId('search-open').click()
    await admin.getByPlaceholder('Jump to a domain, rule, project or person').fill('northw')
    await expect(admin.getByRole('option').first()).toContainText('northwind.test')
    await lookAt(admin, 'search')
    await admin.keyboard.press('Escape')

    await admin.getByTestId('project-picker').click()
    await expect(admin.getByTestId('project-picker-menu')).toContainText('Fernhill')
    await lookAt(admin, 'picker')
    await admin.keyboard.press('Escape')

    await admin.goto(`${domainPath}/settings`)
    await admin.getByTestId('move-open').click()
    await expect(admin.getByTestId('move-sheet')).toContainText('Fernhill')
    await lookAt(admin, 'move')
    await admin.keyboard.press('Escape')

    await admin.goto('/settings/instance')
    await expect(admin.getByRole('heading', { name: 'Instance activity' })).toBeVisible()
    await expect(admin.getByTestId('audit-row').first()).toBeVisible()
    await lookAt(admin, 'instance-activity')
  })

  await test.step('the viewer sees everything and changes nothing', async () => {
    const viewer = await personWithDevice(browser)
    await viewer.goto(pathOf(viewerInvite))
    await viewer.getByLabel('Your name').fill('Vera Viewer')
    await viewer.getByLabel('Your email').fill('vera@example.test')
    await viewer.getByRole('button', { name: 'Create passkey and join' }).click()
    await expect(viewer).toHaveURL('/')
    await expect(viewer.getByTestId('domain-row')).toContainText('northwind.test')

    await viewer.goto(`/rules/${domainPath.split('/').pop()}`)
    await expect(viewer.getByText('You see these rules. Only editors change them.')).toBeVisible()
    await expect(viewer.getByRole('button', { name: 'Add a rule' })).toHaveCount(0)
    await expect(viewer.getByRole('button', { name: 'Change' })).toHaveCount(0)
    await lookAt(viewer, 'rules-viewer')
    await viewer.goto(`/try/${domainPath.split('/').pop()}`)
    await viewer.getByLabel('Try a link').fill('/blog/2024/hello')
    await expect(viewer.getByTestId('tester-location')).toContainText('www.northwind.example/magazin/2024/hello')
    await expect(viewer.getByRole('button', { name: 'Change this rule' })).toHaveCount(0)
    await viewer.goto(`/rules/${domainPath.split('/').pop()}`)

    await viewer.getByRole('radio', { name: 'Grid' }).click()
    const grid = viewer.getByTestId('rules-grid')
    await expect(grid.getByRole('button', { name: 'Save' })).toHaveCount(0)
    await grid.getByTestId('grid-row').first().getByRole('gridcell').nth(1).click()
    await viewer.keyboard.press('Enter')
    await expect(grid.locator('input')).toHaveCount(0)

    await viewer.goto(`${domainPath}/settings`)
    await expect(viewer.getByText('Only editors change these settings.')).toBeVisible()
    await expect(viewer.getByLabel('Send links without a rule to')).toHaveAttribute('readonly', '')
    await expect(viewer.getByRole('button', { name: 'Remove' })).toHaveCount(0)
  })
})

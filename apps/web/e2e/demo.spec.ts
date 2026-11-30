import { expect, test } from '@playwright/test'

import { pathOf, personWithDevice } from './support'

/**
 * The README animation: an admin adds a domain, adds two rules and tries a link, at a pace a
 * reader can follow. Runs only when APEXSSL_E2E_DEMO names the directory for the video;
 * `scripts/readme-demo.sh` runs it and turns the video into `docs/media/demo.gif`.
 */
const dir = process.env.APEXSSL_E2E_DEMO
const adminInvite = process.env.APEXSSL_E2E_ADMIN_INVITE ?? ''
const size = { width: 1280, height: 800 }

test.skip(!dir || !adminInvite, 'Run through scripts/readme-demo.sh.')

test('demo: add a domain, add rules, try a link', async ({ browser }) => {
  const page = await personWithDevice(browser, {
    colorScheme: 'dark',
    viewport: size,
    recordVideo: { dir: dir ?? '', size },
  })
  const recording = Date.now()
  const type = (label: string, text: string) => page.getByLabel(label).pressSequentially(text, { delay: 45 })
  const pause = (ms = 1200) => page.waitForTimeout(ms)
  const settle = () =>
    page.evaluate(() => Promise.all(document.getAnimations().map((animation) => animation.finished.catch(() => undefined))))

  // Not part of the animation: the script cuts everything before the first domain.
  await page.goto(pathOf(adminInvite))
  await page.getByLabel('Your name').fill('Rita Redirect')
  await page.getByLabel('Your email').fill('rita@example.test')
  await page.getByRole('button', { name: 'Create passkey and join' }).click()
  await expect(page).toHaveURL('/')
  await page.goto('/settings/projects')
  await page.getByRole('button', { name: 'New project' }).click()
  await page.getByLabel('Name').fill('Northwind')
  await page.getByRole('button', { name: 'Create project' }).click()
  await expect(page.getByTestId('project-picker')).toHaveText(/Northwind/)
  await page.goto('/')
  await expect(page.getByRole('heading', { name: 'Add your first domain' })).toBeVisible()
  const start = Date.now()

  await pause(800)
  await type('Domain', 'northwind.test')
  await page.getByRole('button', { name: 'Add', exact: true }).click()
  await type('Send visitors to', 'https://www.northwind.example/')
  await pause(500)
  await page.getByRole('button', { name: 'Add the domain' }).click()

  const address = page.getByTestId('server-address')
  await expect(address).toBeVisible()
  const use = address.getByRole('button', { name: /^Use / })
  if (await use.isVisible()) await use.click()
  else {
    await address.getByLabel('Public IPv4 address').fill('203.0.113.10')
    await address.getByRole('button', { name: 'Save address' }).click()
  }
  await expect(page.getByRole('heading', { name: 'Point northwind.test here' })).toBeVisible()
  await pause(2200)

  await page.getByRole('link', { name: 'Rules' }).first().click()
  await page.getByRole('button', { name: 'Add a rule' }).click()
  await settle()
  const sheet = page.getByRole('dialog')
  await sheet.getByLabel('When someone opens').pressSequentially('/wien', { delay: 45 })
  await sheet.getByLabel('Send them to').pressSequentially('https://www.northwind.example/standorte/wien', { delay: 25 })
  await pause(500)
  await sheet.getByRole('button', { name: 'Save rule' }).click()
  await expect(sheet).toBeHidden()

  await page.getByRole('button', { name: 'Add a rule' }).click()
  await settle()
  await sheet.getByRole('radio', { name: 'Whole sections' }).click()
  await sheet.getByLabel('When a link starts with').pressSequentially('/blog/', { delay: 45 })
  await sheet.getByLabel('Send them to').pressSequentially('https://www.northwind.example/magazin/', { delay: 25 })
  await sheet.getByText('Keep the rest of the link').click()
  await pause(500)
  await sheet.getByRole('button', { name: 'Save rule' }).click()
  await expect(sheet).toBeHidden()
  await pause(800)

  await page.getByRole('link', { name: 'Test', exact: true }).first().click()
  await settle()
  await type('Try a link', 'northwind.test/blog/2024/hello')
  await expect(page.getByTestId('tester-location')).toContainText('www.northwind.example/magazin/2024/hello')
  await pause(2500)
  await page.getByLabel('Try a link').fill('')
  await type('Try a link', 'northwind.test/wien?utm_source=news')
  await expect(page.getByTestId('tester-location')).toContainText('Goes to www.northwind.example/standorte/wien')
  await pause(3000)

  const video = page.video()
  await page.context().close()
  // The script reads where the animation starts from this line.
  console.log(`apexssl-demo ${await video?.path()} ${(start - recording) / 1000}`)
})

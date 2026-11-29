import { expect, test } from '@playwright/test'

import { lookAt, pathOf, personWithDevice } from './support'

const adminInvite = process.env.APEXSSL_E2E_ADMIN_INVITE ?? ''

test.skip(!adminInvite, 'Run through scripts/e2e.sh, which creates the first admin invite.')

test('invite, sign-in, members, tokens, activity and recovery', async ({ browser }) => {
  const admin = await personWithDevice(browser)
  let editorInvite = ''
  let recoveryLink = ''

  await test.step('the first admin accepts the host invite', async () => {
    await admin.goto(pathOf(adminInvite))
    await expect(admin.getByRole('heading', { name: 'Set up ApexSSL' })).toBeVisible()
    await expect(admin.getByText('You join as an admin')).toBeVisible()
    await lookAt(admin, 'invite-admin')
    await admin.getByLabel('Your name').fill('Ada Admin')
    await admin.getByLabel('Your email').fill('ada@example.test')
    await admin.getByRole('button', { name: 'Create passkey and join' }).click()
    await expect(admin).toHaveURL('/')
  })

  await test.step('a used invite says so', async () => {
    const other = await browser.newPage()
    await other.goto(pathOf(adminInvite))
    await expect(other.getByRole('heading', { name: "This invite doesn't work" })).toBeVisible()
    await expect(other.getByText('This link was already used.')).toBeVisible()
    await other.close()
  })

  await test.step('signs out and back in', async () => {
    await admin.getByTestId('account-menu').click()
    await admin.getByRole('menuitem', { name: 'Sign out' }).click()
    await expect(admin.getByRole('heading', { name: 'Sign in to ApexSSL' })).toBeVisible()
    await lookAt(admin, 'sign-in')
    await admin.goto('/members')
    await expect(admin).toHaveURL('/sign-in?next=/members')
    await admin.getByRole('button', { name: 'Sign in with a passkey' }).click()
    await expect(admin).toHaveURL('/members')
    await expect(admin.getByRole('heading', { name: 'Pick a project' })).toBeVisible()
  })

  await test.step('creates a project', async () => {
    await admin.goto('/settings/projects')
    await admin.getByRole('button', { name: 'New project' }).click()
    await admin.getByLabel('Name').fill('Gesundheitshaus')
    await admin.getByRole('button', { name: 'Create project' }).click()
    await expect(admin.getByRole('heading', { name: 'People in Gesundheitshaus' })).toBeVisible()
    await expect(admin.getByTestId('project-picker')).toHaveText(/Gesundheitshaus/)
  })

  await test.step('invites an editor', async () => {
    await admin.getByRole('button', { name: 'Invite someone' }).click()
    await admin.getByRole('radio', { name: /Editor/ }).click()
    await admin.getByLabel('Their email').fill('eddie@example.test')
    await admin.getByRole('button', { name: 'Create invite link' }).click()
    const link = admin.getByTestId('link-value')
    await expect(link).toContainText('/invite#')
    editorInvite = (await link.textContent())?.trim() ?? ''
    await expect(admin.getByText('Works once, for 7 days.')).toBeVisible()
    await lookAt(admin, 'invite-sheet')
    await admin.keyboard.press('Escape')
    await expect(admin.getByTestId('invite-row')).toContainText('eddie@example.test')
  })

  const editor = await personWithDevice(browser)

  await test.step('the editor joins from a fresh browser', async () => {
    await editor.goto(pathOf(editorInvite))
    await expect(editor.getByRole('heading', { name: 'Join Gesundheitshaus' })).toBeVisible()
    await expect(editor.getByText('Ada Admin invited you to')).toBeVisible()
    await expect(editor.getByLabel('Your email')).toHaveValue('eddie@example.test')
    await lookAt(editor, 'invite-project')
    await editor.getByLabel('Your name').fill('Eddie Editor')
    await editor.getByRole('button', { name: 'Create passkey and join' }).click()
    await expect(editor).toHaveURL('/')
    await expect(editor.getByTestId('project-picker')).toHaveText(/Gesundheitshaus/)
  })

  await test.step('the editor cannot open Members', async () => {
    const main = editor.getByRole('navigation', { name: 'Main' })
    await expect(main.getByRole('link', { name: 'Domains' })).toBeVisible()
    await expect(main.getByRole('link', { name: 'Members' })).toHaveCount(0)
    await editor.goto('/members')
    await expect(editor.getByText('Only owners see the people here')).toBeVisible()
    await lookAt(editor, 'members-refused')
    await editor.goto('/settings/users')
    await expect(editor).toHaveURL('/')
  })

  await test.step('the admin sees the editor and the activity', async () => {
    await admin.goto('/members')
    const row = admin.getByTestId('member-row').filter({ hasText: 'Eddie Editor' })
    await expect(row.getByRole('combobox')).toHaveText(/Editor/)
    await expect(admin.getByTestId('invite-row')).toHaveCount(0)
    await lookAt(admin, 'members')
    await admin.goto('/settings/activity')
    await expect(admin.getByTestId('audit-row').first()).toContainText('joined: eddie@example.test')
    await lookAt(admin, 'activity')
  })

  await test.step('creates and revokes an API token', async () => {
    await admin.goto('/settings/tokens')
    await admin.getByRole('button', { name: 'Create a token' }).click()
    await admin.getByLabel('Name').fill('Deploy script')
    await admin.getByRole('radio', { name: /Viewer/ }).click()
    await admin.getByRole('dialog').getByRole('button', { name: 'Create a token' }).click()
    await expect(admin.getByTestId('link-value')).toHaveText(/^\s*apx_[A-Za-z0-9_-]{43}\s*$/)
    await admin.getByRole('button', { name: 'Done' }).click()
    const row = admin.getByTestId('token-row').filter({ hasText: 'Deploy script' })
    await expect(row).toContainText('Never used')
    await lookAt(admin, 'tokens')
    await row.getByRole('button', { name: 'Revoke' }).click()
    await admin.getByRole('dialog').getByRole('button', { name: 'Revoke' }).click()
    await expect(admin.getByText('No tokens yet')).toBeVisible()
  })

  await test.step('issues a recovery link for the editor', async () => {
    await admin.goto('/settings/projects')
    await expect(admin.getByTestId('project-row')).toContainText('Gesundheitshaus')
    await lookAt(admin, 'projects')
    await admin.goto('/settings/users')
    await admin.getByRole('button', { name: 'Actions for Eddie Editor' }).click()
    await admin.getByRole('menuitem', { name: 'Issue recovery link' }).click()
    const link = admin.getByTestId('link-value')
    await expect(link).toContainText('/recover#')
    recoveryLink = (await link.textContent())?.trim() ?? ''
    await lookAt(admin, 'recovery-link')
    await admin.keyboard.press('Escape')
    await lookAt(admin, 'users')
  })

  await test.step('the editor recovers on a new device', async () => {
    const newDevice = await personWithDevice(browser)
    await newDevice.goto(pathOf(recoveryLink))
    await expect(newDevice.getByRole('heading', { name: 'Get back into ApexSSL' })).toBeVisible()
    await expect(newDevice.getByText('eddie@example.test')).toBeVisible()
    await lookAt(newDevice, 'recover')
    await newDevice.getByRole('button', { name: 'Create a new passkey' }).click()
    await expect(newDevice).toHaveURL('/account')
    await expect(newDevice.getByTestId('passkey-row')).toHaveCount(2)
    await lookAt(newDevice, 'account')
    await newDevice.getByTestId('passkey-row').first().getByRole('button', { name: 'Remove' }).click()
    await newDevice.getByRole('dialog').getByRole('button', { name: 'Remove' }).click()
    await expect(newDevice.getByTestId('passkey-row')).toHaveCount(1)
    await expect(newDevice.getByText('Your only passkey.')).toBeVisible()
  })

  await test.step('the admin renames a passkey and picks an appearance', async () => {
    await admin.goto('/account')
    await expect(admin.getByText('Your only passkey.')).toBeVisible()
    await admin.getByRole('button', { name: 'Add a passkey' }).click()
    await expect(admin.getByText('This device already holds a passkey for your account.')).toBeVisible()
    const row = admin.getByTestId('passkey-row')
    await row.getByRole('button', { name: 'Rename' }).click()
    await row.getByLabel('Passkey name').fill('Work laptop')
    await row.getByLabel('Passkey name').press('Enter')
    await expect(row).toContainText('Work laptop')
    await admin.goto('/account/appearance')
    await admin.getByRole('radio', { name: 'Mint' }).click()
    await expect(admin.locator('html')).toHaveAttribute('data-accent', 'mint')
    await admin.reload()
    await expect(admin.locator('html')).toHaveAttribute('data-accent', 'mint')
    await admin.getByRole('radio', { name: 'Fuchsia' }).click()
    await lookAt(admin, 'appearance')
  })
})

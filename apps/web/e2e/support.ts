import { mkdirSync } from 'node:fs'
import { join } from 'node:path'

import { type Browser, type BrowserContextOptions, expect, type Page } from '@playwright/test'

/**
 * A page with its own virtual passkey authenticator, like a person with their own device. Uses
 * Chrome's WebAuthn domain over CDP: resident keys and user verification, answered at once.
 */
export async function personWithDevice(browser: Browser, options?: BrowserContextOptions): Promise<Page> {
  const context = await browser.newContext(options)
  const page = await context.newPage()
  const cdp = await context.newCDPSession(page)
  await cdp.send('WebAuthn.enable')
  await cdp.send('WebAuthn.addVirtualAuthenticator', {
    options: {
      protocol: 'ctap2',
      transport: 'internal',
      hasResidentKey: true,
      hasUserVerification: true,
      isUserVerified: true,
      automaticPresenceSimulation: true,
    },
  })
  return page
}

/** An invite or recovery link from the e2e environment or a page, as a path on this origin. */
export const pathOf = (link: string): string => {
  const url = new URL(link)
  return `${url.pathname}${url.hash}`
}

/**
 * How far the page scrolls sideways, and the innermost elements that reach past the right edge,
 * so a failing check says what to fix.
 */
export async function sideways(page: Page): Promise<{ overflow: number; past: string }> {
  return page.evaluate(() => {
    const edge = window.innerWidth
    const past = [...document.querySelectorAll('body *')]
      .filter((el) => el.getBoundingClientRect().right > edge + 0.5)
      .filter((el, _, all) => !all.some((other) => other !== el && el.contains(other)))
      .slice(0, 3)
      .map((el) => {
        const text = el.textContent?.trim().slice(0, 40) ?? ''
        return `<${el.tagName.toLowerCase()} class="${el.getAttribute('class') ?? ''}"> "${text}" right ${Math.round(el.getBoundingClientRect().right)}`
      })
    return { overflow: document.documentElement.scrollWidth - edge, past: past.join('; ') || 'nothing found' }
  })
}

const widths = [
  { width: 1440, height: 900 },
  { width: 1024, height: 800 },
  { width: 768, height: 1000 },
  { width: 390, height: 844 },
] as const

/**
 * Checks a screen for horizontal overflow in dark and light at every reviewed width, and with
 * APEXSSL_E2E_SHOTS set saves each as `identity-<name>-<scheme>-<width>.png` there. Leaves the
 * page at 1440 px in dark.
 */
export async function lookAt(page: Page, name: string): Promise<void> {
  const dir = process.env.APEXSSL_E2E_SHOTS
  if (dir) mkdirSync(dir, { recursive: true })
  for (const colorScheme of ['dark', 'light'] as const) {
    await page.emulateMedia({ colorScheme })
    for (const size of widths) {
      await page.setViewportSize(size)
      await page.waitForTimeout(150)
      const { overflow, past } = await sideways(page)
      expect(overflow, `${name} scrolls sideways at ${size.width} px in ${colorScheme}: ${past}`).toBeLessThanOrEqual(0)
      if (dir) await page.screenshot({ path: join(dir, `identity-${name}-${colorScheme}-${size.width}.png`), fullPage: true })
    }
  }
  await page.emulateMedia({ colorScheme: 'dark' })
  await page.setViewportSize(widths[0])
}

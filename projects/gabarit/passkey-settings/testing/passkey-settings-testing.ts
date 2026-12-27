import { type Provider } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { By } from '@angular/platform-browser'
import type { Mock } from 'vitest'
import { Button } from '../../button/button'
import { ConfirmDangerModal } from '../../confirm-danger-modal/confirm-danger-modal'
import { type PasskeySettingsLabels } from '../../auth/auth-labels'
import { AUTH_PORT, type AuthConfig } from '../../auth/ports/auth.port'
import { MFA_PORT, type MfaStatus, type Passkey } from '../../auth/ports/mfa.port'
import { MfaSettingsState } from '../../auth/shared/mfa-settings-state'
import {
  type FakeAuthPort,
  type FakeMfaPort,
  type FakePortController,
  fakeAuthPort,
  fakeMfaPort,
} from '../../auth/testing/fake-ports'
import {
  CREATION_OPTIONS,
  fakeAttestation,
  stubPasskeyBrowser,
} from '../../auth/testing/webauthn-testing'
import { PasskeySettings } from '../passkey-settings'

export const WRONG_PASSWORD = { error: 'current password is incorrect' }

export const AVAILABLE: AuthConfig = { registrationEnabled: false, passkeysAvailable: true }

export const text = (el: Element | null | undefined) => el?.textContent?.replace(/\s+/g, ' ').trim()

const settle = () => new Promise<void>((resolve) => setTimeout(resolve, 10))

export const HOUR = 60 * 60 * 1000

export const DAY = 24 * HOUR

export const ago = (ms: number) => new Date(Date.now() - ms).toISOString()

export const MACBOOK: Passkey = {
  id: 'p1',
  name: 'MacBook Touch ID',
  createdAt: '2025-03-12T09:30:00Z',
  lastUsedAt: ago(2 * HOUR),
}

export const YUBIKEY: Passkey = {
  id: 'p2',
  name: 'YubiKey',
  createdAt: ago(3 * DAY),
  lastUsedAt: null,
}

export const withKeys = (...passkeys: Passkey[]): MfaStatus => ({
  totpEnabled: true,
  backupCodesRemaining: 8,
  passkeys,
})

export const KEYS_ONLY = (...passkeys: Passkey[]): MfaStatus => ({
  totpEnabled: false,
  backupCodesRemaining: 10,
  passkeys,
})

export const FRENCH_DATES: Partial<PasskeySettingsLabels> = {
  added: (absolute) => (absolute ? 'Ajoutée le' : 'Ajoutée'),
  lastUsed: (absolute) => (absolute ? 'Dernière utilisation le' : 'Dernière utilisation'),
  neverUsed: 'Jamais utilisée',
}

type CreateMock = Mock<(options?: unknown) => Promise<unknown>>

interface SetupOptions {
  authPort?: boolean
  labels?: Partial<PasskeySettingsLabels>
  locale?: string
  providers?: Provider[]
}

let restoreBrowser: (() => void) | null = null

export let createCredential: CreateMock

let controllers: FakePortController[] = []

export function browser(create: CreateMock | null = createCredential) {
  restoreBrowser?.()
  restoreBrowser = stubPasskeyBrowser(create ? { create, get: vi.fn() } : null)
}

export function setup(
  status: MfaStatus | 'failed' | 'pending' = withKeys(MACBOOK, YUBIKEY),
  config: AuthConfig | 'unreadable' = AVAILABLE,
  options: SetupOptions = {},
) {
  const mfa: FakeMfaPort = fakeMfaPort()
  const auth: FakeAuthPort | null = options.authPort === false ? null : fakeAuthPort()
  controllers = [mfa.calls, ...(auth ? [auth.calls] : [])]
  TestBed.configureTestingModule({
    providers: [
      { provide: MFA_PORT, useValue: mfa },
      ...(auth ? [{ provide: AUTH_PORT, useValue: auth }] : []),
      ...(options.providers ?? []),
    ],
  })
  const fixture = TestBed.createComponent(PasskeySettings)
  if (options.labels) {
    fixture.componentRef.setInput('labels', options.labels)
  }
  if (options.locale) {
    fixture.componentRef.setInput('locale', options.locale)
  }
  let revoked = 0
  fixture.componentInstance.sessionRevoked.subscribe(() => revoked++)
  fixture.detectChanges()
  const ctx = {
    fixture,
    component: fixture.componentInstance,
    mfa,
    auth,
    state: TestBed.inject(MfaSettingsState),
    el: fixture.nativeElement as HTMLElement,
    revoked: () => revoked,
    async refresh() {
      fixture.detectChanges()
      await fixture.whenStable()
      await settle()
      fixture.detectChanges()
    },
  }
  if (status === 'failed') {
    mfa.calls.expectOne('status').fail(500)
    if (auth) {
      expect(auth.calls.expectOne('authConfig').cancelled).toBe(true)
    }
  } else if (status !== 'pending') {
    mfa.calls.expectOne('status').flush(status)
    if (auth) {
      const read = auth.calls.expectOne('authConfig')
      if (config === 'unreadable') {
        read.fail(0)
      } else {
        read.flush(config)
      }
    }
  }
  fixture.detectChanges()
  return ctx
}

type Ctx = ReturnType<typeof setup>

export const button = (el: HTMLElement, label: string) =>
  Array.from(el.querySelectorAll<HTMLButtonElement>('button')).find((b) => text(b) === label)

export const buttons = (el: HTMLElement) =>
  Array.from(el.querySelectorAll<HTMLButtonElement>('button')).map((b) => text(b))

export const primary = (el: HTMLElement) =>
  Array.from(el.querySelectorAll<HTMLButtonElement>('button.gbt-button--primary'))

const fieldById = (el: HTMLElement, suffix: string) =>
  Array.from(el.querySelectorAll<HTMLInputElement>('input')).find((input) =>
    new RegExp(`^gbt-passkey-settings-\\d+-${suffix}$`).test(input.id),
  ) ?? null

export const nameField = (el: HTMLElement) => fieldById(el, 'name')

export const passwordField = (el: HTMLElement) => fieldById(el, 'password')

export const deleteField = (el: HTMLElement) => fieldById(el, 'delete-password')

export const fieldError = (el: HTMLElement) => text(el.querySelector('.gbt-input__error'))

export const alertText = (el: HTMLElement) => text(el.querySelector('gbt-alert [role="alert"]'))

export const rows = (el: HTMLElement) =>
  Array.from(el.querySelectorAll<HTMLElement>('.gbt-passkey-settings__row'))

export const row = (el: HTMLElement, id: string) =>
  el.querySelector<HTMLElement>(`[data-passkey-id="${id}"]`)!

export const names = (el: HTMLElement) =>
  rows(el).map((r) => text(r.querySelector('.gbt-passkey-settings__name')))

export const type = (input: HTMLInputElement, value: string) => {
  input.value = value
  input.dispatchEvent(new Event('input'))
}

export const submitButton = (ctx: Ctx) =>
  ctx.fixture.debugElement
    .queryAll(By.directive(Button))
    .find((b) => (b.componentInstance as Button).text() === 'Create the passkey')!
    .componentInstance as Button

export async function openAdd(ctx: Ctx, { name = '', password = 'hunter22' } = {}) {
  button(ctx.el, 'Add a passkey')!.click()
  await ctx.refresh()
  if (name) {
    type(nameField(ctx.el)!, name)
  }
  if (password) {
    type(passwordField(ctx.el)!, password)
  }
  await ctx.refresh()
}

export async function submitAdd(ctx: Ctx) {
  ctx.el.querySelector('form')!.dispatchEvent(new Event('submit'))
  await ctx.refresh()
}

export async function toPrompt(ctx: Ctx, options?: { name?: string; password?: string }) {
  await openAdd(ctx, options)
  await submitAdd(ctx)
  ctx.mfa.calls
    .expectOne('startPasskeyRegistration')
    .flush({ challengeId: 'c1', publicKey: CREATION_OPTIONS })
  await ctx.refresh()
}

export async function openDelete(ctx: Ctx, id: string, password = 'hunter22') {
  ;(row(ctx.el, id).querySelector('[data-opener="delete"] button') as HTMLButtonElement).click()
  await ctx.refresh()
  if (password) {
    type(deleteField(ctx.el)!, password)
  }
  await ctx.refresh()
}

export async function submitDelete(ctx: Ctx) {
  ctx.el.querySelector('form')!.dispatchEvent(new Event('submit'))
  await ctx.refresh()
}

export const dialog = (ctx: Ctx) =>
  ctx.fixture.debugElement.query(By.directive(ConfirmDangerModal))?.componentInstance as
    ConfirmDangerModal | undefined

export function stubBrowserAroundEach(): void {
  beforeEach(() => {
    createCredential = vi
      .fn<(options?: unknown) => Promise<unknown>>()
      .mockResolvedValue(fakeAttestation())
    browser()
  })
  afterEach(() => {
    restoreBrowser?.()
    restoreBrowser = null
    try {
      for (const calls of controllers) {
        calls.verify()
      }
    } finally {
      controllers = []
      TestBed.resetTestingModule()
    }
  })
}

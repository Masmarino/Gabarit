import { TestBed } from '@angular/core/testing'
import { By } from '@angular/platform-browser'
import { Button } from '../../button/button'
import { ConfirmDangerModal } from '../../confirm-danger-modal/confirm-danger-modal'
import { type AuthLabels, type MfaSettingsLabels, provideAuthLabels } from '../../auth/auth-labels'
import { MFA_PORT, type Passkey } from '../../auth/ports/mfa.port'
import { MfaSettingsState } from '../../auth/shared/mfa-settings-state'
import { type FakeMfaPort, fakeMfaPort, fakeQrRenderer } from '../../auth/testing/fake-ports'
import { TOTP_QR_RENDERER, type TotpQrRenderer } from '../../mfa-enrollment/totp-qr/totp-qr'
import { MfaSettings } from '../mfa-settings'

export const OTPAUTH = 'otpauth://totp/Acme:admin?secret=JBSWY3DPEHPK3PXP&issuer=Acme'

export const CODES = Array.from(
  { length: 10 },
  (_, i) => `${String(i).repeat(8)}abcdef01${'2'.repeat(8)}${'f'.repeat(8)}`,
)

export const NEW_CODES = CODES.map((code) => code.split('').reverse().join(''))

export const WRONG_PASSWORD = { error: 'current password is incorrect' }

export const INVALID_CODE = { error: 'invalid code' }

export const PASSKEY: Passkey = {
  id: 'p1',
  name: 'MacBook',
  createdAt: '2026-09-01T10:00:00Z',
  lastUsedAt: null,
}

export const TOO_MANY_ATTEMPTS = 'Too many attempts, try again in a few minutes'

export const text = (el: Element | null | undefined) => el?.textContent?.replace(/\s+/g, ' ').trim()

const settle = () => new Promise<void>((resolve) => setTimeout(resolve, 10))

export interface SetupStatus {
  totpEnabled: boolean
  backupCodesRemaining: number
  passkeys?: Passkey[]
}

interface SetupOptions {
  labels?: Partial<MfaSettingsLabels>
  provided?: AuthLabels
  lowCodesThreshold?: number
}

export let port: FakeMfaPort | undefined

export function setup(
  status: SetupStatus | 'failed' | 'pending' = { totpEnabled: true, backupCodesRemaining: 8 },
  options: SetupOptions = {},
) {
  const mfa = fakeMfaPort()
  port = mfa
  const render = vi.fn<TotpQrRenderer>(fakeQrRenderer)
  TestBed.configureTestingModule({
    providers: [
      { provide: MFA_PORT, useValue: mfa },
      { provide: TOTP_QR_RENDERER, useValue: render },
      ...(options.provided ? [provideAuthLabels(options.provided)] : []),
    ],
  })
  const fixture = TestBed.createComponent(MfaSettings)
  if (options.labels) {
    fixture.componentRef.setInput('labels', options.labels)
  }
  if (options.lowCodesThreshold !== undefined) {
    fixture.componentRef.setInput('lowCodesThreshold', options.lowCodesThreshold)
  }
  let revoked = 0
  fixture.componentInstance.sessionRevoked.subscribe(() => revoked++)
  fixture.detectChanges()
  const ctx = {
    fixture,
    component: fixture.componentInstance,
    port: mfa,
    render,
    state: TestBed.inject(MfaSettingsState),
    el: fixture.nativeElement as HTMLElement,
    get revoked() {
      return revoked
    },
    async refresh() {
      fixture.detectChanges()
      await fixture.whenStable()
      await settle()
      fixture.detectChanges()
    },
  }
  if (status === 'failed') {
    mfa.calls.expectOne('status').fail(500)
  } else if (status !== 'pending') {
    mfa.calls.expectOne('status').flush({ passkeys: [], ...status })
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

export const password = (el: HTMLElement) =>
  el.querySelector<HTMLInputElement>('input[id^="gbt-mfa-settings-"][id$="-password"]')

export const codeField = (el: HTMLElement) =>
  el.querySelector<HTMLInputElement>('input[id^="gbt-mfa-settings-"][id$="-code"]')

export const fieldError = (el: HTMLElement) => text(el.querySelector('.gbt-input__error'))

export const anchor = (el: HTMLElement) => el.querySelector('[data-mfa-anchor]')

export const alertText = (el: HTMLElement) => text(el.querySelector('gbt-alert [role="alert"]'))

export const badge = (el: HTMLElement) => text(el.querySelector('gbt-badge'))

export const dialogOf = (ctx: Ctx) =>
  ctx.fixture.debugElement.query(By.directive(ConfirmDangerModal))
    .componentInstance as ConfirmDangerModal

export const submitButton = (ctx: Ctx, label: string) =>
  ctx.fixture.debugElement
    .queryAll(By.directive(Button))
    .find((b) => (b.componentInstance as Button).text() === label)!.componentInstance as Button

export const type = (input: HTMLInputElement, value: string) => {
  input.value = value
  input.dispatchEvent(new Event('input'))
}

export async function openPrompt(ctx: Ctx, opener: string, value = 'hunter22') {
  button(ctx.el, opener)!.click()
  await ctx.refresh()
  type(password(ctx.el)!, value)
  await ctx.refresh()
}

export async function submit(ctx: Ctx) {
  ctx.el.querySelector('form')!.dispatchEvent(new Event('submit'))
  await ctx.refresh()
}

export async function toScan(ctx: Ctx) {
  await openPrompt(ctx, 'Set up now')
  await submit(ctx)
  ctx.port.calls.expectOne('enroll').flush({ secret: 'JBSWY3DPEHPK3PXP', otpauthUrl: OTPAUTH })
  await ctx.refresh()
}

export async function toEnrolledCodes(ctx: Ctx) {
  await toScan(ctx)
  type(codeField(ctx.el)!, '123456')
  await ctx.refresh()
  await submit(ctx)
  ctx.port.calls.expectOne('confirm').flush({ backupCodes: CODES })
  await ctx.refresh()
}

export function verifyPortAfterEach(): void {
  afterEach(() => {
    port?.calls.verify()
    port = undefined
  })
}

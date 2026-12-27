import { Component, type Provider, signal } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { By } from '@angular/platform-browser'
import { Button } from '../../button/button'
import { type MfaEnrollmentLabels } from '../../auth/auth-labels'
import { AUTH_PORT } from '../../auth/ports/auth.port'
import { fakeAuthPort, fakeQrRenderer } from '../../auth/testing/fake-ports'
import { CREATION_OPTIONS, stubPasskeyBrowser } from '../../auth/testing/webauthn-testing'
import { TOTP_QR_RENDERER, type TotpQrRenderer } from '../totp-qr/totp-qr'
import { MfaEnrollment } from '../mfa-enrollment'

export const OTPAUTH = 'otpauth://totp/Acme:admin?secret=JBSWY3DPEHPK3PXP&issuer=Acme'

export const CODES = Array.from(
  { length: 10 },
  (_, i) => `${String(i).repeat(8)}abcdef01${'2'.repeat(8)}${'f'.repeat(8)}`,
)

export const settle = () => new Promise<void>((resolve) => setTimeout(resolve, 10))

@Component({
  imports: [MfaEnrollment],
  template: `<gbt-mfa-enrollment
    [mfaToken]="mfaToken()"
    [passkeysAvailable]="passkeysAvailable()"
    [labels]="labels()"
    (completed)="completed.push($event)"
    (cancelled)="cancelled.push(true)"
    (expired)="expired.push(true)"
  />`,
})
export class Host {
  mfaToken = signal('pending')
  passkeysAvailable = signal(false)
  labels = signal<Partial<MfaEnrollmentLabels>>({})
  completed: string[] = []
  cancelled: true[] = []
  expired: true[] = []
}

interface SetupOptions {
  render?: TotpQrRenderer
  labels?: Partial<MfaEnrollmentLabels>
  providers?: Provider[]
}

export function setup(passkeysAvailable = false, options: SetupOptions = {}) {
  const port = fakeAuthPort()
  const render = vi.fn<TotpQrRenderer>(options.render ?? fakeQrRenderer)
  TestBed.configureTestingModule({
    providers: [
      { provide: AUTH_PORT, useValue: port },
      { provide: TOTP_QR_RENDERER, useValue: render },
      ...(options.providers ?? []),
    ],
  })
  const fixture = TestBed.createComponent(Host)
  const host = fixture.componentInstance
  host.passkeysAvailable.set(passkeysAvailable)
  if (options.labels) {
    host.labels.set(options.labels)
  }
  fixture.detectChanges()
  return {
    fixture,
    component: fixture.debugElement.query(By.directive(MfaEnrollment))
      .componentInstance as MfaEnrollment,
    port,
    render,
    el: fixture.nativeElement as HTMLElement,
    completed: host.completed,
    cancelled: host.cancelled,
    expired: host.expired,
  }
}

type Ctx = ReturnType<typeof setup>

export const primary = (el: HTMLElement) =>
  Array.from(el.querySelectorAll<HTMLButtonElement>('button.gbt-button--primary'))

export const buttonByText = (el: HTMLElement, text: string) =>
  Array.from(el.querySelectorAll<HTMLButtonElement>('button')).find(
    (b) => b.textContent?.trim() === text,
  )!

export const buttonComponent = (ctx: Ctx, text: string) =>
  ctx.fixture.debugElement
    .queryAll(By.directive(Button))
    .map((d) => d.componentInstance as Button)
    .find((b) => b.text() === text)!

export const alertText = (el: HTMLElement) =>
  el.querySelector('gbt-alert [role="alert"], gbt-alert[role="alert"]')?.textContent?.trim()

export const field = (el: HTMLElement) =>
  el.querySelector<HTMLInputElement>('[id^="gbt-mfa-enrollment-"][id$="-code"]')!

export const EXPIRED = { error: 'invalid or expired token' }

export async function toScan(ctx: Ctx, begin = 'Get started') {
  buttonByText(ctx.el, begin).click()
  ctx.port.calls.expectOne('enrollTotp').flush({ secret: 'JBSWY3DPEHPK3PXP', otpauthUrl: OTPAUTH })
  ctx.fixture.detectChanges()
  await settle()
  ctx.fixture.detectChanges()
}

export async function toCodes(ctx: Ctx) {
  await toScan(ctx)
  ctx.component['code'].set('123456')
  ctx.fixture.detectChanges()
  buttonByText(ctx.el, 'Activate').click()
  ctx.port.calls.expectOne('confirmTotp').flush({ token: 'session-jwt', backupCodes: CODES })
  ctx.fixture.detectChanges()
  await ctx.fixture.whenStable()
  ctx.fixture.detectChanges()
}

export const CHALLENGE_ID = '7b1f7f2e-0000-4000-8000-000000000001'

let restoreBrowser: (() => void) | null = null

export const browser = (create?: () => Promise<unknown>) => {
  restoreBrowser?.()
  restoreBrowser = stubPasskeyBrowser(create ? { create, get: vi.fn() } : null)
}

export const buttons = (el: HTMLElement) =>
  Array.from(el.querySelectorAll<HTMLButtonElement>('button.gbt-button')).map(
    (b) =>
      `${b.classList.contains('gbt-button--primary') ? 'primary' : 'secondary'}:${b.textContent?.trim()}`,
  )

export const nameField = (el: HTMLElement) =>
  el.querySelector<HTMLInputElement>('[id^="gbt-mfa-enrollment-"][id$="-passkey-name"]')!

export const quiet = (el: HTMLElement) =>
  Array.from(el.querySelectorAll('gbt-alert')).map((a) => a.textContent?.trim())

export async function toPasskey(ctx: Ctx) {
  buttonByText(ctx.el, 'Use a passkey').click()
  ctx.fixture.detectChanges()
  await ctx.fixture.whenStable()
  ctx.fixture.detectChanges()
}

export async function create(ctx: Ctx) {
  ctx.component.createPasskey()
  ctx.port.calls
    .expectOne('startPasskeySetup')
    .flush({ challengeId: CHALLENGE_ID, publicKey: CREATION_OPTIONS })
  await settle()
  ctx.fixture.detectChanges()
}

export function restoreBrowserAfterEach(): void {
  afterEach(() => {
    restoreBrowser?.()
    restoreBrowser = null
  })
}

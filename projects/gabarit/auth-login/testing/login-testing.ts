import { Component, type Provider, type Type, signal } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { By } from '@angular/platform-browser'
import { Button } from '../../button/button'
import { type LoginLabels } from '../../auth/auth-labels'
import { AuthFooterLink } from '../../auth/auth-footer/auth-footer'
import { AUTH_PORT } from '../../auth/ports/auth.port'
import { TOTP_QR_RENDERER } from '../../mfa-enrollment/totp-qr/totp-qr'
import { type FakeAuthPort, fakeAuthPort, fakeQrRenderer } from '../../auth/testing/fake-ports'
import { REQUEST_OPTIONS, stubPasskeyBrowser } from '../../auth/testing/webauthn-testing'
import { AuthLogin } from '../login'

const LOGO = 'data:image/gif;base64,R0lGODlhAQABAAAAACw='

@Component({
  imports: [AuthLogin, Button, AuthFooterLink],
  template: `<gbt-auth-login [labels]="labels()" (loggedIn)="loggedIn = loggedIn + 1">
    <img auth-logo src="${LOGO}" alt="Acme" />
    <a gbtButton variant="link" gbtAuthFooterLink href="/register">Create an account</a>
  </gbt-auth-login>`,
})
export class Host {
  labels = signal<Partial<LoginLabels>>({})
  loggedIn = 0
}

@Component({
  imports: [AuthLogin],
  template: `<gbt-auth-login (loggedIn)="loggedIn = loggedIn + 1">
    <img auth-logo src="${LOGO}" alt="Acme" />
  </gbt-auth-login>`,
})
export class HostWithoutLink {
  labels = signal<Partial<LoginLabels>>({})
  loggedIn = 0
}

@Component({
  imports: [AuthLogin],
  template: `<gbt-auth-login>
    <img auth-logo src="${LOGO}" alt="Acme" />
    <p auth-notice class="notice">Your sessions were ended.</p>
  </gbt-auth-login>`,
})
export class HostWithNotice {
  labels = signal<Partial<LoginLabels>>({})
  loggedIn = 0
}

export function setup(
  options: { providers?: Provider[]; host?: Type<Host | HostWithoutLink | HostWithNotice> } = {},
) {
  const port: FakeAuthPort = fakeAuthPort()
  TestBed.configureTestingModule({
    providers: [
      { provide: AUTH_PORT, useValue: port },
      { provide: TOTP_QR_RENDERER, useValue: fakeQrRenderer },
      ...(options.providers ?? []),
    ],
  })
  const fixture = TestBed.createComponent<Host | HostWithoutLink | HostWithNotice>(
    options.host ?? Host,
  )
  fixture.detectChanges()
  const component = fixture.debugElement.query(By.directive(AuthLogin))
    .componentInstance as AuthLogin
  return {
    fixture,
    component,
    port,
    host: fixture.componentInstance,
    el: fixture.nativeElement as HTMLElement,
  }
}

export const submitButton = (el: HTMLElement) =>
  el.querySelector<HTMLButtonElement>('button[type="submit"]')!

export const submitComponent = (fixture: ReturnType<typeof setup>['fixture']) =>
  fixture.debugElement.query(By.css('gbt-button.gbt-auth-panel__submit'))
    .componentInstance as Button

export const settle = () => new Promise<void>((resolve) => setTimeout(resolve, 10))

export const alertText = (el: HTMLElement) =>
  el.querySelector('gbt-alert [role="alert"]')?.textContent?.trim()

export const codeField = (el: HTMLElement) =>
  el.querySelector<HTMLInputElement>('input[id^="gbt-login-"][id$="-mfa-code"]')!

export const backupField = (el: HTMLElement) =>
  el.querySelector<HTMLInputElement>('input[id^="gbt-login-"][id$="-mfa-backup-code"]')!

export const linkByText = (el: HTMLElement, text: string) =>
  Array.from(el.querySelectorAll<HTMLButtonElement>('button.gbt-button--link')).find(
    (b) => b.textContent?.trim() === text,
  )!

export async function toChallenge() {
  const ctx = setup()
  ctx.component.username.set('admin')
  ctx.component['password'].set('secret')
  ctx.component.submit()
  ctx.port.calls.expectOne('login').flush({
    token: null,
    mfaToken: 'pending',
    mfaSetupRequired: false,
    mfaHasTotp: true,
    mfaHasPasskey: false,
  })
  ctx.fixture.detectChanges()
  await ctx.fixture.whenStable()
  ctx.fixture.detectChanges()
  return ctx
}

export async function toEnrollment() {
  const ctx = setup()
  ctx.component.username.set('admin')
  ctx.component['password'].set('secret')
  ctx.component.submit()
  ctx.port.calls.expectOne('login').flush({
    token: null,
    mfaToken: 'pending',
    mfaSetupRequired: true,
    mfaHasTotp: false,
    mfaHasPasskey: false,
  })
  ctx.fixture.detectChanges()
  await ctx.fixture.whenStable()
  ctx.fixture.detectChanges()
  return ctx
}

export const CHALLENGE_ID = '7b1f7f2e-0000-4000-8000-000000000001'

export const UNSUPPORTED = 'This browser does not support passkeys. Use a backup code.'

export let restoreBrowser: (() => void) | null = null

export const browser = (get?: () => Promise<unknown>) => {
  restoreBrowser?.()
  restoreBrowser = stubPasskeyBrowser(get ? { get, create: vi.fn() } : null)
}

export async function toChallengeWith(
  factors: { totp: boolean; passkey: boolean },
  config?: { passkeysAvailable: boolean },
) {
  const ctx = setup()
  if (config) {
    ctx.port.calls.expectOne('authConfig').flush({ registrationEnabled: false, ...config })
  }
  ctx.component.username.set('admin')
  ctx.component['password'].set('secret')
  ctx.component.submit()
  ctx.port.calls.expectOne('login').flush({
    token: null,
    mfaToken: 'pending',
    mfaSetupRequired: false,
    mfaHasTotp: factors.totp,
    mfaHasPasskey: factors.passkey,
  })
  ctx.fixture.detectChanges()
  await ctx.fixture.whenStable()
  ctx.fixture.detectChanges()
  return ctx
}

export const passkeyButton = (el: HTMLElement) =>
  Array.from(
    el.querySelectorAll<HTMLButtonElement>('button.gbt-button:not(.gbt-button--link)'),
  ).find((b) => b.textContent?.includes('Use a passkey')) ?? null

export const buttons = (el: HTMLElement) =>
  Array.from(
    el.querySelectorAll<HTMLButtonElement>('button.gbt-button:not(.gbt-button--link)'),
  ).map(
    (b) =>
      `${b.classList.contains('gbt-button--primary') ? 'primary' : 'secondary'}:${b.textContent?.trim()}`,
  )

export const noticeText = (el: HTMLElement) => el.querySelector('gbt-alert')?.textContent?.trim()

export const startWith = (ctx: Awaited<ReturnType<typeof toChallengeWith>>) =>
  ctx.port.calls
    .expectOne('startPasskeyChallenge')
    .flush({ challengeId: CHALLENGE_ID, publicKey: REQUEST_OPTIONS })

export function restoreBrowserAfterEach(): void {
  afterEach(() => {
    restoreBrowser?.()
    restoreBrowser = null
  })
}

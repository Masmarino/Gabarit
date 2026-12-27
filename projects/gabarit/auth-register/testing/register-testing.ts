import { Component, type Provider, signal } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { By } from '@angular/platform-browser'
import { Button } from '../../button/button'
import { type RegisterLabels } from '../../auth/auth-labels'
import { AuthFooterLink } from '../../auth/auth-footer/auth-footer'
import { AUTH_PORT } from '../../auth/ports/auth.port'
import { MIN_PASSWORD_LENGTH, USERNAME_PATTERN } from '../../auth/shared/account-rules'
import { fakeAuthPort, fakeQrRenderer } from '../../auth/testing/fake-ports'
import { TOTP_QR_RENDERER } from '../../mfa-enrollment/totp-qr/totp-qr'
import { AuthRegister } from '../register'

export const PENDING = {
  token: null,
  mfaToken: 'pending',
  mfaSetupRequired: true,
  mfaHasTotp: false,
  mfaHasPasskey: false,
}

@Component({
  imports: [AuthRegister, Button, AuthFooterLink],
  template: `<gbt-auth-register
    [labels]="labels()"
    [minPasswordLength]="minPasswordLength()"
    [usernamePattern]="usernamePattern()"
    (registered)="registered = registered + 1"
    (signIn)="signIn = signIn + 1"
  >
    <img auth-logo src="data:image/gif;base64,R0lGODlhAQABAAAAACw=" alt="Acme" />
    <a gbtButton variant="link" gbtAuthFooterLink href="/login">Sign in</a>
  </gbt-auth-register>`,
})
class Host {
  labels = signal<Partial<RegisterLabels>>({})
  minPasswordLength = signal(MIN_PASSWORD_LENGTH)
  usernamePattern = signal(USERNAME_PATTERN)
  registered = 0
  signIn = 0
}

interface SetupOptions {
  labels?: Partial<RegisterLabels>
  minPasswordLength?: number
  usernamePattern?: RegExp
  providers?: Provider[]
}

export function setup(options: SetupOptions = {}) {
  const port = fakeAuthPort()
  TestBed.configureTestingModule({
    providers: [
      { provide: AUTH_PORT, useValue: port },
      { provide: TOTP_QR_RENDERER, useValue: fakeQrRenderer },
      ...(options.providers ?? []),
    ],
  })
  const fixture = TestBed.createComponent(Host)
  const host = fixture.componentInstance
  if (options.labels) host.labels.set(options.labels)
  if (options.minPasswordLength) host.minPasswordLength.set(options.minPasswordLength)
  if (options.usernamePattern) host.usernamePattern.set(options.usernamePattern)
  fixture.detectChanges()
  const component = fixture.debugElement.query(By.directive(AuthRegister))
    .componentInstance as AuthRegister
  return { fixture, host, component, port, el: fixture.nativeElement as HTMLElement }
}

export async function settle(ctx: { fixture: ReturnType<typeof setup>['fixture'] }) {
  ctx.fixture.detectChanges()
  await ctx.fixture.whenStable()
  ctx.fixture.detectChanges()
}

export async function open(options: SetupOptions = {}) {
  const ctx = setup(options)
  ctx.port.calls
    .expectOne('authConfig')
    .flush({ registrationEnabled: true, passkeysAvailable: false })
  await settle(ctx)
  return ctx
}

export const field = (el: HTMLElement, suffix: string) =>
  el.querySelector<HTMLInputElement>(`input[id^="gbt-register-"][id$="-${suffix}"]`)!

export const describedBy = (el: HTMLElement, suffix: string) =>
  (field(el, suffix).getAttribute('aria-describedby') ?? '')
    .split(' ')
    .filter(Boolean)
    .map((target) => el.querySelector(`#${target}`)?.textContent?.trim())

export const alertText = (el: HTMLElement) =>
  el.querySelector('gbt-alert [role="alert"]')?.textContent?.trim()

export const fieldErrors = (el: HTMLElement) =>
  Array.from(el.querySelectorAll('.gbt-input__error')).map((e) => e.textContent?.trim())

export const fill = (
  component: AuthRegister,
  values: { username?: string; email?: string; password?: string } = {},
) => {
  component.username.set(values.username ?? 'alice')
  component.email.set(values.email ?? 'alice@example.com')
  component['password'].set(values.password ?? 'a-long-password')
}

export const submitButton = (fixture: ReturnType<typeof setup>['fixture']) =>
  fixture.debugElement.query(By.css('form gbt-button')).injector.get(Button)

import { Component, type Provider, signal } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { By } from '@angular/platform-browser'
import { Button } from '../../button/button'
import { type ActivateLabels } from '../../auth/auth-labels'
import { AuthFooterLink } from '../../auth/auth-footer/auth-footer'
import { AUTH_PORT } from '../../auth/ports/auth.port'
import { activationToken } from '../../auth/shared/activation-link'
import { MIN_PASSWORD_LENGTH } from '../../auth/shared/account-rules'
import { fakeAuthPort } from '../../auth/testing/fake-ports'
import { AuthActivate } from '../activate'

export const TOKEN = 'ab12'.repeat(16)

@Component({
  imports: [AuthActivate, Button, AuthFooterLink],
  template: `<gbt-auth-activate
    [token]="token()"
    [labels]="labels()"
    [minPasswordLength]="minPasswordLength()"
    [chooseUsername]="chooseUsername()"
    (activated)="activated = activated + 1"
    (signIn)="signIn = signIn + 1"
  >
    <img auth-logo src="data:image/gif;base64,R0lGODlhAQABAAAAACw=" alt="Acme" />
    <a gbtButton variant="link" gbtAuthFooterLink href="/login">Sign in</a>
  </gbt-auth-activate>`,
})
export class Host {
  token = signal<string | null>(null)
  labels = signal<Partial<ActivateLabels>>({})
  minPasswordLength = signal(MIN_PASSWORD_LENGTH)
  chooseUsername = signal(false)
  activated = 0
  signIn = 0
}

interface SetupOptions {
  labels?: Partial<ActivateLabels>
  minPasswordLength?: number
  chooseUsername?: boolean
  providers?: Provider[]
}

export async function setup(token: string | null = TOKEN, options: SetupOptions = {}) {
  const port = fakeAuthPort()
  TestBed.configureTestingModule({
    providers: [{ provide: AUTH_PORT, useValue: port }, ...(options.providers ?? [])],
  })
  const fixture = TestBed.createComponent(Host)
  const host = fixture.componentInstance
  host.token.set(token)
  if (options.labels) host.labels.set(options.labels)
  if (options.minPasswordLength) host.minPasswordLength.set(options.minPasswordLength)
  if (options.chooseUsername) host.chooseUsername.set(true)
  fixture.detectChanges()
  await fixture.whenStable()
  fixture.detectChanges()
  const component = fixture.debugElement.query(By.directive(AuthActivate))
    .componentInstance as AuthActivate
  return { fixture, host, component, port, el: fixture.nativeElement as HTMLElement }
}

export const fromLink = (fragment: string | null, query: string | null = null) =>
  setup(activationToken(fragment, query))

export const field = (el: HTMLElement, suffix: string) =>
  el.querySelector<HTMLInputElement>(`input[id^="gbt-activate-"][id$="-${suffix}"]`)!

export const describedBy = (el: HTMLElement, suffix: string) =>
  (field(el, suffix).getAttribute('aria-describedby') ?? '')
    .split(' ')
    .filter(Boolean)
    .map((target) => el.querySelector(`#${target}`)?.textContent?.trim())

export const alertText = (el: HTMLElement) =>
  el.querySelector('gbt-alert [role="alert"]')?.textContent?.trim()

export const fieldErrors = (el: HTMLElement) =>
  Array.from(el.querySelectorAll('.gbt-input__error')).map((e) => e.textContent?.trim())

export const heading = (el: HTMLElement) => el.querySelector('h1')?.textContent?.trim()

export const fill = (
  component: AuthActivate,
  password = 'a-long-password',
  confirmation = password,
) => {
  component['password'].set(password)
  component['confirmation'].set(confirmation)
}

export const INVALID_LINK =
  'This invitation link is invalid or has expired. Ask an administrator to send you a new one.'

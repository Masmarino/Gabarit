import { TestBed } from '@angular/core/testing'
import { By } from '@angular/platform-browser'
import { Icon } from '../icon/icon'
import { provideAuthLabels } from '../auth/auth-labels'
import { REQUEST_OPTIONS, fakeAssertion } from '../auth/testing/webauthn-testing'
import {
  Host,
  HostWithoutLink,
  HostWithNotice,
  setup,
  submitButton,
  submitComponent,
  settle,
  linkByText,
  CHALLENGE_ID,
  browser,
  toChallengeWith,
  passkeyButton,
  restoreBrowserAfterEach,
} from './testing/login-testing'

describe('AuthLogin', () => {
  it('shows an error message when login fails', () => {
    const { fixture, component, port } = setup()
    component.username.set('admin')
    component['password'].set('wrong')

    component.submit()
    port.calls.expectOne('login').fail(401, { error: 'invalid username or password' })
    fixture.detectChanges()

    expect(component.error()).toContain('Incorrect')
  })

  describe('how a failed login is worded', () => {
    const failWith = (status: number, body: object) => {
      const ctx = setup()
      ctx.component.username.set('admin')
      ctx.component['password'].set('a-correct-password')
      ctx.component.submit()
      ctx.port.calls.expectOne('login').fail(status, body)
      ctx.fixture.detectChanges()
      return ctx
    }
    const alertOf = (el: HTMLElement) =>
      el.querySelector('gbt-alert [role="alert"]')?.textContent?.trim()

    it('says the username or password is wrong on a 401 only', () => {
      const { el } = failWith(401, { error: 'invalid username or password' })

      expect(alertOf(el)).toBe('Incorrect username or password')
    })

    it('says to wait on a 429 (the rate limiter), not that the password is wrong', () => {
      const { el } = failWith(429, { error: 'too many attempts, try again later' })

      expect(alertOf(el)).toBe('Too many attempts, try again in a few minutes')
    })

    it('says the login failed, announced as an alert, on a 500 (e.g. the fail-closed answer)', () => {
      const { el, component } = failWith(500, { error: 'internal error' })

      expect(alertOf(el)).toBe('Sign-in failed, try again.')
      expect(component.error()).not.toContain('Incorrect')
    })

    it('says the login failed on a network error (status 0)', () => {
      const ctx = setup()
      ctx.component.submit()
      ctx.port.calls.expectOne('login').fail(0)
      ctx.fixture.detectChanges()

      expect(alertOf(ctx.el)).toBe('Sign-in failed, try again.')
    })

    it.each([401, 429, 500])(
      'puts the focus back in the password field and re-enables the button after a %i',
      async (status) => {
        const { fixture, component, port, el } = setup()
        component.submit()
        port.calls.expectOne('login').fail(status, {})
        fixture.detectChanges()
        await fixture.whenStable()

        expect(document.activeElement).toBe(el.querySelector('[id^="gbt-login-"][id$="-password"]'))
        expect(component.submitting()).toBe(false)
      },
    )
  })

  it('shows the error inline as an alert with an icon', () => {
    const { fixture, component, port, el } = setup()
    expect(el.querySelector('gbt-alert')).toBeNull()

    component.submit()
    port.calls.expectOne('login').fail(401, { error: 'invalid' })
    fixture.detectChanges()

    const alert = el.querySelector('gbt-alert [role="alert"]')
    expect(alert?.textContent?.trim()).toBe('Incorrect username or password')
    expect(alert?.getAttribute('role')).toBe('alert')
    const icon = fixture.debugElement.query(By.css('gbt-alert')).query(By.directive(Icon))
    expect((icon.componentInstance as Icon).name()).toBe('alert-circle')
    expect(icon.nativeElement.getAttribute('aria-hidden')).toBe('true')
  })

  it('posts the credentials and reports the user signed in on success', () => {
    const { component, port, host } = setup()
    component.username.set('admin')
    component['password'].set('secret')

    component.submit()
    const call = port.calls.expectOne('login')
    expect(call.args).toEqual(['admin', 'secret'])
    call.flush({ token: 'abc' })

    expect(host.loggedIn).toBe(1)
    expect(port.tokens).toEqual([])
  })

  it('submits when the form is submitted (Enter in a field)', () => {
    const { el, port } = setup()
    el.querySelector('form')!.dispatchEvent(new Event('submit'))
    port.calls.expectOne('login')
  })

  it('clears the previous error when submitting again', () => {
    const { fixture, component, port, el } = setup()
    component.submit()
    port.calls.expectOne('login').fail(401, {})
    fixture.detectChanges()
    expect(el.querySelector('gbt-alert')).toBeTruthy()

    component.submit()
    fixture.detectChanges()
    expect(el.querySelector('gbt-alert')).toBeNull()
    port.calls.expectOne('login')
  })

  it('shows a loading, disabled button while the login is in flight, and ignores a second submit', () => {
    const { fixture, component, port, el } = setup()
    const button = submitComponent(fixture)
    expect(button.loading()).toBe(false)

    component.submit()
    fixture.detectChanges()
    expect(button.loading()).toBe(true)
    expect(submitButton(el).disabled).toBe(true)
    expect(submitButton(el).getAttribute('aria-busy')).toBe('true')
    expect(el.textContent).toContain('Signing in')

    component.submit()
    port.calls.expectOne('login').fail(401, {})
    fixture.detectChanges()

    expect(button.loading()).toBe(false)
    expect(submitButton(el).disabled).toBe(false)
  })

  describe('the link to the registration page', () => {
    const link = (el: HTMLElement) => el.querySelector<HTMLAnchorElement>('gbt-auth-footer a')

    it('asks the instance once, when the page opens, and shows no link until it answered', () => {
      const { fixture, port, el } = setup()

      port.calls.expectOne('authConfig')
      fixture.detectChanges()

      expect(link(el)).toBeNull()
    })

    it('offers the projected "Create an account" under the form when registration is open', () => {
      const { fixture, port, el } = setup()

      port.calls.expectOne('authConfig').flush({ registrationEnabled: true })
      fixture.detectChanges()

      expect(link(el)?.textContent?.trim()).toBe('Create an account')
      expect(link(el)?.getAttribute('href')).toBe('/register')
      expect(el.querySelector('gbt-auth-footer')?.textContent).toContain('No account yet?')
      expect(
        el.querySelector('form')!.compareDocumentPosition(link(el)!) &
          Node.DOCUMENT_POSITION_FOLLOWING,
      ).toBeTruthy()
      expect(el.querySelectorAll('button.gbt-button:not(.gbt-button--link)').length).toBe(1)
    })

    it('shows no link when registration is closed', () => {
      const { fixture, port, el } = setup()

      port.calls.expectOne('authConfig').flush({ registrationEnabled: false })
      fixture.detectChanges()

      expect(link(el)).toBeNull()
      expect(el.querySelector('gbt-auth-footer')).toBeNull()
    })

    it('shows no footer when the application projects no link, even with registration open', () => {
      const { fixture, port, el } = setup({ host: HostWithoutLink })

      port.calls.expectOne('authConfig').flush({ registrationEnabled: true })
      fixture.detectChanges()

      expect(el.querySelector('gbt-auth-footer')).toBeNull()
    })

    it('shows no link when the configuration cannot be read, and signing in still works', () => {
      const { fixture, component, port, el } = setup()

      port.calls.expectOne('authConfig').fail(500, { error: 'internal error' })
      fixture.detectChanges()
      component.submit()

      expect(link(el)).toBeNull()
      port.calls.expectOne('login')
    })

    it('does not offer it on the MFA steps', async () => {
      const { fixture, component, port, el } = setup()
      port.calls.expectOne('authConfig').flush({ registrationEnabled: true })
      component.submit()
      port.calls
        .expectOne('login')
        .flush({ token: null, mfaToken: 'pending', mfaSetupRequired: false })
      fixture.detectChanges()
      await fixture.whenStable()
      fixture.detectChanges()

      expect(link(el)).toBeNull()
    })
  })

  describe('the notice ([auth-notice])', () => {
    it('shows the projected notice first in the credentials form', () => {
      const { el } = setup({ host: HostWithNotice })
      const form = el.querySelector('form')!

      expect(form.firstElementChild?.matches('[auth-notice]')).toBe(true)
      expect(form.querySelector('.notice')?.textContent).toBe('Your sessions were ended.')
    })

    it('leaves it out of the MFA steps', async () => {
      const { fixture, component, port, el } = setup({ host: HostWithNotice })
      component.submit()
      port.calls
        .expectOne('login')
        .flush({ token: null, mfaToken: 'pending', mfaSetupRequired: false })
      fixture.detectChanges()
      await fixture.whenStable()
      fixture.detectChanges()

      expect(el.querySelector('[auth-notice]')).toBeNull()
    })
  })

  it('has a single, primary "Sign in" button', () => {
    const { el } = setup()
    const buttons = el.querySelectorAll('button.gbt-button:not(.gbt-button--link)')
    expect(buttons.length).toBe(1)
    expect(buttons[0].classList).toContain('gbt-button--primary')
    expect(buttons[0].textContent?.trim()).toBe('Sign in')
    expect(submitButton(el)).toBe(buttons[0])
  })

  it('spans the form with its one action (block, large: 44px to tap)', () => {
    const { el } = setup()
    expect(el.querySelector('gbt-button.gbt-auth-panel__submit')!.classList).toContain(
      'gbt-button-host--block',
    )
    expect(submitButton(el).classList).toContain('gbt-button--large')
  })

  it('labels its fields and gives them the right type and autocomplete hints', () => {
    const { el } = setup()
    const username = el.querySelector<HTMLInputElement>('[id^="gbt-login-"][id$="-username"]')!
    const password = el.querySelector<HTMLInputElement>('[id^="gbt-login-"][id$="-password"]')!
    expect(
      el.querySelector(`label[for^="gbt-login-"][for$="-username"]`)?.textContent?.trim(),
    ).toBe('Username')
    expect(
      el.querySelector(`label[for^="gbt-login-"][for$="-password"]`)?.textContent?.trim(),
    ).toBe('Password')
    expect(username.type).toBe('text')
    expect(username.getAttribute('autocomplete')).toBe('username')
    expect(password.type).toBe('password')
    expect(password.getAttribute('autocomplete')).toBe('current-password')
  })

  it('gives each instance its own element ids, so two on one document never collide', () => {
    const first = setup()
    const second = TestBed.createComponent(Host)
    second.detectChanges()
    const ids = (el: HTMLElement) =>
      Array.from(el.querySelectorAll('gbt-auth-login [id]'), (node) => node.id)

    const both = [...ids(first.el), ...ids(second.nativeElement as HTMLElement)]
    expect(both.length).toBeGreaterThan(0)
    expect(new Set(both).size).toBe(both.length)
    for (const el of [first.el, second.nativeElement as HTMLElement]) {
      const label = el.querySelector<HTMLLabelElement>('label[for$="-username"]')!
      expect(el.querySelector(`#${label.htmlFor}`)?.getAttribute('autocomplete')).toBe('username')
    }
  })

  it('focuses the username field when the page opens', async () => {
    const { fixture, el } = setup()
    await fixture.whenStable()
    expect(document.activeElement).toBe(el.querySelector('[id^="gbt-login-"][id$="-username"]'))
  })

  it('moves the focus to the password field after a failed login, to try again', async () => {
    const { fixture, component, port, el } = setup()
    await fixture.whenStable()
    component.submit()
    fixture.detectChanges()
    port.calls.expectOne('login').fail(401, {})
    fixture.detectChanges()
    await fixture.whenStable()
    expect(document.activeElement).toBe(el.querySelector('[id^="gbt-login-"][id$="-password"]'))
  })

  it("shows the application's logo and a heading", () => {
    const { el } = setup()
    expect(el.querySelector('.gbt-auth-panel__logo img')?.getAttribute('alt')).toBe('Acme')
    expect(el.querySelector('h1')?.textContent?.trim()).toBe('Sign in')
    expect(el.querySelectorAll('main').length).toBe(1)
    expect(el.querySelectorAll('h1').length).toBe(1)
  })

  describe('labels', () => {
    it('takes its strings from the labels input, string by string', () => {
      const { fixture, host, el } = setup()

      host.labels.set({ heading: 'Connexion', submit: 'Se connecter' })
      fixture.detectChanges()

      expect(el.querySelector('h1')?.textContent?.trim()).toBe('Connexion')
      expect(submitButton(el).textContent?.trim()).toBe('Se connecter')
      expect(
        el.querySelector('label[for^="gbt-login-"][for$="-username"]')?.textContent?.trim(),
      ).toBe('Username')
    })

    it('words its messages from the labels input too', () => {
      const { fixture, component, port, host, el } = setup()
      host.labels.set({ wrongCredentials: "Nom d'utilisateur ou mot de passe incorrect" })
      fixture.detectChanges()

      component.submit()
      port.calls.expectOne('login').fail(401, { error: 'invalid username or password' })
      fixture.detectChanges()

      expect(el.querySelector('gbt-alert [role="alert"]')?.textContent?.trim()).toBe(
        "Nom d'utilisateur ou mot de passe incorrect",
      )
    })

    it('takes the strings the application provided once with provideAuthLabels', () => {
      const { el } = setup({
        providers: [
          provideAuthLabels({ login: { heading: 'Connexion', username: "Nom d'utilisateur" } }),
        ],
      })

      expect(el.querySelector('h1')?.textContent?.trim()).toBe('Connexion')
      expect(
        el.querySelector('label[for^="gbt-login-"][for$="-username"]')?.textContent?.trim(),
      ).toBe("Nom d'utilisateur")
      expect(
        el.querySelector('label[for^="gbt-login-"][for$="-password"]')?.textContent?.trim(),
      ).toBe('Password')
    })

    it('lets its own labels input win over provideAuthLabels', () => {
      const { fixture, host, el } = setup({
        providers: [provideAuthLabels({ login: { heading: 'Connexion' } })],
      })

      host.labels.set({ heading: 'Identification' })
      fixture.detectChanges()

      expect(el.querySelector('h1')?.textContent?.trim()).toBe('Identification')
    })
  })

  describe('MFA', () => {
    describe('passkey challenge', () => {
      restoreBrowserAfterEach()

      it('opens no prompt at all when the user left before the server answered the start', async () => {
        const get = vi.fn().mockResolvedValue(fakeAssertion())
        browser(get)
        const ctx = await toChallengeWith({ totp: false, passkey: true })
        passkeyButton(ctx.el)!.click()
        const start = ctx.port.calls.expectOne('startPasskeyChallenge')

        linkByText(ctx.el, 'Back').click()
        start.flush({ challengeId: CHALLENGE_ID, publicKey: REQUEST_OPTIONS })
        await settle()

        expect(get).not.toHaveBeenCalled()
        ctx.port.calls.expectNone('finishPasskeyChallenge')
        expect(ctx.component['mfaToken']()).toBeNull()
        expect(ctx.component.submitting()).toBe(false)
      })
    })
  })
})

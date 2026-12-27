import { By } from '@angular/platform-browser'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { MfaEnrollment } from '../mfa-enrollment/mfa-enrollment'
import { type FakeAuthPort } from '../auth/testing/fake-ports'
import { stubPasskeyBrowser } from '../auth/testing/webauthn-testing'
import {
  PENDING,
  setup,
  settle,
  open,
  field,
  alertText,
  fill,
  submitButton,
} from './testing/register-testing'

describe('AuthRegister', () => {
  describe('signing up', () => {
    it('sends the trimmed name and address with the password', async () => {
      const { component, port } = await open()
      fill(component, { username: '  alice  ', email: ' alice@example.com ' })

      component.submit()
      const call = port.calls.expectOne('register')

      expect(call.args).toEqual(['alice', 'alice@example.com', 'a-long-password'])
    })

    it('shows a loading, disabled button while in flight and ignores a second submit', async () => {
      const { fixture, component, port, el } = await open()
      fill(component)
      const button = submitButton(fixture)

      component.submit()
      fixture.detectChanges()
      expect(button.loading()).toBe(true)
      expect(el.querySelector<HTMLButtonElement>('button[type="submit"]')!.disabled).toBe(true)
      expect(el.textContent).toContain('Creating the account')

      component.submit()
      port.calls.expectOne('register').fail(500, { error: 'internal error' })
      fixture.detectChanges()

      expect(button.loading()).toBe(false)
    })

    it('goes on to the mandatory enrolment with the mfaToken, and never keeps the password', async () => {
      const ctx = await open()
      const { fixture, component, port, el, host } = ctx
      fill(component)

      component.submit()
      port.calls.expectOne('register').flush(PENDING)
      await settle(ctx)

      expect(component['password']()).toBe('')
      expect(component['mfaToken']()).toBe('pending')
      expect(el.querySelector('form')).toBeNull()
      expect(el.querySelector('h1')?.textContent?.trim()).toBe('Two-factor authentication')
      expect(el.querySelector('.gbt-auth-panel__panel--wide')).toBeTruthy()
      expect(
        fixture.debugElement.query(By.directive(MfaEnrollment)).componentInstance.mfaToken(),
      ).toBe('pending')
      expect(host.registered).toBe(0)
      expect(port.tokens).toEqual([])
    })

    it('opens the app at once when the server issued a session (a backend without MFA enforcement)', async () => {
      const { component, port, host } = await open()
      fill(component)

      component.submit()
      port.calls.expectOne('register').flush({ token: 'session-jwt' })

      expect(host.registered).toBe(1)
      expect(port.tokens).toEqual([])
      expect(component['password']()).toBe('')
    })

    it('treats an answer with neither a token nor an mfaToken as a failure', async () => {
      const { component, port, host } = await open()
      fill(component)

      component.submit()
      port.calls.expectOne('register').flush({ token: null })

      expect(component.error()).toBe('The account could not be created, try again.')
      expect(component['mfaToken']()).toBeNull()
      expect(component.submitting()).toBe(false)
      expect(host.registered).toBe(0)
    })

    it('has no accessibility violation on the enrolment', async () => {
      const ctx = await open()
      fill(ctx.component)
      ctx.component.submit()
      ctx.port.calls.expectOne('register').flush(PENDING)
      await settle(ctx)

      await expectNoA11yViolations(ctx.el)
    })
  })

  describe('the enrolment offers a passkey when the instance can run them', () => {
    let restoreBrowser: (() => void) | null = null
    afterEach(() => {
      restoreBrowser?.()
      restoreBrowser = null
    })

    async function enrollingWith(answer: (port: FakeAuthPort) => void) {
      const ctx = setup()
      answer(ctx.port)
      await settle(ctx)
      fill(ctx.component)
      ctx.component.submit()
      ctx.port.calls.expectOne('register').flush(PENDING)
      await settle(ctx)
      return ctx
    }
    const withConfig = (config: object) => (port: FakeAuthPort) =>
      port.calls.expectOne('authConfig').flush(config)
    const labels = (el: HTMLElement) =>
      Array.from(el.querySelectorAll('gbt-mfa-enrollment button.gbt-button')).map((b) =>
        b.textContent?.trim(),
      )

    it('offers the choice between a passkey and an authenticator when the configuration says passkeys are available', async () => {
      restoreBrowser = stubPasskeyBrowser({ create: vi.fn(), get: vi.fn() })
      const { el, fixture } = await enrollingWith(
        withConfig({ registrationEnabled: true, passkeysAvailable: true }),
      )

      expect(labels(el)).toEqual(['Use a passkey', 'Use an app', 'Back'])
      expect(
        (
          fixture.debugElement.query(By.directive(MfaEnrollment)).componentInstance as MfaEnrollment
        ).passkeysAvailable(),
      ).toBe(true)
    })

    it('offers the authenticator alone when the configuration says passkeys are not available', async () => {
      restoreBrowser = stubPasskeyBrowser({ create: vi.fn(), get: vi.fn() })
      const { el } = await enrollingWith(
        withConfig({ registrationEnabled: true, passkeysAvailable: false }),
      )

      expect(labels(el)).toEqual(['Get started', 'Back'])
    })

    it('offers the authenticator alone when the configuration cannot be read (the form still opens)', async () => {
      restoreBrowser = stubPasskeyBrowser({ create: vi.fn(), get: vi.fn() })
      const { el } = await enrollingWith((port) =>
        port.calls.expectOne('authConfig').fail(500, { error: 'internal error' }),
      )

      expect(labels(el)).toEqual(['Get started', 'Back'])
    })

    it('does not offer a passkey on a browser without WebAuthn, whatever the server says', async () => {
      restoreBrowser = stubPasskeyBrowser(null)
      const { el } = await enrollingWith(
        withConfig({ registrationEnabled: true, passkeysAvailable: true }),
      )

      expect(labels(el)).toEqual(['Get started', 'Back'])
    })
  })

  describe('the enrolment hand-off', () => {
    async function enrolling(username?: string) {
      const ctx = await open()
      fill(ctx.component, { username })
      ctx.component.submit()
      ctx.port.calls.expectOne('register').flush(PENDING)
      await settle(ctx)
      const enrollment = ctx.fixture.debugElement.query(By.directive(MfaEnrollment))
        .componentInstance as MfaEnrollment
      return { ...ctx, enrollment }
    }

    it('hands the session token to the port and emits registered once the codes are acknowledged', async () => {
      const { enrollment, component, port, host } = await enrolling()

      enrollment.completed.emit('session-jwt')

      expect(port.tokens).toEqual(['session-jwt'])
      expect(host.registered).toBe(1)
      expect(component['mfaToken']()).toBeNull()
    })

    describe.each([
      ['backs out with "Back"', (e: MfaEnrollment) => e.cancelled.emit(), false],
      ['lets the pending token expire', (e: MfaEnrollment) => e.expired.emit(), true],
    ])('when the user %s', (_name, leave, expired) => {
      async function left(username?: string) {
        const ctx = await enrolling(username)
        leave(ctx.enrollment)
        await settle(ctx)
        return ctx
      }

      it('says the account was created and MFA setup is finished at the first sign-in, instead of dropping the user', async () => {
        const { el, component, port, host } = await left()

        expect(el.querySelector('h1')?.textContent?.trim()).toBe('Your account has been created')
        expect(el.querySelector('.gbt-auth-panel__status--success')).toBeTruthy()
        const message = el.querySelector('.gbt-empty-state__message')
        const name = el.querySelector('.gbt-auth-register__created-name')
        expect(name?.textContent).toContain('alice')
        expect(
          message!.compareDocumentPosition(name!) & Node.DOCUMENT_POSITION_FOLLOWING,
        ).toBeTruthy()
        expect(el.textContent).toContain('finish setting up two-factor authentication')
        expect(el.textContent?.includes('The setup has expired.')).toBe(expired)
        expect(el.querySelector('form')).toBeNull()
        expect(el.querySelector('gbt-mfa-enrollment')).toBeNull()
        expect(component['mfaToken']()).toBeNull()
        expect(host.registered).toBe(0)
        expect(host.signIn).toBe(0)
        expect(port.tokens).toEqual([])
      })

      it('names the account, lower-cased as the server stored it (that is how the user signs in), whatever was typed', async () => {
        const { el } = await left('  Florian_D ')

        expect(
          el
            .querySelector('.gbt-auth-register__created-name')
            ?.textContent?.replace(/\s+/g, ' ')
            .trim(),
        ).toBe('Your username: florian_d')
      })

      it('has a single, primary "Sign in" button, the only way on, and moves the focus to the heading', async () => {
        const { fixture, el, host } = await left()

        const buttons = el.querySelectorAll('button.gbt-button')
        expect(buttons.length).toBe(1)
        expect(buttons[0].classList).toContain('gbt-button--primary')
        expect(buttons[0].textContent?.trim()).toBe('Sign in')
        expect(document.activeElement).toBe(el.querySelector('h1'))
        ;(buttons[0] as HTMLButtonElement).click()
        fixture.detectChanges()

        expect(host.signIn).toBe(1)
      })

      it('has no accessibility violation', async () => {
        const { el } = await left()

        await expectNoA11yViolations(el)
      })
    })
  })

  describe('how a failed registration is worded', () => {
    async function failed(status: number, error: string) {
      const ctx = await open()
      fill(ctx.component)
      ctx.component.submit()
      ctx.port.calls.expectOne('register').fail(status, { error })
      await settle(ctx)
      return ctx
    }

    it('says "Check the fields" on a 400 that does not name a field, and focuses the alert', async () => {
      const { el, component } = await failed(400, 'something new')

      expect(alertText(el)).toBe('Check the fields')
      expect(component.registration()).toBe('open')
      expect(document.activeElement).toBe(el.querySelector('[id^="gbt-register-"][id$="-alert"]'))
    })

    it.each([
      ['username must start with a letter', 'username'],
      ["username may only contain letters, digits, '-' and '_'", 'username'],
      ['email is not a valid address', 'email'],
      ['password must be at least 8 characters', 'password'],
    ])(
      'says "Check the fields" on the 400 "%s" and focuses the field it names (%s)',
      async (body, focused) => {
        const { el } = await failed(400, body)

        expect(alertText(el)).toBe('Check the fields')
        expect(document.activeElement).toBe(field(el, focused))
      },
    )

    it('says the name is not available for a reserved one, and points at the name', async () => {
      const { el } = await failed(400, 'username is reserved')

      expect(alertText(el)).toBe('This username is not available')
      expect(document.activeElement).toBe(field(el, 'username'))
    })

    it.each([
      ['username already taken', 'username'],
      ['username collides with an existing root group', 'username'],
      ['email already in use', 'email'],
    ])(
      'says the name or address is already used on the 409 "%s", and points at %s',
      async (body, focused) => {
        const { el } = await failed(409, body)

        expect(alertText(el)).toBe('This username or email address is already in use')
        expect(document.activeElement).toBe(field(el, focused))
      },
    )

    it('says to wait on a 429', async () => {
      const { el } = await failed(429, 'too many attempts, try again later')

      expect(alertText(el)).toBe('Too many attempts, try again in a few minutes')
      expect(document.activeElement).toBe(field(el, 'password'))
    })

    it('says the creation failed on a 500, and keeps what was typed', async () => {
      const { el, component } = await failed(500, 'internal error')

      expect(alertText(el)).toBe('The account could not be created, try again.')
      expect(component.username()).toBe('alice')
      expect(component.email()).toBe('alice@example.com')
      expect(component.submitting()).toBe(false)
    })

    it('says the creation failed on a network error', async () => {
      const ctx = await open()
      fill(ctx.component)
      ctx.component.submit()
      ctx.port.calls.expectOne('register').fail(0)
      ctx.fixture.detectChanges()

      expect(alertText(ctx.el)).toBe('The account could not be created, try again.')
    })

    it('says the creation failed on a browser error (no status)', async () => {
      const ctx = await open()
      fill(ctx.component)
      ctx.component.submit()
      ctx.port.calls.expectOne('register').error(new Error('offline'))
      ctx.fixture.detectChanges()

      expect(alertText(ctx.el)).toBe('The account could not be created, try again.')
    })

    it('switches to the closed state, and drops the password, when the server says registration is disabled', async () => {
      const { el, component } = await failed(400, 'registration is disabled')

      expect(component.registration()).toBe('closed')
      expect(el.querySelector('h1')?.textContent?.trim()).toBe('Registration is closed')
      expect(el.querySelector('form')).toBeNull()
      expect(component['password']()).toBe('')
    })

    it('clears the previous error when submitting again', async () => {
      const { fixture, component, port, el } = await failed(500, 'internal error')
      expect(alertText(el)).toBeTruthy()

      component.submit()
      fixture.detectChanges()

      expect(el.querySelector('gbt-alert')).toBeNull()
      port.calls.expectOne('register')
    })

    it('announces the error as an alert', async () => {
      const { el } = await failed(500, 'internal error')

      expect(el.querySelector('gbt-alert [role="alert"]')).toBeTruthy()
    })

    it('has no accessibility violation with the alert shown', async () => {
      const { el } = await failed(409, 'username already taken')

      await expectNoA11yViolations(el)
    })
  })
})

import { TestBed } from '@angular/core/testing'
import { By } from '@angular/platform-browser'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { MfaEnrollment } from '../mfa-enrollment/mfa-enrollment'
import { stubPasskeyBrowser } from '../auth/testing/webauthn-testing'
import { AuthLogin } from './login'
import {
  setup,
  submitButton,
  submitComponent,
  alertText,
  codeField,
  linkByText,
  toChallenge,
  toEnrollment,
  browser,
  toChallengeWith,
  restoreBrowserAfterEach,
} from './testing/login-testing'

describe('AuthLogin', () => {
  describe('MFA', () => {
    describe('after the password step', () => {
      it('shows the challenge, not a session, when the account already has an authenticator', async () => {
        const { component, el, port, host } = await toChallenge()

        expect(component['mfaToken']()).toBe('pending')
        expect(component.mfaSetupRequired()).toBe(false)
        expect(el.querySelector('h1')?.textContent?.trim()).toBe('Two-step verification')
        expect(el.querySelector('[id^="gbt-login-"][id$="-username"]')).toBeNull()
        expect(port.tokens).toEqual([])
        expect(host.loggedIn).toBe(0)
      })

      it('never keeps the password once the credentials step succeeded', async () => {
        const { component } = await toChallenge()

        expect(component['password']()).toBe('')
      })

      it('does not keep the password when the server hands out a session either', () => {
        const { component, port } = setup()
        component['password'].set('secret')

        component.submit()
        port.calls.expectOne('login').flush({ token: 'abc' })

        expect(component['password']()).toBe('')
      })

      it('shows the enrolment when the account has no authenticator yet', async () => {
        const { component, el, fixture } = await toEnrollment()

        expect(component.mfaSetupRequired()).toBe(true)
        expect(el.querySelector('h1')?.textContent?.trim()).toBe('Two-factor authentication')
        expect(el.querySelector('gbt-mfa-enrollment')).toBeTruthy()
        expect(
          (
            fixture.debugElement.query(By.directive(MfaEnrollment))
              .componentInstance as MfaEnrollment
          ).mfaToken(),
        ).toBe('pending')
        expect(component['password']()).toBe('')
      })

      it('gives the enrolment a wider panel', async () => {
        const { el } = await toEnrollment()

        expect(el.querySelector('.gbt-auth-panel__panel--wide')).toBeTruthy()
      })

      it("keeps the application's logo on the MFA steps, without the registration footer", async () => {
        const challenge = await toChallenge()
        expect(challenge.el.querySelector('.gbt-auth-panel__logo img')?.getAttribute('alt')).toBe(
          'Acme',
        )
        TestBed.resetTestingModule()

        const enrolment = await toEnrollment()
        expect(enrolment.el.querySelector('.gbt-auth-panel__logo img')?.getAttribute('alt')).toBe(
          'Acme',
        )
        expect(enrolment.el.querySelector('gbt-auth-footer')).toBeNull()
      })

      it('treats an answer with neither a token nor an mfaToken as a failed login', () => {
        const { component, port, host } = setup()

        component.submit()
        port.calls.expectOne('login').flush({ token: null })

        expect(component['mfaToken']()).toBeNull()
        expect(component.error()).toBe('Sign-in failed, try again.')
        expect(component.submitting()).toBe(false)
        expect(host.loggedIn).toBe(0)
      })
    })

    describe('challenge', () => {
      it('has a labelled one-time-code field, focused, with a numeric keypad hint', async () => {
        const { el } = await toChallenge()

        expect(
          el.querySelector('label[for^="gbt-login-"][for$="-mfa-code"]')?.textContent?.trim(),
        ).toBe('6-digit code')
        expect(codeField(el).getAttribute('autocomplete')).toBe('one-time-code')
        expect(codeField(el).getAttribute('inputmode')).toBe('numeric')
        expect(document.activeElement).toBe(codeField(el))
      })

      it('keeps the one-time-code field free of what only gets in the way of a code (spell check, capitals)', async () => {
        const { el } = await toChallenge()

        expect(codeField(el).getAttribute('spellcheck')).toBe('false')
        expect(codeField(el).getAttribute('autocapitalize')).toBe('off')
        expect(codeField(el).getAttribute('enterkeyhint')).toBe('go')
      })

      it('has a single, primary "Verify" button', async () => {
        const { el } = await toChallenge()

        const buttons = el.querySelectorAll('button.gbt-button:not(.gbt-button--link)')
        expect(buttons.length).toBe(1)
        expect(buttons[0].classList).toContain('gbt-button--primary')
        expect(buttons[0].textContent?.trim()).toBe('Verify')
      })

      it('sends the mfaToken and the code stripped of spaces, then reports the user signed in', async () => {
        const { component, port, host } = await toChallenge()
        component['code'].set(' 123 456 ')

        component.verify()
        const call = port.calls.expectOne('verifyMfa')
        expect(call.args).toEqual(['pending', { code: '123456' }])
        call.flush()

        expect(host.loggedIn).toBe(1)
        expect(port.tokens).toEqual([])
        expect(component['mfaToken']()).toBeNull()
      })

      it('submits on Enter in the field', async () => {
        const { el, port, component } = await toChallenge()
        component['code'].set('123456')

        el.querySelector('form')!.dispatchEvent(new Event('submit'))

        port.calls.expectOne('verifyMfa')
      })

      it('does not ask the server for an empty code, and says what is missing', async () => {
        const { component, fixture, port, el } = await toChallenge()

        component.verify()
        fixture.detectChanges()

        port.calls.expectNone('verifyMfa')
        expect(alertText(el)).toBe('Enter the 6-digit code from your app')
      })

      it('shows "Incorrect code" on a 401, empties the field and puts the focus back in it; the state is kept', async () => {
        const { component, fixture, port, el } = await toChallenge()
        component['code'].set('000000')

        component.verify()
        port.calls.expectOne('verifyMfa').fail(401, { error: 'invalid code' })
        fixture.detectChanges()
        await fixture.whenStable()

        expect(alertText(el)).toBe('Incorrect code')
        expect(component['code']()).toBe('')
        expect(component['mfaToken']()).toBe('pending')
        expect(document.activeElement).toBe(codeField(el))
      })

      it('goes back to the credentials, saying the login expired, on an invalid-or-expired-token 401', async () => {
        const { component, fixture, port, el } = await toChallenge()
        component['code'].set('123456')

        component.verify()
        port.calls.expectOne('verifyMfa').fail(401, { error: 'invalid or expired token' })
        fixture.detectChanges()
        await fixture.whenStable()
        fixture.detectChanges()

        expect(component['mfaToken']()).toBeNull()
        expect(el.querySelector('h1')?.textContent?.trim()).toBe('Sign in')
        expect(alertText(el)).toBe('Your sign-in has expired, sign in again.')
        expect(component['code']()).toBe('')
        expect(document.activeElement).toBe(
          el.querySelector('input[id^="gbt-login-"][id$="-password"]'),
        )
        expect(component.submitting()).toBe(false)
      })

      it('leaves the backup-code mode when the login expired there', async () => {
        const { component, fixture, port, el } = await toChallenge()
        linkByText(el, 'Use a backup code').click()
        fixture.detectChanges()
        component['backupCode'].set('deadbeef')

        component.verify()
        port.calls.expectOne('verifyMfa').fail(401, { error: 'invalid or expired token' })
        fixture.detectChanges()

        expect(component.useBackupCode()).toBe(false)
        expect(component['mfaToken']()).toBeNull()
      })

      it('says to wait on a 429, keeping the typed code', async () => {
        const { component, fixture, port, el } = await toChallenge()
        component['code'].set('123456')

        component.verify()
        port.calls.expectOne('verifyMfa').fail(429, {})
        fixture.detectChanges()

        expect(alertText(el)).toBe('Too many attempts, try again in a few minutes')
        expect(component['code']()).toBe('123456')
        expect(component.submitting()).toBe(false)
      })

      it('gives a generic message on any other failure', async () => {
        const { component, fixture, port, el } = await toChallenge()
        component['code'].set('123456')

        component.verify()
        port.calls.expectOne('verifyMfa').fail(500, {})
        fixture.detectChanges()

        expect(alertText(el)).toBe('Verification failed, try again.')
      })

      it('shows a loading, disabled button while the check is in flight, and ignores a second submit', async () => {
        const { component, fixture, port, el } = await toChallenge()
        component['code'].set('123456')
        const button = submitComponent(fixture)

        component.verify()
        fixture.detectChanges()
        component.verify()

        expect(button.loading()).toBe(true)
        expect(submitButton(el).disabled).toBe(true)
        port.calls.expectOne('verifyMfa').fail(401, {})
        fixture.detectChanges()
        expect(button.loading()).toBe(false)
      })

      it('clears the previous error when submitting again', async () => {
        const { component, fixture, port, el } = await toChallenge()
        component['code'].set('111111')
        component.verify()
        port.calls.expectOne('verifyMfa').fail(401, {})
        fixture.detectChanges()
        expect(el.querySelector('gbt-alert')).toBeTruthy()

        component['code'].set('222222')
        component.verify()
        fixture.detectChanges()

        expect(el.querySelector('gbt-alert')).toBeNull()
        port.calls.expectOne('verifyMfa')
      })
    })

    describe('on a 401 of the challenge (the page never leaves on its own)', () => {
      it('shows the expired login on the credentials step, on the same page instance', async () => {
        const { component, fixture, port, el, host } = await toChallenge()
        component['code'].set('123456')

        component.verify()
        port.calls.expectOne('verifyMfa').fail(401, { error: 'invalid or expired token' })
        await fixture.whenStable()
        fixture.detectChanges()

        expect(fixture.debugElement.query(By.directive(AuthLogin)).componentInstance).toBe(
          component,
        )
        expect(component['mfaToken']()).toBeNull()
        expect(alertText(el)).toBe('Your sign-in has expired, sign in again.')
        expect(host.loggedIn).toBe(0)
      })

      it('keeps the challenge on screen after a wrong code, on the same page instance', async () => {
        const { component, fixture, port, el, host } = await toChallenge()
        component['code'].set('000000')

        component.verify()
        port.calls.expectOne('verifyMfa').fail(401, {})
        await fixture.whenStable()
        fixture.detectChanges()

        expect(fixture.debugElement.query(By.directive(AuthLogin)).componentInstance).toBe(
          component,
        )
        expect(component['mfaToken']()).toBe('pending')
        expect(alertText(el)).toBe('Incorrect code')
        expect(host.loggedIn).toBe(0)
      })
    })

    describe('accessibility', () => {
      let restoreBrowser: (() => void) | null = null
      afterEach(() => {
        restoreBrowser?.()
        restoreBrowser = null
      })

      it('has no axe violations on the credentials step, with the registration link', async () => {
        const { fixture, port, el } = setup()
        port.calls.expectOne('authConfig').flush({ registrationEnabled: true })
        fixture.detectChanges()

        await expectNoA11yViolations(el)
      })

      it('has no axe violations with a failed login', async () => {
        const { fixture, component, port, el } = setup()
        component.submit()
        port.calls.expectOne('login').fail(401, { error: 'invalid username or password' })
        fixture.detectChanges()

        await expectNoA11yViolations(el)
      })

      it('has no axe violations on the TOTP challenge, with an error', async () => {
        const { component, fixture, port, el } = await toChallenge()
        component['code'].set('000000')
        component.verify()
        port.calls.expectOne('verifyMfa').fail(401, { error: 'invalid code' })
        fixture.detectChanges()

        await expectNoA11yViolations(el)
      })

      it('has no axe violations on the backup-code form', async () => {
        const { fixture, el } = await toChallenge()
        linkByText(el, 'Use a backup code').click()
        fixture.detectChanges()

        await expectNoA11yViolations(el)
      })

      it('has no axe violations on the challenge offering both factors', async () => {
        restoreBrowser = stubPasskeyBrowser({ get: vi.fn(), create: vi.fn() })
        const ctx = setup()
        ctx.component.submit()
        ctx.port.calls.expectOne('login').flush({
          token: null,
          mfaToken: 'pending',
          mfaHasTotp: true,
          mfaHasPasskey: true,
        })
        ctx.fixture.detectChanges()

        await expectNoA11yViolations(ctx.el)
      })

      it('has no axe violations when the passkey cannot be used here (the warning and the backup-code form)', async () => {
        restoreBrowser = stubPasskeyBrowser(null)
        const ctx = setup()
        ctx.component.submit()
        ctx.port.calls.expectOne('login').flush({
          token: null,
          mfaToken: 'pending',
          mfaHasTotp: false,
          mfaHasPasskey: true,
        })
        ctx.fixture.detectChanges()

        await expectNoA11yViolations(ctx.el)
      })

      it('has no axe violations on the first-time enrolment', async () => {
        const { el } = await toEnrollment()

        await expectNoA11yViolations(el)
      })
    })

    describe('passkey challenge', () => {
      restoreBrowserAfterEach()

      it('resets everything about the challenge when the user goes back to the credentials', async () => {
        browser(vi.fn())
        const ctx = await toChallengeWith({ totp: false, passkey: true })

        linkByText(ctx.el, 'Back').click()
        ctx.fixture.detectChanges()

        expect(ctx.el.querySelector('[id^="gbt-login-"][id$="-username"]')).toBeTruthy()
        expect(ctx.el.textContent).not.toMatch(/passkey/i)
      })
    })
  })
})

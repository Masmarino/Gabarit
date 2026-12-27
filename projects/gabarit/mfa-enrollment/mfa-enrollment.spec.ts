import { TestBed } from '@angular/core/testing'
import { By } from '@angular/platform-browser'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { Button } from '../button/button'
import { provideAuthLabels } from '../auth/auth-labels'
import { AUTH_PORT } from '../auth/ports/auth.port'
import { FAKE_QR_DATA_URL, fakeAuthPort } from '../auth/testing/fake-ports'
import { TotpQr } from './totp-qr/totp-qr'
import { MfaEnrollment } from './mfa-enrollment'
import {
  OTPAUTH,
  CODES,
  setup,
  primary,
  buttonByText,
  buttonComponent,
  alertText,
  field,
  EXPIRED,
  toScan,
  restoreBrowserAfterEach,
} from './testing/mfa-enrollment-testing'

describe('MfaEnrollment', () => {
  describe('intro step', () => {
    it('explains that two-factor authentication is required and offers a single primary button', () => {
      const { el } = setup()

      expect(el.textContent).toContain(
        'Two-factor authentication is required to secure your account.',
      )
      const note = el.querySelector('gbt-alert .gbt-alert')!
      expect(note.getAttribute('data-variant')).toBe('info')
      expect(note.hasAttribute('role')).toBe(false)
      expect(note.hasAttribute('aria-live')).toBe(false)
      expect(primary(el).map((b) => b.textContent?.trim())).toEqual(['Get started'])
      expect(el.textContent).toContain('Step 1 of 3')
    })

    it('does not ask the server anything before "Get started"', () => {
      const { port } = setup()

      port.calls.expectNone('enrollTotp')
      port.calls.verify()
    })

    it('starts the enrolment with the mfaToken, then shows the scan step', async () => {
      const ctx = setup()

      buttonByText(ctx.el, 'Get started').click()
      const call = ctx.port.calls.expectOne('enrollTotp')
      expect(call.args).toEqual(['pending'])
      call.flush({ secret: 'JBSWY3DPEHPK3PXP', otpauthUrl: OTPAUTH })
      ctx.fixture.detectChanges()

      expect(ctx.el.textContent).toContain('Step 2 of 3')
      expect(ctx.el.querySelector('gbt-totp-qr')).toBeTruthy()
    })

    it('shows a spinner and ignores a second click while the request is in flight', () => {
      const ctx = setup()
      const button = ctx.fixture.debugElement.query(By.directive(Button))
        .componentInstance as Button

      ctx.component.begin()
      ctx.fixture.detectChanges()
      ctx.component.begin()

      expect(button.loading()).toBe(true)
      ctx.port.calls.expectOne('enrollTotp')
    })

    it('says the sign-in expired on an invalid-or-expired-token 401 and tells the host', () => {
      const ctx = setup()

      ctx.component.begin()
      ctx.port.calls.expectOne('enrollTotp').fail(401, EXPIRED)
      ctx.fixture.detectChanges()

      expect(alertText(ctx.el)).toBe('Your sign-in has expired, sign in again.')
      expect(ctx.expired.length).toBe(1)
      const button = ctx.fixture.debugElement.query(By.directive(Button))
        .componentInstance as Button
      expect(button.loading()).toBe(false)
    })

    it('says to wait on a 429, and gives a generic message on any other failure', () => {
      const ctx = setup()

      ctx.component.begin()
      ctx.port.calls.expectOne('enrollTotp').fail(429, {})
      ctx.fixture.detectChanges()
      expect(alertText(ctx.el)).toBe('Too many attempts, try again in a few minutes')

      ctx.component.begin()
      ctx.port.calls.expectOne('enrollTotp').fail(500, {})
      ctx.fixture.detectChanges()
      expect(alertText(ctx.el)).toBe('The setup could not start, try again.')

      ctx.component.begin()
      ctx.port.calls.expectOne('enrollTotp').fail(0)
      ctx.fixture.detectChanges()
      expect(alertText(ctx.el)).toBe('The setup could not start, try again.')
      expect(ctx.expired.length).toBe(0)
    })

    it('sends the user back to the credentials when the account already has a factor (400 "MFA is already set up")', () => {
      const ctx = setup()

      ctx.component.begin()
      ctx.port.calls.expectOne('enrollTotp').fail(400, { error: 'MFA is already set up' })
      ctx.fixture.detectChanges()

      expect(alertText(ctx.el)).toBe('Two-factor authentication is already set up, sign in again.')
      expect(ctx.expired.length).toBe(1)
    })

    it('gives the keyboard focus back to "Get started" after a failure (the button was disabled while loading)', async () => {
      const ctx = setup()
      await ctx.fixture.whenStable()

      ctx.component.begin()
      ctx.fixture.detectChanges()
      ctx.port.calls.expectOne('enrollTotp').fail(500, {})
      ctx.fixture.detectChanges()
      await ctx.fixture.whenStable()

      expect(document.activeElement).toBe(buttonByText(ctx.el, 'Get started'))
    })

    it('offers "Back", which emits `cancelled`', () => {
      const { el, cancelled } = setup()

      buttonByText(el, 'Back').click()

      expect(cancelled.length).toBe(1)
    })

    it('moves the focus to the step heading when it opens', async () => {
      const { fixture, el } = setup()
      await fixture.whenStable()

      expect(document.activeElement).toBe(el.querySelector('h2'))
    })

    it('has no accessibility violations', async () => {
      const { el } = setup()

      await expectNoA11yViolations(el)
    })

    it('has no accessibility violations with an error shown', async () => {
      const ctx = setup()
      ctx.component.begin()
      ctx.port.calls.expectOne('enrollTotp').fail(500, {})
      ctx.fixture.detectChanges()

      await expectNoA11yViolations(ctx.el)
    })
  })

  describe('scan step', () => {
    it('shows the QR of the otpauth URL and the secret, through gbt-totp-qr', async () => {
      const ctx = setup()
      await toScan(ctx)

      const qr = ctx.fixture.debugElement.query(By.directive(TotpQr)).componentInstance as TotpQr
      expect(qr.otpauthUrl()).toBe(OTPAUTH)
      expect(qr.secret()).toBe('JBSWY3DPEHPK3PXP')
      expect(ctx.el.querySelector('img')?.getAttribute('src')).toBe(FAKE_QR_DATA_URL)
      expect(ctx.render).toHaveBeenCalledTimes(1)
      expect(ctx.render.mock.calls[0][0]).toBe(OTPAUTH)
    })

    it('still shows the secret when the QR cannot be drawn', async () => {
      const ctx = setup(false, { render: () => Promise.reject(new Error('no canvas')) })
      await toScan(ctx)

      expect(ctx.el.querySelector('img')).toBeNull()
      expect(ctx.el.querySelector('code')?.textContent?.trim()).toBe('JBSWY3DPEHPK3PXP')
    })

    it('has a labelled one-time-code field and one primary "Activate"', async () => {
      const ctx = setup()
      await toScan(ctx)
      await ctx.fixture.whenStable()

      expect(
        ctx.el
          .querySelector('label[for^="gbt-mfa-enrollment-"][for$="-code"]')
          ?.textContent?.trim(),
      ).toBe('6-digit code')
      expect(field(ctx.el).getAttribute('autocomplete')).toBe('one-time-code')
      expect(field(ctx.el).getAttribute('inputmode')).toBe('numeric')
      expect(field(ctx.el).getAttribute('spellcheck')).toBe('false')
      expect(field(ctx.el).getAttribute('autocapitalize')).toBe('off')
      expect(field(ctx.el).getAttribute('enterkeyhint')).toBe('go')
      expect(primary(ctx.el).map((b) => b.textContent?.trim())).toEqual(['Activate'])
    })

    it('opens on the step heading, NOT in the code field: the QR stays in view and no keyboard covers it', async () => {
      const ctx = setup()
      await toScan(ctx)
      await ctx.fixture.whenStable()

      expect(document.activeElement).toBe(ctx.el.querySelector('h2'))
      expect(document.activeElement).not.toBe(field(ctx.el))
    })

    it('confirms with the typed code stripped of spaces', async () => {
      const ctx = setup()
      await toScan(ctx)
      ctx.component['code'].set(' 123 456 ')

      ctx.el.querySelector('form')!.dispatchEvent(new Event('submit'))
      const call = ctx.port.calls.expectOne('confirmTotp')

      expect(call.args).toEqual(['pending', '123456'])
    })

    it('does not ask the server when the field is empty, and says what is missing', async () => {
      const ctx = setup()
      await toScan(ctx)

      ctx.el.querySelector('form')!.dispatchEvent(new Event('submit'))
      ctx.fixture.detectChanges()

      ctx.port.calls.expectNone('confirmTotp')
      expect(alertText(ctx.el)).toBe('Enter the 6-digit code from your app')
    })

    it('shows "Incorrect code" on a wrong code (400), clears the field and refocuses it', async () => {
      const ctx = setup()
      await toScan(ctx)
      ctx.component['code'].set('000000')

      ctx.component.confirm()
      ctx.port.calls.expectOne('confirmTotp').fail(400, { error: 'invalid code' })
      ctx.fixture.detectChanges()
      await ctx.fixture.whenStable()

      expect(alertText(ctx.el)).toBe('Incorrect code')
      expect(ctx.component['code']()).toBe('')
      expect(document.activeElement).toBe(field(ctx.el))
      expect(ctx.el.querySelector('gbt-totp-qr')).toBeTruthy()
    })

    it('says to wait on a 429 and that the sign-in expired on an expired-token 401, telling the host', async () => {
      const ctx = setup()
      await toScan(ctx)
      ctx.component['code'].set('111111')

      ctx.component.confirm()
      ctx.port.calls.expectOne('confirmTotp').fail(429, {})
      ctx.fixture.detectChanges()
      expect(alertText(ctx.el)).toBe('Too many attempts, try again in a few minutes')

      ctx.component['code'].set('111111')
      ctx.component.confirm()
      ctx.port.calls.expectOne('confirmTotp').fail(401, EXPIRED)
      ctx.fixture.detectChanges()
      expect(alertText(ctx.el)).toBe('Your sign-in has expired, sign in again.')
      expect(ctx.expired.length).toBe(1)
    })

    it('rolls the busy state back on failure and ignores a second submit while in flight', async () => {
      const ctx = setup()
      await toScan(ctx)
      ctx.component['code'].set('123456')
      const button = buttonComponent(ctx, 'Activate')

      ctx.component.confirm()
      ctx.fixture.detectChanges()
      ctx.component.confirm()
      expect(button.loading()).toBe(true)
      ctx.port.calls.expectOne('confirmTotp').fail(500, {})
      ctx.fixture.detectChanges()

      expect(button.loading()).toBe(false)
      expect(alertText(ctx.el)).toBe('Activation failed, try again.')
    })

    it('"Back" emits `cancelled`', async () => {
      const ctx = setup()
      await toScan(ctx)

      buttonByText(ctx.el, 'Back').click()

      expect(ctx.cancelled.length).toBe(1)
    })

    it('has no accessibility violations, with the QR and with a refused code', async () => {
      const ctx = setup()
      await toScan(ctx)
      await expectNoA11yViolations(ctx.el)

      ctx.component['code'].set('000000')
      ctx.component.confirm()
      ctx.port.calls.expectOne('confirmTotp').fail(400, { error: 'invalid code' })
      ctx.fixture.detectChanges()
      await expectNoA11yViolations(ctx.el)
    })
  })

  describe('labels', () => {
    it('takes its strings from the `labels` input', async () => {
      const ctx = setup(false, {
        labels: {
          step: (current, total) => `Étape ${current} sur ${total}`,
          choiceHeading: 'Protégez votre compte',
          begin: 'Commencer',
        },
      })
      await ctx.fixture.whenStable()

      expect(ctx.el.querySelector('.gbt-mfa-enrollment__step')?.textContent?.trim()).toBe(
        'Étape 1 sur 3',
      )
      expect(ctx.el.querySelector('h2')?.textContent?.trim()).toBe('Protégez votre compte')
      expect(primary(ctx.el).map((b) => b.textContent?.trim())).toEqual(['Commencer'])
      expect(buttonByText(ctx.el, 'Back')).toBeTruthy()
    })

    it('words its failures from the `labels` input too', () => {
      const ctx = setup(false, { labels: { startFailed: "La configuration n'a pas pu démarrer." } })

      ctx.component.begin()
      ctx.port.calls.expectOne('enrollTotp').fail(500, {})
      ctx.fixture.detectChanges()

      expect(alertText(ctx.el)).toBe("La configuration n'a pas pu démarrer.")
    })

    it('takes the application-wide strings of provideAuthLabels, for itself and its QR and codes', async () => {
      const ctx = setup(false, {
        providers: [
          provideAuthLabels({
            mfaEnrollment: {
              begin: 'Commencer',
              activate: 'Activer',
              codeLabel: 'Code à 6 chiffres',
            },
            totpQr: { secretLabel: 'Ou saisissez cette clé dans votre application' },
            backupCodes: { acknowledge: "J'ai enregistré mes codes de secours" },
          }),
        ],
      })
      expect(primary(ctx.el).map((b) => b.textContent?.trim())).toEqual(['Commencer'])

      await toScan(ctx, 'Commencer')
      expect(
        ctx.el
          .querySelector('label[for^="gbt-mfa-enrollment-"][for$="-code"]')
          ?.textContent?.trim(),
      ).toBe('Code à 6 chiffres')
      expect(ctx.el.querySelector('.gbt-totp-qr__label')?.textContent?.trim()).toBe(
        'Ou saisissez cette clé dans votre application',
      )

      ctx.component['code'].set('123456')
      buttonByText(ctx.el, 'Activer').click()
      ctx.port.calls.expectOne('confirmTotp').flush({ token: 'session-jwt', backupCodes: CODES })
      ctx.fixture.detectChanges()
      expect(ctx.el.querySelector('.gbt-backup-codes__ack')?.textContent?.trim()).toBe(
        "J'ai enregistré mes codes de secours",
      )
    })

    it('lets its own `labels` input win over provideAuthLabels', () => {
      const ctx = setup(false, {
        providers: [provideAuthLabels({ mfaEnrollment: { begin: 'Commencer', back: 'Retour' } })],
        labels: { begin: 'Démarrer' },
      })

      expect(
        Array.from(ctx.el.querySelectorAll('button')).map((b) => b.textContent?.trim()),
      ).toEqual(['Démarrer', 'Retour'])
    })
  })

  describe('the choice of a factor', () => {
    restoreBrowserAfterEach()

    it('reads passkeysAvailable as a boolean attribute (a bare attribute means true)', () => {
      TestBed.configureTestingModule({
        providers: [{ provide: AUTH_PORT, useValue: fakeAuthPort() }],
      })
      const fixture = TestBed.createComponent(MfaEnrollment)
      fixture.componentRef.setInput('mfaToken', 'pending')

      fixture.componentRef.setInput('passkeysAvailable', '')
      expect(fixture.componentInstance.passkeysAvailable()).toBe(true)
      fixture.componentRef.setInput('passkeysAvailable', 'false')
      expect(fixture.componentInstance.passkeysAvailable()).toBe(false)
    })
  })
})

import { By } from '@angular/platform-browser'
import { provideAuthLabels } from '../auth/auth-labels'
import { MfaEnrollment } from '../mfa-enrollment/mfa-enrollment'
import { stubPasskeyBrowser } from '../auth/testing/webauthn-testing'
import { setup, settle, alertText, toEnrollment } from './testing/login-testing'

describe('AuthLogin', () => {
  describe('MFA', () => {
    describe('enrolment', () => {
      const enrolmentOf = (fixture: ReturnType<typeof setup>['fixture']) =>
        fixture.debugElement.query(By.directive(MfaEnrollment)).componentInstance as MfaEnrollment

      it('goes back to the credentials, saying so, when the enrolment reports the login expired', async () => {
        const { component, fixture, port, el, host } = await toEnrollment()

        enrolmentOf(fixture).begin()
        port.calls.expectOne('enrollTotp').fail(401, { error: 'invalid or expired token' })
        fixture.detectChanges()
        await fixture.whenStable()
        fixture.detectChanges()

        expect(component['mfaToken']()).toBeNull()
        expect(el.querySelector('gbt-mfa-enrollment')).toBeNull()
        expect(alertText(el)).toBe('Your sign-in has expired, sign in again.')
        expect(document.activeElement).toBe(
          el.querySelector('input[id^="gbt-login-"][id$="-password"]'),
        )
        expect(host.loggedIn).toBe(0)
      })

      it('offers the passkey choice only when the instance says passkeys are available (and the browser can)', async () => {
        const restore = stubPasskeyBrowser({ create: vi.fn(), get: vi.fn() })
        try {
          const ctx = setup()
          ctx.port.calls
            .expectOne('authConfig')
            .flush({ registrationEnabled: false, passkeysAvailable: true })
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

          const labels = Array.from(
            ctx.el.querySelectorAll('gbt-mfa-enrollment button.gbt-button'),
          ).map((b) => b.textContent?.trim())
          expect(labels).toEqual(['Use a passkey', 'Use an app', 'Back'])
        } finally {
          restore()
        }
      })

      it('offers the authenticator alone while the configuration is unknown or says no', async () => {
        const restore = stubPasskeyBrowser({ create: vi.fn(), get: vi.fn() })
        try {
          const { el } = await toEnrollment()

          const labels = Array.from(
            el.querySelectorAll('gbt-mfa-enrollment button.gbt-button'),
          ).map((b) => b.textContent?.trim())
          expect(labels).toEqual(['Get started', 'Back'])
        } finally {
          restore()
        }
      })

      it('hands the session token to the port and reports the user signed in once the enrolment reports it completed', async () => {
        const { component, port, host } = await toEnrollment()

        component.enrolled('session-jwt')

        expect(port.tokens).toEqual(['session-jwt'])
        expect(host.loggedIn).toBe(1)
        expect(component['mfaToken']()).toBeNull()
      })

      it('completes through the real enrolment: nothing is handed over before the codes are acknowledged', async () => {
        const { fixture, port, el, host } = await toEnrollment()
        const enrolment = enrolmentOf(fixture)

        enrolment.begin()
        const enroll = port.calls.expectOne('enrollTotp')
        expect(enroll.args).toEqual(['pending'])
        enroll.flush({ secret: 'JBSWY3DP', otpauthUrl: 'otpauth://totp/x?secret=JBSWY3DP' })
        fixture.detectChanges()
        enrolment['code'].set('123456')
        enrolment.confirm()
        const confirm = port.calls.expectOne('confirmTotp')
        expect(confirm.args).toEqual(['pending', '123456'])
        confirm.flush({ token: 'session-jwt', backupCodes: ['a'.repeat(32)] })
        fixture.detectChanges()
        await settle()

        expect(port.tokens).toEqual([])
        expect(host.loggedIn).toBe(0)

        el.querySelector<HTMLInputElement>('input[type="checkbox"]')!.click()
        fixture.detectChanges()
        Array.from(el.querySelectorAll<HTMLButtonElement>('button'))
          .find((b) => b.textContent?.trim() === 'Continue')!
          .click()

        expect(port.tokens).toEqual(['session-jwt'])
        expect(host.loggedIn).toBe(1)
      })

      it('localises the nested enrolment, QR and backup codes from provideAuthLabels, three levels down', async () => {
        const ctx = setup({
          providers: [
            provideAuthLabels({
              mfaEnrollment: {
                begin: 'Commencer',
                scanHeading: 'Configurez votre application',
                scanLead: 'Scannez ce QR code avec votre application.',
                codeLabel: 'Code à 6 chiffres',
                activate: 'Activer',
                codesHeading: 'Enregistrez vos codes de secours',
                continue: 'Continuer',
              },
              totpQr: {
                imageAlt: 'QR code à scanner',
                secretLabel: 'Ou saisissez cette clé',
                copyLabel: 'Copier la clé',
              },
              backupCodes: {
                listLabel: 'Codes de secours',
                copy: 'Copier les codes',
                download: 'Télécharger',
                acknowledge: "J'ai enregistré mes codes de secours",
              },
            }),
          ],
        })
        const { fixture, port, el } = ctx
        const refresh = async () => {
          fixture.detectChanges()
          await fixture.whenStable()
          await settle()
          fixture.detectChanges()
        }
        const text = (node: Element | null | undefined) =>
          node?.textContent?.replace(/\s+/g, ' ').trim()
        const buttonNamed = (label: string) =>
          Array.from(el.querySelectorAll<HTMLButtonElement>('button')).find(
            (b) => text(b) === label,
          )
        ctx.component.username.set('admin')
        ctx.component['password'].set('secret')
        ctx.component.submit()
        port.calls.expectOne('login').flush({
          token: null,
          mfaToken: 'pending',
          mfaSetupRequired: true,
          mfaHasTotp: false,
          mfaHasPasskey: false,
        })
        await refresh()

        buttonNamed('Commencer')!.click()
        port.calls
          .expectOne('enrollTotp')
          .flush({ secret: 'JBSWY3DP', otpauthUrl: 'otpauth://totp/x?secret=JBSWY3DP' })
        await refresh()

        const enrolment = el.querySelector('gbt-mfa-enrollment')!
        expect(text(enrolment.querySelector('h2'))).toBe('Configurez votre application')
        expect(text(enrolment)).toContain('Scannez ce QR code avec votre application.')
        expect(text(enrolment.querySelector('label[for$="-code"]'))).toBe('Code à 6 chiffres')
        const qr = enrolment.querySelector('gbt-totp-qr')!
        expect(qr.querySelector('img')?.getAttribute('alt')).toBe('QR code à scanner')
        expect(text(qr.querySelector('.gbt-totp-qr__label'))).toBe('Ou saisissez cette clé')
        expect(qr.querySelector('button[aria-label="Copier la clé"]')).toBeTruthy()
        expect(text(el)).not.toContain('Or enter this key in your app')

        const code = enrolment.querySelector<HTMLInputElement>('input[id$="-code"]')!
        code.value = '123456'
        code.dispatchEvent(new Event('input'))
        await refresh()
        buttonNamed('Activer')!.click()
        port.calls
          .expectOne('confirmTotp')
          .flush({ token: 'session-jwt', backupCodes: ['a'.repeat(32)] })
        await refresh()

        expect(text(enrolment.querySelector('h2'))).toBe('Enregistrez vos codes de secours')
        const codes = enrolment.querySelector('gbt-backup-codes')!
        expect(codes.querySelector('ol')?.getAttribute('aria-label')).toBe('Codes de secours')
        expect(buttonNamed('Copier les codes')).toBeTruthy()
        expect(buttonNamed('Télécharger')).toBeTruthy()
        expect(text(codes)).toContain("J'ai enregistré mes codes de secours")
        expect(buttonNamed('Continuer')?.disabled).toBe(true)
        expect(text(el)).not.toContain('I have saved my backup codes')
        expect(port.tokens).toEqual([])
      })
    })
  })
})

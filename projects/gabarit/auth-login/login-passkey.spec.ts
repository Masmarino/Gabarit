import { TestBed } from '@angular/core/testing'
import { By } from '@angular/platform-browser'
import { Button } from '../button/button'
import { REQUEST_OPTIONS, dismissedPrompt, fakeAssertion } from '../auth/testing/webauthn-testing'
import {
  setup,
  settle,
  alertText,
  codeField,
  backupField,
  linkByText,
  CHALLENGE_ID,
  UNSUPPORTED,
  browser,
  toChallengeWith,
  passkeyButton,
  buttons,
  noticeText,
  startWith,
  restoreBrowserAfterEach,
} from './testing/login-testing'

describe('AuthLogin', () => {
  describe('MFA', () => {
    describe('passkey challenge', () => {
      restoreBrowserAfterEach()

      describe('what the screen offers', () => {
        it('a passkey user: one primary "Use a passkey", no code field, the backup-code way out', async () => {
          browser(vi.fn())
          const { el } = await toChallengeWith({ totp: false, passkey: true })

          expect(buttons(el)).toEqual(['primary:Use a passkey'])
          expect(codeField(el)).toBeNull()
          expect(linkByText(el, 'Use a backup code')).toBeTruthy()
          expect(linkByText(el, 'Back')).toBeTruthy()
          expect(el.querySelector('h1')?.textContent?.trim()).toBe('Two-step verification')
        })

        it('focuses the passkey button, the one thing to do', async () => {
          browser(vi.fn())
          const { el } = await toChallengeWith({ totp: false, passkey: true })

          expect(document.activeElement).toBe(passkeyButton(el))
        })

        it('a user with both factors: the passkey is the single primary, the code form is secondary', async () => {
          browser(vi.fn())
          const { el } = await toChallengeWith({ totp: true, passkey: true })

          expect(buttons(el)).toEqual(['primary:Use a passkey', 'secondary:Verify'])
          expect(codeField(el)).toBeTruthy()
          expect(el.querySelector('gbt-divider')).toBeTruthy()
          expect(linkByText(el, 'Use a backup code')).toBeTruthy()
        })

        it('a TOTP user keeps the challenge it had: no passkey button, "Verify" primary, the field focused', async () => {
          browser(vi.fn())
          const { el } = await toChallengeWith({ totp: true, passkey: false })

          expect(buttons(el)).toEqual(['primary:Verify'])
          expect(passkeyButton(el)).toBeNull()
          expect(document.activeElement).toBe(codeField(el))
        })

        it('a user with both factors on a browser without WebAuthn gets the TOTP challenge, primary', async () => {
          browser()
          const { el } = await toChallengeWith({ totp: true, passkey: true })

          expect(buttons(el)).toEqual(['primary:Verify'])
          expect(passkeyButton(el)).toBeNull()
          expect(document.activeElement).toBe(codeField(el))
        })

        it('takes an answer that names no factor for a TOTP challenge rather than leaving a dead end', async () => {
          browser()
          const { el } = await toChallengeWith({ totp: false, passkey: false })

          expect(codeField(el)).toBeTruthy()
        })

        it('says what to type or do in the introduction: passkey, both, TOTP', async () => {
          browser(vi.fn())
          const intro = (el: HTMLElement) => el.querySelector('.gbt-auth-panel__intro')?.textContent
          const passkeyOnly = await toChallengeWith({ totp: false, passkey: true })
          expect(intro(passkeyOnly.el)).toContain('passkey')
          expect(intro(passkeyOnly.el)).not.toContain('6-digit')
          TestBed.resetTestingModule()

          const both = await toChallengeWith({ totp: true, passkey: true })
          expect(intro(both.el)).toContain('passkey')
          expect(intro(both.el)).toContain('6-digit')
          TestBed.resetTestingModule()

          const totpOnly = await toChallengeWith({ totp: true, passkey: false })
          expect(intro(totpOnly.el)).toBe('Enter the 6-digit code shown by your authenticator app.')
        })
      })

      describe('a passkey user on a browser without WebAuthn', () => {
        it('gets the reason and the backup-code form, never a dead end', async () => {
          browser()
          const { el, component } = await toChallengeWith({ totp: false, passkey: true })

          expect(noticeText(el)).toBe(UNSUPPORTED)
          const note = el.querySelector('gbt-alert .gbt-alert')!
          expect(note.getAttribute('data-variant')).toBe('warning')
          expect(note.hasAttribute('role')).toBe(false)
          expect(note.hasAttribute('aria-live')).toBe(false)
          expect(passkeyButton(el)).toBeNull()
          expect(backupField(el)).toBeTruthy()
          expect(buttons(el)).toEqual(['primary:Verify'])
          expect(document.activeElement).toBe(backupField(el))
          expect(component.useBackupCode()).toBe(false)
        })

        it('has no way "back" to a passkey or a code that it cannot use, only Back', async () => {
          browser()
          const { el } = await toChallengeWith({ totp: false, passkey: true })

          const links = Array.from(el.querySelectorAll('button.gbt-button--link')).map((b) =>
            b.textContent?.trim(),
          )
          expect(links).toEqual(['Back'])
        })

        it('signs in with a backup code', async () => {
          browser()
          const { component, port, host } = await toChallengeWith({ totp: false, passkey: true })
          component['backupCode'].set('abcd-efgh')

          component.verify()
          const call = port.calls.expectOne('verifyMfa')
          expect(call.args).toEqual(['pending', { backupCode: 'abcd-efgh' }])
          call.flush()

          expect(host.loggedIn).toBe(1)
          expect(port.tokens).toEqual([])
        })

        it('says the server has passkeys switched off, when the instance says so, and still offers the backup codes', async () => {
          browser(vi.fn())
          const { el } = await toChallengeWith(
            { totp: false, passkey: true },
            { passkeysAvailable: false },
          )

          expect(noticeText(el)).toContain('Passkeys are not available on this server.')
          expect(noticeText(el)).toContain('backup code')
          expect(passkeyButton(el)).toBeNull()
          expect(backupField(el)).toBeTruthy()
        })

        it('does not take an unreadable configuration for a server without passkeys', async () => {
          browser(vi.fn())
          const ctx = setup()
          ctx.port.calls.expectOne('authConfig').fail(500, {})
          ctx.component.username.set('admin')
          ctx.component['password'].set('secret')
          ctx.component.submit()
          ctx.port.calls.expectOne('login').flush({
            token: null,
            mfaToken: 'pending',
            mfaSetupRequired: false,
            mfaHasTotp: false,
            mfaHasPasskey: true,
          })
          ctx.fixture.detectChanges()

          expect(passkeyButton(ctx.el)).toBeTruthy()
        })
      })

      describe('the backup-code way out', () => {
        it('swaps the passkey for the backup-code field and back, the primary being "Verify" while it is open', async () => {
          browser(vi.fn())
          const { el, fixture } = await toChallengeWith({ totp: false, passkey: true })

          linkByText(el, 'Use a backup code').click()
          fixture.detectChanges()
          await fixture.whenStable()

          expect(buttons(el)).toEqual(['primary:Verify'])
          expect(document.activeElement).toBe(backupField(el))

          linkByText(el, 'Use my passkey').click()
          fixture.detectChanges()
          await fixture.whenStable()
          fixture.detectChanges()

          expect(buttons(el)).toEqual(['primary:Use a passkey'])
          expect(document.activeElement).toBe(passkeyButton(el))
        })

        it('with both factors, comes back to the screen offering both', async () => {
          browser(vi.fn())
          const { el, fixture } = await toChallengeWith({ totp: true, passkey: true })
          linkByText(el, 'Use a backup code').click()
          fixture.detectChanges()
          expect(buttons(el)).toEqual(['primary:Verify'])

          linkByText(el, 'Use my passkey or my app').click()
          fixture.detectChanges()

          expect(buttons(el)).toEqual(['primary:Use a passkey', 'secondary:Verify'])
        })
      })

      describe('using the passkey', () => {
        it('starts the challenge with the mfaToken, hands the options to the browser, and finishes with its answer', async () => {
          const get = vi.fn().mockResolvedValue(fakeAssertion())
          browser(get)
          const ctx = await toChallengeWith({ totp: false, passkey: true })

          passkeyButton(ctx.el)!.click()
          const start = ctx.port.calls.expectOne('startPasskeyChallenge')
          expect(start.args).toEqual(['pending'])
          start.flush({ challengeId: CHALLENGE_ID, publicKey: REQUEST_OPTIONS })
          await settle()

          expect(get).toHaveBeenCalledTimes(1)
          const finish = ctx.port.calls.expectOne('finishPasskeyChallenge')
          expect(finish.args).toEqual([
            'pending',
            CHALLENGE_ID,
            {
              id: 'credential-id',
              rawId: 'AQID',
              type: 'public-key',
              response: {
                authenticatorData: 'BAU',
                clientDataJSON: 'Bgc',
                signature: 'CAk',
                userHandle: null,
              },
            },
          ])
          finish.flush()

          expect(ctx.host.loggedIn).toBe(1)
          expect(ctx.port.tokens).toEqual([])
          expect(ctx.component['mfaToken']()).toBeNull()
        })

        it('works from the challenge of a user with both factors too', async () => {
          browser(vi.fn().mockResolvedValue(fakeAssertion()))
          const ctx = await toChallengeWith({ totp: true, passkey: true })

          passkeyButton(ctx.el)!.click()
          startWith(ctx)
          await settle()
          ctx.port.calls.expectOne('finishPasskeyChallenge').flush()

          expect(ctx.host.loggedIn).toBe(1)
        })

        it('shows the spinner on the passkey button, ignores a second click, and keeps the way out open while the prompt is open', async () => {
          browser(() => new Promise(() => undefined))
          const ctx = await toChallengeWith({ totp: false, passkey: true })

          passkeyButton(ctx.el)!.click()
          ctx.fixture.detectChanges()
          startWith(ctx)
          await settle()
          ctx.fixture.detectChanges()

          expect(ctx.component.submitting()).toBe(true)
          const button = ctx.fixture.debugElement
            .queryAll(By.directive(Button))
            .map((d) => d.componentInstance as Button)
            .find((b) => b.text() === 'Use a passkey')!
          expect(button.loading()).toBe(true)
          expect(ctx.el.querySelector('[role="status"]')?.textContent).toContain(
            'Confirm on your device',
          )
          expect(
            ctx.el.querySelector('gbt-alert [role="status"]')?.getAttribute('data-variant'),
          ).toBe('info')
          expect(ctx.el.querySelector('gbt-alert [role="alert"]')).toBeNull()
          ctx.component.usePasskey()
          ctx.port.calls.expectNone('startPasskeyChallenge')
          const links = Array.from(
            ctx.el.querySelectorAll<HTMLButtonElement>('button.gbt-button--link'),
          )
          expect(links.length).toBe(2)
          expect(links.some((b) => b.disabled)).toBe(false)
        })
      })

      describe('when it does not work out', () => {
        it('a dismissed prompt (NotAllowedError) is a quiet "Operation cancelled": the screen stays, the button is back and focused', async () => {
          browser(vi.fn().mockRejectedValue(dismissedPrompt()))
          const ctx = await toChallengeWith({ totp: false, passkey: true })

          passkeyButton(ctx.el)!.click()
          startWith(ctx)
          await settle()
          ctx.fixture.detectChanges()
          await ctx.fixture.whenStable()

          expect(noticeText(ctx.el)).toBe('Operation cancelled')
          expect(ctx.el.querySelector('gbt-alert [role="alert"]')).toBeNull()
          expect(ctx.el.querySelector('gbt-alert [role="status"]')?.textContent?.trim()).toBe(
            'Operation cancelled',
          )
          ctx.port.calls.expectNone('finishPasskeyChallenge')
          expect(ctx.component['mfaToken']()).toBe('pending')
          expect(ctx.component.submitting()).toBe(false)
          expect(document.activeElement).toBe(passkeyButton(ctx.el))
        })

        it('lets the user try again after a cancellation, and the notice goes away', async () => {
          const get = vi
            .fn()
            .mockRejectedValueOnce(dismissedPrompt())
            .mockResolvedValue(fakeAssertion())
          browser(get)
          const ctx = await toChallengeWith({ totp: false, passkey: true })
          passkeyButton(ctx.el)!.click()
          startWith(ctx)
          await settle()
          ctx.fixture.detectChanges()

          passkeyButton(ctx.el)!.click()
          ctx.fixture.detectChanges()
          expect(ctx.el.textContent).not.toContain('Operation cancelled')
          startWith(ctx)
          await settle()
          ctx.port.calls.expectOne('finishPasskeyChallenge').flush()

          expect(ctx.host.loggedIn).toBe(1)
        })

        it('a refused assertion (401 "invalid code") is "Passkey refused", announced, the screen kept', async () => {
          browser(vi.fn().mockResolvedValue(fakeAssertion()))
          const ctx = await toChallengeWith({ totp: false, passkey: true })

          passkeyButton(ctx.el)!.click()
          startWith(ctx)
          await settle()
          ctx.port.calls.expectOne('finishPasskeyChallenge').fail(401, { error: 'invalid code' })
          ctx.fixture.detectChanges()

          expect(alertText(ctx.el)).toBe('Passkey refused')
          expect(ctx.component['mfaToken']()).toBe('pending')
          expect(ctx.component.submitting()).toBe(false)
          expect(ctx.host.loggedIn).toBe(0)
          expect(ctx.port.tokens).toEqual([])
        })

        it('goes back to the credentials, saying the login expired, on an invalid-or-expired-token 401 at the start', async () => {
          browser(vi.fn())
          const ctx = await toChallengeWith({ totp: false, passkey: true })

          passkeyButton(ctx.el)!.click()
          ctx.port.calls
            .expectOne('startPasskeyChallenge')
            .fail(401, { error: 'invalid or expired token' })
          ctx.fixture.detectChanges()
          await ctx.fixture.whenStable()

          expect(ctx.component['mfaToken']()).toBeNull()
          expect(alertText(ctx.el)).toBe('Your sign-in has expired, sign in again.')
          expect(document.activeElement).toBe(
            ctx.el.querySelector('[id^="gbt-login-"][id$="-password"]'),
          )
        })

        it('goes back to the credentials on an invalid-or-expired-token 401 at the finish too', async () => {
          browser(vi.fn().mockResolvedValue(fakeAssertion()))
          const ctx = await toChallengeWith({ totp: false, passkey: true })

          passkeyButton(ctx.el)!.click()
          startWith(ctx)
          await settle()
          ctx.port.calls
            .expectOne('finishPasskeyChallenge')
            .fail(401, { error: 'invalid or expired token' })
          ctx.fixture.detectChanges()

          expect(ctx.component['mfaToken']()).toBeNull()
          expect(alertText(ctx.el)).toBe('Your sign-in has expired, sign in again.')
        })

        it('says to wait on a 429, at the start and at the finish', async () => {
          browser(vi.fn().mockResolvedValue(fakeAssertion()))
          const ctx = await toChallengeWith({ totp: false, passkey: true })

          passkeyButton(ctx.el)!.click()
          ctx.port.calls.expectOne('startPasskeyChallenge').fail(429, {})
          ctx.fixture.detectChanges()
          expect(alertText(ctx.el)).toBe('Too many attempts, try again in a few minutes')

          passkeyButton(ctx.el)!.click()
          startWith(ctx)
          await settle()
          ctx.port.calls.expectOne('finishPasskeyChallenge').fail(429, {})
          ctx.fixture.detectChanges()
          expect(alertText(ctx.el)).toBe('Too many attempts, try again in a few minutes')
          expect(ctx.component['mfaToken']()).toBe('pending')
        })

        it('says passkeys are unavailable on a 503', async () => {
          browser(vi.fn())
          const ctx = await toChallengeWith({ totp: false, passkey: true })

          passkeyButton(ctx.el)!.click()
          ctx.port.calls
            .expectOne('startPasskeyChallenge')
            .fail(503, { error: 'passkeys are not available on this server' })
          ctx.fixture.detectChanges()

          expect(alertText(ctx.el)).toBe('Passkeys are not available on this server.')
        })

        it('gives a generic message on any other failure (server error, unexpected browser error)', async () => {
          browser(vi.fn().mockRejectedValue(new DOMException('x', 'SecurityError')))
          const ctx = await toChallengeWith({ totp: false, passkey: true })

          passkeyButton(ctx.el)!.click()
          ctx.port.calls.expectOne('startPasskeyChallenge').fail(500, {})
          ctx.fixture.detectChanges()
          expect(alertText(ctx.el)).toBe('Verification failed, try again.')

          passkeyButton(ctx.el)!.click()
          startWith(ctx)
          await settle()
          ctx.fixture.detectChanges()
          expect(alertText(ctx.el)).toBe('Verification failed, try again.')
          ctx.port.calls.expectNone('finishPasskeyChallenge')
        })

        it('says the browser cannot when its authenticator does not support what was asked (NotSupportedError)', async () => {
          browser(vi.fn().mockRejectedValue(new DOMException('x', 'NotSupportedError')))
          const ctx = await toChallengeWith({ totp: false, passkey: true })

          passkeyButton(ctx.el)!.click()
          startWith(ctx)
          await settle()
          ctx.fixture.detectChanges()

          expect(alertText(ctx.el)).toBe('This browser does not support passkeys.')
          expect(ctx.component['mfaToken']()).toBe('pending')
        })

        it('drops the answer of a challenge the user walked away from ("Back" while the prompt is open)', async () => {
          let answer!: (value: unknown) => void
          browser(() => new Promise((resolve) => (answer = resolve)))
          const ctx = await toChallengeWith({ totp: false, passkey: true })
          passkeyButton(ctx.el)!.click()
          startWith(ctx)
          await settle()

          ctx.component.backToCredentials()
          answer(fakeAssertion())
          await settle()

          ctx.port.calls.expectNone('finishPasskeyChallenge')
          expect(ctx.component['mfaToken']()).toBeNull()
          expect(ctx.host.loggedIn).toBe(0)
        })
      })
    })
  })
})

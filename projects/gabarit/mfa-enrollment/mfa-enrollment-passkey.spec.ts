import { By } from '@angular/platform-browser'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { BackupCodes } from './backup-codes/backup-codes'
import {
  CREATION_OPTIONS,
  dismissedPrompt,
  fakeAttestation,
} from '../auth/testing/webauthn-testing'
import {
  CODES,
  settle,
  setup,
  primary,
  buttonByText,
  buttonComponent,
  alertText,
  EXPIRED,
  CHALLENGE_ID,
  browser,
  buttons,
  nameField,
  quiet,
  toPasskey,
  create,
  restoreBrowserAfterEach,
} from './testing/mfa-enrollment-testing'

describe('MfaEnrollment', () => {
  describe('the choice of a factor', () => {
    restoreBrowserAfterEach()

    describe('the passkey step', () => {
      it('asks for an optional name, shows the default as its placeholder, and has one primary button', async () => {
        browser(vi.fn())
        const ctx = setup(true)

        await toPasskey(ctx)

        expect(ctx.el.textContent).toContain('Step 2 of 3')
        expect(
          ctx.el
            .querySelector('label[for^="gbt-mfa-enrollment-"][for$="-passkey-name"]')
            ?.textContent?.trim(),
        ).toBe('Key name (optional)')
        expect(nameField(ctx.el).placeholder).toBe('Passkey')
        expect(nameField(ctx.el).value).toBe('')
        expect(buttons(ctx.el)).toEqual(['primary:Create the passkey', 'secondary:Back'])
        ctx.port.calls.expectNone('startPasskeySetup')
      })

      it('opens on its heading', async () => {
        browser(vi.fn())
        const ctx = setup(true)

        await toPasskey(ctx)

        expect(document.activeElement).toBe(ctx.el.querySelector('h2'))
      })

      it('"Back" comes back to the choice without asking anything', async () => {
        browser(vi.fn())
        const ctx = setup(true)
        await toPasskey(ctx)

        buttonByText(ctx.el, 'Back').click()
        ctx.fixture.detectChanges()

        expect(ctx.el.textContent).toContain('Step 1 of 3')
        expect(ctx.cancelled.length).toBe(0)
        ctx.port.calls.expectNone('startPasskeySetup')
      })

      it('starts with the mfaToken, hands the options to the browser, and finishes with the attestation and the trimmed name', async () => {
        const createCredential = vi.fn().mockResolvedValue(fakeAttestation())
        browser(createCredential)
        const ctx = setup(true)
        await toPasskey(ctx)
        ctx.component['passkeyName'].set('  MacBook de Florian  ')

        ctx.component.createPasskey()
        const start = ctx.port.calls.expectOne('startPasskeySetup')
        expect(start.args).toEqual(['pending'])
        start.flush({ challengeId: CHALLENGE_ID, publicKey: CREATION_OPTIONS })
        await settle()

        expect(createCredential).toHaveBeenCalledTimes(1)
        const finish = ctx.port.calls.expectOne('finishPasskeySetup')
        expect(finish.args).toEqual([
          'pending',
          CHALLENGE_ID,
          {
            id: 'credential-id',
            rawId: 'AQID',
            type: 'public-key',
            response: { attestationObject: 'BAU', clientDataJSON: 'Bgc' },
          },
          'MacBook de Florian',
        ])
      })

      it('names the key "Passkey" when the field is left empty or blank', async () => {
        browser(vi.fn().mockResolvedValue(fakeAttestation()))
        const ctx = setup(true)
        await toPasskey(ctx)
        ctx.component['passkeyName'].set('   ')

        ctx.component.createPasskey()
        ctx.port.calls
          .expectOne('startPasskeySetup')
          .flush({ challengeId: CHALLENGE_ID, publicKey: CREATION_OPTIONS })
        await settle()

        expect(ctx.port.calls.expectOne('finishPasskeySetup').args[3]).toBe('Passkey')
      })

      it('refuses a name of more than 40 characters, or with control characters, before asking the server', async () => {
        browser(vi.fn())
        const ctx = setup(true)
        await toPasskey(ctx)

        ctx.component['passkeyName'].set('x'.repeat(41))
        ctx.component.createPasskey()
        ctx.fixture.detectChanges()
        expect(alertText(ctx.el)).toBe('The name must not be longer than 40 characters')

        ctx.component['passkeyName'].set('bad\nname')
        ctx.component.createPasskey()
        ctx.fixture.detectChanges()
        expect(alertText(ctx.el)).toBe('The name cannot contain control characters')
        ctx.port.calls.expectNone('startPasskeySetup')
        await ctx.fixture.whenStable()
        expect(document.activeElement).toBe(nameField(ctx.el))
      })

      it('accepts a name of exactly 40 characters', async () => {
        browser(vi.fn())
        const ctx = setup(true)
        await toPasskey(ctx)
        ctx.component['passkeyName'].set('x'.repeat(40))

        ctx.component.createPasskey()

        ctx.port.calls.expectOne('startPasskeySetup')
      })

      it('goes on to the backup codes with the session token held back, like the authenticator path', async () => {
        browser(vi.fn().mockResolvedValue(fakeAttestation()))
        const ctx = setup(true)
        await toPasskey(ctx)

        ctx.component.createPasskey()
        ctx.port.calls
          .expectOne('startPasskeySetup')
          .flush({ challengeId: CHALLENGE_ID, publicKey: CREATION_OPTIONS })
        await settle()
        ctx.port.calls
          .expectOne('finishPasskeySetup')
          .flush({ token: 'session-jwt', backupCodes: CODES })
        ctx.fixture.detectChanges()
        await ctx.fixture.whenStable()
        ctx.fixture.detectChanges()

        const list = ctx.fixture.debugElement.query(By.directive(BackupCodes))
          .componentInstance as BackupCodes
        expect(list.codes()).toEqual(CODES)
        expect(ctx.el.textContent).toContain('Step 3 of 3')
        expect(ctx.el.textContent).toContain('your passkey')
        expect(ctx.port.tokens).toEqual([])
        expect(ctx.completed).toEqual([])
        expect(document.activeElement).toBe(ctx.el.querySelector('h2'))
      })

      it('emits the session token only once the codes are acknowledged', async () => {
        browser(vi.fn().mockResolvedValue(fakeAttestation()))
        const ctx = setup(true)
        await toPasskey(ctx)
        ctx.component.createPasskey()
        ctx.port.calls
          .expectOne('startPasskeySetup')
          .flush({ challengeId: CHALLENGE_ID, publicKey: CREATION_OPTIONS })
        await settle()
        ctx.port.calls
          .expectOne('finishPasskeySetup')
          .flush({ token: 'session-jwt', backupCodes: CODES })
        ctx.fixture.detectChanges()
        await ctx.fixture.whenStable()
        ctx.fixture.detectChanges()
        expect(primary(ctx.el)[0].disabled).toBe(true)
        ctx.component.finish()
        expect(ctx.completed).toEqual([])

        ctx.el.querySelector<HTMLInputElement>('input[type="checkbox"]')!.click()
        ctx.fixture.detectChanges()
        primary(ctx.el)[0].click()

        expect(ctx.completed).toEqual(['session-jwt'])
        expect(ctx.port.tokens).toEqual([])
      })

      it('completes at once, with the session token, when the server issues no backup codes', async () => {
        browser(vi.fn().mockResolvedValue(fakeAttestation()))
        const ctx = setup(true)
        await toPasskey(ctx)
        ctx.component.createPasskey()
        ctx.port.calls
          .expectOne('startPasskeySetup')
          .flush({ challengeId: CHALLENGE_ID, publicKey: CREATION_OPTIONS })
        await settle()
        ctx.port.calls
          .expectOne('finishPasskeySetup')
          .flush({ token: 'session-jwt', backupCodes: [] })
        ctx.fixture.detectChanges()

        expect(ctx.completed).toEqual(['session-jwt'])
        expect(ctx.fixture.debugElement.query(By.directive(BackupCodes))).toBeNull()
        expect(ctx.port.tokens).toEqual([])
      })

      it('shows a spinner with a note about the prompt while the browser waits, and ignores a second submit', async () => {
        browser(() => new Promise(() => undefined))
        const ctx = setup(true)
        await toPasskey(ctx)
        const button = buttonComponent(ctx, 'Create the passkey')

        ctx.component.createPasskey()
        ctx.port.calls
          .expectOne('startPasskeySetup')
          .flush({ challengeId: CHALLENGE_ID, publicKey: CREATION_OPTIONS })
        await settle()
        ctx.fixture.detectChanges()
        ctx.component.createPasskey()

        expect(button.loading()).toBe(true)
        expect(ctx.el.querySelector('[role="status"]')?.textContent).toContain('device')
        expect(
          ctx.el.querySelector('gbt-alert [role="status"]')?.getAttribute('data-variant'),
        ).toBe('info')
        expect(ctx.el.querySelector('gbt-alert [role="alert"]')).toBeNull()
        ctx.port.calls.expectNone('startPasskeySetup')
        expect(
          Array.from(ctx.el.querySelectorAll<HTMLButtonElement>('button')).find(
            (b) => b.textContent?.trim() === 'Back',
          )?.disabled,
        ).toBe(false)
      })

      it('has no accessibility violations, with the name field and with the prompt open', async () => {
        browser(() => new Promise(() => undefined))
        const ctx = setup(true)
        await toPasskey(ctx)
        await expectNoA11yViolations(ctx.el)

        await create(ctx)
        await expectNoA11yViolations(ctx.el)
      })

      describe('when it does not work out', () => {
        const failedCreate = (name: string) =>
          vi.fn().mockRejectedValue(new DOMException('x', name))

        it('a dismissed prompt is a quiet note, not an error: the step stays, the button is back and focused', async () => {
          browser(vi.fn().mockRejectedValue(dismissedPrompt()))
          const ctx = setup(true)
          await toPasskey(ctx)

          await create(ctx)
          await ctx.fixture.whenStable()

          expect(quiet(ctx.el)).toEqual(['Operation cancelled'])
          expect(ctx.el.querySelector('gbt-alert [role="alert"]')).toBeNull()
          expect(ctx.el.querySelector('gbt-alert [role="status"]')?.textContent?.trim()).toBe(
            'Operation cancelled',
          )
          ctx.port.calls.expectNone('finishPasskeySetup')
          expect(ctx.el.textContent).toContain('Step 2 of 3')
          expect(document.activeElement).toBe(buttonByText(ctx.el, 'Create the passkey'))
          expect(ctx.expired.length).toBe(0)
        })

        it('an authenticator that already holds a credential says "This key is already registered"', async () => {
          browser(failedCreate('InvalidStateError'))
          const ctx = setup(true)
          await toPasskey(ctx)

          await create(ctx)

          expect(alertText(ctx.el)).toBe('This key is already registered')
        })

        it('an authenticator that cannot make the key says the browser does not support passkeys', async () => {
          browser(failedCreate('NotSupportedError'))
          const ctx = setup(true)
          await toPasskey(ctx)

          await create(ctx)

          expect(alertText(ctx.el)).toBe('This browser does not support passkeys.')
        })

        it('a duplicate credential refused by the server (409) says so too', async () => {
          browser(vi.fn().mockResolvedValue(fakeAttestation()))
          const ctx = setup(true)
          await toPasskey(ctx)
          await create(ctx)

          ctx.port.calls
            .expectOne('finishPasskeySetup')
            .fail(409, { error: 'this passkey is already registered' })
          ctx.fixture.detectChanges()

          expect(alertText(ctx.el)).toBe('This key is already registered')
        })

        it('any other browser error is a generic failure with a retry, and the retry works', async () => {
          const createCredential = vi
            .fn()
            .mockRejectedValueOnce(new DOMException('x', 'SecurityError'))
            .mockResolvedValue(fakeAttestation())
          browser(createCredential)
          const ctx = setup(true)
          await toPasskey(ctx)

          await create(ctx)
          expect(alertText(ctx.el)).toBe('The passkey could not be created, try again.')

          ctx.component.createPasskey()
          ctx.fixture.detectChanges()
          expect(ctx.el.querySelector('gbt-alert')).toBeNull()
          ctx.port.calls
            .expectOne('startPasskeySetup')
            .flush({ challengeId: CHALLENGE_ID, publicKey: CREATION_OPTIONS })
          await settle()
          ctx.port.calls
            .expectOne('finishPasskeySetup')
            .flush({ token: 'session-jwt', backupCodes: CODES })
          ctx.fixture.detectChanges()

          expect(ctx.el.textContent).toContain('Step 3 of 3')
        })

        it('a refused ceremony at the finish (400 "invalid passkey") is the same generic failure', async () => {
          browser(vi.fn().mockResolvedValue(fakeAttestation()))
          const ctx = setup(true)
          await toPasskey(ctx)
          await create(ctx)

          ctx.port.calls.expectOne('finishPasskeySetup').fail(400, { error: 'invalid passkey' })
          ctx.fixture.detectChanges()

          expect(alertText(ctx.el)).toBe('The passkey could not be created, try again.')
          expect(ctx.expired.length).toBe(0)
        })

        it('says the sign-in expired, telling the host, on an expired-token 401 at the start and at the finish', async () => {
          browser(vi.fn().mockResolvedValue(fakeAttestation()))
          const ctx = setup(true)
          await toPasskey(ctx)

          ctx.component.createPasskey()
          ctx.port.calls.expectOne('startPasskeySetup').fail(401, EXPIRED)
          ctx.fixture.detectChanges()
          expect(alertText(ctx.el)).toBe('Your sign-in has expired, sign in again.')
          expect(ctx.expired.length).toBe(1)

          await create(ctx)
          ctx.port.calls.expectOne('finishPasskeySetup').fail(401, EXPIRED)
          ctx.fixture.detectChanges()
          expect(ctx.expired.length).toBe(2)
        })

        it('says to wait on a 429 and that passkeys are unavailable on a 503', async () => {
          browser(vi.fn())
          const ctx = setup(true)
          await toPasskey(ctx)

          ctx.component.createPasskey()
          ctx.port.calls.expectOne('startPasskeySetup').fail(429, {})
          ctx.fixture.detectChanges()
          expect(alertText(ctx.el)).toBe('Too many attempts, try again in a few minutes')

          ctx.component.createPasskey()
          ctx.port.calls
            .expectOne('startPasskeySetup')
            .fail(503, { error: 'passkeys are not available on this server' })
          ctx.fixture.detectChanges()
          expect(alertText(ctx.el)).toBe('Passkeys are not available on this server.')
        })

        it('sends the user back to the credentials when the account already has a factor (400 "MFA is already set up")', async () => {
          browser(vi.fn())
          const ctx = setup(true)
          await toPasskey(ctx)

          ctx.component.createPasskey()
          ctx.port.calls
            .expectOne('startPasskeySetup')
            .fail(400, { error: 'MFA is already set up' })
          ctx.fixture.detectChanges()

          expect(alertText(ctx.el)).toBe(
            'Two-factor authentication is already set up, sign in again.',
          )
          expect(ctx.expired.length).toBe(1)
        })

        it('rolls the busy state back on a server failure', async () => {
          browser(vi.fn())
          const ctx = setup(true)
          await toPasskey(ctx)
          const button = buttonComponent(ctx, 'Create the passkey')

          ctx.component.createPasskey()
          ctx.fixture.detectChanges()
          expect(button.loading()).toBe(true)
          ctx.port.calls.expectOne('startPasskeySetup').fail(500, {})
          ctx.fixture.detectChanges()

          expect(button.loading()).toBe(false)
          expect(alertText(ctx.el)).toBe('The passkey could not be created, try again.')
        })

        it('opens no prompt at all when the user left before the server answered the start', async () => {
          const createCredential = vi.fn().mockResolvedValue(fakeAttestation())
          browser(createCredential)
          const ctx = setup(true)
          await toPasskey(ctx)
          ctx.component.createPasskey()
          const start = ctx.port.calls.expectOne('startPasskeySetup')

          buttonByText(ctx.el, 'Back').click()
          start.flush({ challengeId: CHALLENGE_ID, publicKey: CREATION_OPTIONS })
          await settle()

          expect(createCredential).not.toHaveBeenCalled()
          ctx.port.calls.expectNone('finishPasskeySetup')
          expect(ctx.component['promptOpen']()).toBe(false)
        })

        it('drops a late browser answer once the user has left the step', async () => {
          let answer!: (value: unknown) => void
          browser(() => new Promise((resolve) => (answer = resolve)))
          const ctx = setup(true)
          await toPasskey(ctx)
          ctx.component.createPasskey()
          ctx.port.calls
            .expectOne('startPasskeySetup')
            .flush({ challengeId: CHALLENGE_ID, publicKey: CREATION_OPTIONS })
          await settle()

          ctx.component['back']()
          answer(fakeAttestation())
          await settle()
          ctx.fixture.detectChanges()

          ctx.port.calls.expectNone('finishPasskeySetup')
          expect(ctx.el.textContent).toContain('Step 1 of 3')
        })

        it('has no accessibility violations with an error and with the quiet note', async () => {
          browser(
            vi
              .fn()
              .mockRejectedValueOnce(new DOMException('x', 'SecurityError'))
              .mockRejectedValueOnce(dismissedPrompt()),
          )
          const ctx = setup(true)
          await toPasskey(ctx)

          await create(ctx)
          await expectNoA11yViolations(ctx.el)

          await create(ctx)
          await expectNoA11yViolations(ctx.el)
        })
      })
    })
  })
})

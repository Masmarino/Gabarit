import { type Passkey } from '../auth/ports/mfa.port'
import {
  CREATION_OPTIONS,
  dismissedPrompt,
  fakeAttestation,
} from '../auth/testing/webauthn-testing'
import {
  WRONG_PASSWORD,
  text,
  ago,
  MACBOOK,
  YUBIKEY,
  withKeys,
  createCredential,
  setup,
  button,
  primary,
  nameField,
  passwordField,
  fieldError,
  alertText,
  rows,
  row,
  names,
  type,
  submitButton,
  openAdd,
  submitAdd,
  toPrompt,
  openDelete,
  submitDelete,
  dialog,
  stubBrowserAroundEach,
} from './testing/passkey-settings-testing'

describe('PasskeySettings', () => {
  stubBrowserAroundEach()

  describe('adding a key', () => {
    it('opens a form with the optional name (default as its placeholder) and the current password, and focuses the name', async () => {
      const ctx = setup()

      button(ctx.el, 'Add a passkey')!.click()
      await ctx.refresh()

      expect(text(ctx.el.querySelector(`label[for="${nameField(ctx.el)!.id}"]`))).toBe(
        'Key name (optional)',
      )
      expect(nameField(ctx.el)!.placeholder).toBe('Passkey')
      expect(passwordField(ctx.el)!.type).toBe('password')
      expect(passwordField(ctx.el)!.getAttribute('autocomplete')).toBe('current-password')
      expect(text(ctx.el.querySelector(`label[for="${passwordField(ctx.el)!.id}"]`))).toBe(
        'Current password',
      )
      expect(document.activeElement).toBe(nameField(ctx.el))
      expect(button(ctx.el, 'Add a passkey')).toBeUndefined()
      expect(primary(ctx.el).map((b) => text(b))).toEqual(['Create the passkey'])
    })

    it('sends the CURRENT PASSWORD with the start request (the server refuses a registration without it)', async () => {
      const ctx = setup()
      await openAdd(ctx, { password: 'hunter22' })

      await submitAdd(ctx)

      const start = ctx.mfa.calls.expectOne('startPasskeyRegistration')
      expect(start.args).toEqual(['hunter22'])
      expect(createCredential).not.toHaveBeenCalled()
      start.flush({ challengeId: 'c1', publicKey: CREATION_OPTIONS })
      await ctx.refresh()
      ctx.mfa.calls.expectOne('finishPasskeyRegistration').flush(YUBIKEY)
    })

    it('runs the ceremony: start, the browser with the server options, finish with the credential and the name; then lists the key', async () => {
      const created: Passkey = { id: 'p3', name: 'Phone', createdAt: ago(1000), lastUsedAt: null }
      const ctx = setup(withKeys(MACBOOK))
      await toPrompt(ctx, { name: 'Phone' })

      expect(createCredential).toHaveBeenCalledTimes(1)
      const options = createCredential.mock.calls[0][0] as {
        publicKey: { challenge: ArrayBuffer; user: { id: ArrayBuffer } }
      }
      expect(new Uint8Array(options.publicKey.challenge)).toEqual(new Uint8Array([1, 2, 3, 4]))
      const finish = ctx.mfa.calls.expectOne('finishPasskeyRegistration')
      expect(finish.args).toEqual([
        'c1',
        {
          id: 'credential-id',
          rawId: 'AQID',
          type: 'public-key',
          response: { attestationObject: 'BAU', clientDataJSON: 'Bgc' },
        },
        'Phone',
      ])
      finish.flush(created)
      await ctx.refresh()

      expect(names(ctx.el)).toEqual(['MacBook Touch ID', 'Phone'])
      expect(text(ctx.el.querySelector('.gbt-card__count'))).toBe('2')
      expect(text(ctx.el.querySelector('.gbt-passkey-settings__result'))).toBe(
        'Passkey “Phone” added.',
      )
      expect(
        ctx.el.querySelector('.gbt-passkey-settings__result')?.classList.contains('sr-only'),
      ).toBe(false)
      expect(
        ctx.el
          .querySelector('.gbt-passkey-settings__result [role="status"]')
          ?.getAttribute('data-state'),
      ).toBe('saved')
      expect(ctx.el.querySelector('form')).toBeNull()
      expect(button(ctx.el, 'Add a passkey')).toBeTruthy()
      expect(document.activeElement, 'the new key is announced').toBe(row(ctx.el, 'p3'))
      expect(primary(ctx.el)).toHaveLength(0)
      expect(ctx.state.passkeyCount()).toBe(2)
    })

    it('drops the password once done', async () => {
      const ctx = setup()
      await toPrompt(ctx, { password: 'hunter22' })
      ctx.mfa.calls.expectOne('finishPasskeyRegistration').flush(YUBIKEY)
      await ctx.refresh()

      expect(ctx.component['password']()).toBe('')
      expect(ctx.component['name']()).toBe('')
    })

    it.each([
      ['', 'Passkey'],
      ['   ', 'Passkey'],
      ['  My phone  ', 'My phone'],
    ])('names the key %j "%s"', async (typed, expected) => {
      const ctx = setup()
      await toPrompt(ctx, { name: typed })

      expect(ctx.mfa.calls.expectOne('finishPasskeyRegistration').args[2]).toBe(expected)
    })

    it('names an unnamed key with the defaultPasskeyName label', async () => {
      const ctx = setup(undefined, undefined, { labels: { defaultPasskeyName: "Clé d'accès" } })
      await toPrompt(ctx, { name: '' })

      expect(ctx.mfa.calls.expectOne('finishPasskeyRegistration').args[2]).toBe("Clé d'accès")
    })

    it('does not send an empty password', async () => {
      const ctx = setup()
      await openAdd(ctx, { password: '' })

      await submitAdd(ctx)

      ctx.mfa.calls.expectNone('startPasskeyRegistration')
      expect(fieldError(ctx.el)).toBe('Enter your password')
      expect(document.activeElement).toBe(passwordField(ctx.el))
    })

    it('refuses a name that is too long or holds a control character before any request', async () => {
      const ctx = setup()
      await openAdd(ctx, { name: 'a'.repeat(41) })
      await submitAdd(ctx)
      expect(fieldError(ctx.el)).toBe('The name must not be longer than 40 characters')
      expect(document.activeElement).toBe(nameField(ctx.el))

      type(nameField(ctx.el)!, 'a\u0007b')
      await ctx.refresh()
      await submitAdd(ctx)
      expect(fieldError(ctx.el)).toBe('The name cannot contain control characters')
      ctx.mfa.calls.expectNone('startPasskeyRegistration')
    })

    it('counts the length of the name in characters, not UTF-16 units (40 emoji are accepted)', async () => {
      const ctx = setup()
      await toPrompt(ctx, { name: '😀'.repeat(40) })

      expect(ctx.mfa.calls.expectOne('finishPasskeyRegistration').args[2]).toBe('😀'.repeat(40))
    })

    it('accepts a name of exactly 40 characters', async () => {
      const ctx = setup()
      await toPrompt(ctx, { name: 'é'.repeat(40) })

      expect(ctx.mfa.calls.expectOne('finishPasskeyRegistration').args[2]).toBe('é'.repeat(40))
    })

    it('shows a spinner, says what to do on the device while the prompt is open, and ignores a second submit', async () => {
      let answer: (credential: unknown) => void = () => undefined
      createCredential.mockReturnValue(new Promise((resolve) => (answer = resolve)))
      const ctx = setup()
      await openAdd(ctx)

      await submitAdd(ctx)
      await submitAdd(ctx)
      expect(submitButton(ctx).loading()).toBe(true)
      ctx.mfa.calls
        .expectOne('startPasskeyRegistration')
        .flush({ challengeId: 'c1', publicKey: CREATION_OPTIONS })
      await ctx.refresh()

      expect(text(ctx.el.querySelector('gbt-alert'))).toBe(
        'Confirm on your device to create the key.',
      )
      expect(ctx.el.querySelector('gbt-alert [role="status"]')).toBeTruthy()
      expect(ctx.el.querySelector('gbt-alert [role="alert"]')).toBeNull()
      await submitAdd(ctx)
      ctx.mfa.calls.expectNone('startPasskeyRegistration')
      answer(fakeAttestation())
      await ctx.refresh()
      ctx.mfa.calls.expectOne('finishPasskeyRegistration').flush(YUBIKEY)
      await ctx.refresh()

      expect(ctx.el.querySelector('gbt-alert')).toBeNull()
      expect(ctx.component['busy']()).toBe(false)
    })

    describe('failing', () => {
      it('says "Incorrect password" under the field on a 400, keeps the form, asks the browser for nothing and refocuses the field', async () => {
        const ctx = setup()
        await openAdd(ctx, { password: 'nope' })

        await submitAdd(ctx)
        ctx.mfa.calls.expectOne('startPasskeyRegistration').fail(400, WRONG_PASSWORD)
        await ctx.refresh()

        expect(fieldError(ctx.el)).toBe('Incorrect password')
        expect(ctx.el.querySelector('form')).toBeTruthy()
        expect(createCredential).not.toHaveBeenCalled()
        expect(document.activeElement).toBe(passwordField(ctx.el))
        expect(submitButton(ctx).loading()).toBe(false)
        type(passwordField(ctx.el)!, 'hunter22')
        await ctx.refresh()
        expect(fieldError(ctx.el)).toBeUndefined()
        await submitAdd(ctx)
        expect(ctx.mfa.calls.expectOne('startPasskeyRegistration').args).toEqual(['hunter22'])
      })

      it.each([
        [429, {}, 'Too many attempts, try again in a few minutes'],
        [
          503,
          { error: 'passkeys are not available on this server' },
          'Passkeys are not available on this server.',
        ],
        [500, {}, 'The passkey could not be created, try again.'],
        [
          400,
          { error: 'too many passkeys' },
          'You have reached the maximum number of passkeys: delete one before adding another.',
        ],
      ])(
        'answers %i to the start with a message and keeps the form',
        async (status, body, message) => {
          const ctx = setup()
          await openAdd(ctx)

          await submitAdd(ctx)
          ctx.mfa.calls.expectOne('startPasskeyRegistration').fail(status, body)
          await ctx.refresh()

          expect(alertText(ctx.el)).toBe(message)
          expect(fieldError(ctx.el)).toBeUndefined()
          expect(ctx.el.querySelector('form')).toBeTruthy()
          expect(createCredential).not.toHaveBeenCalled()
          expect(document.activeElement, 'the button that was busy gets the focus back').toBe(
            ctx.el.querySelector('.gbt-passkey-settings__submit button'),
          )
        },
      )

      it('takes a dismissed prompt for a quiet note (announced politely, not an alert) and lets the user retry with one click', async () => {
        createCredential.mockRejectedValueOnce(dismissedPrompt())
        const ctx = setup()
        await toPrompt(ctx)

        expect(text(ctx.el.querySelector('gbt-alert'))).toBe('Operation cancelled')
        expect(ctx.el.querySelector('gbt-alert [role="alert"]')).toBeNull()
        expect(ctx.el.querySelector('gbt-alert [role="status"]')).toBeTruthy()
        ctx.mfa.calls.expectNone('finishPasskeyRegistration')
        expect(ctx.el.querySelector('form')).toBeTruthy()

        await submitAdd(ctx)
        expect(ctx.mfa.calls.expectOne('startPasskeyRegistration').args).toEqual(['hunter22'])
      })

      it('says the key is already registered when the browser refuses a duplicate (InvalidStateError)', async () => {
        createCredential.mockRejectedValueOnce(new DOMException('x', 'InvalidStateError'))
        const ctx = setup()
        await toPrompt(ctx)

        expect(alertText(ctx.el)).toBe('This key is already registered')
        ctx.mfa.calls.expectNone('finishPasskeyRegistration')
      })

      it('says the key is already registered when the server answers 409 at the end', async () => {
        const ctx = setup()
        await toPrompt(ctx)

        ctx.mfa.calls
          .expectOne('finishPasskeyRegistration')
          .fail(409, { error: 'this passkey is already registered' })
        await ctx.refresh()

        expect(alertText(ctx.el)).toBe('This key is already registered')
        expect(rows(ctx.el)).toHaveLength(2)
      })

      it.each([
        [400, { error: 'invalid passkey' }],
        [500, {}],
      ])(
        'says the key could not be created when the finish answers %i, and a retry works',
        async (status, body) => {
          const ctx = setup()
          await toPrompt(ctx)

          ctx.mfa.calls.expectOne('finishPasskeyRegistration').fail(status, body)
          await ctx.refresh()

          expect(alertText(ctx.el)).toBe('The passkey could not be created, try again.')
          expect(rows(ctx.el)).toHaveLength(2)
          expect(submitButton(ctx).loading()).toBe(false)
          await submitAdd(ctx)
          ctx.mfa.calls.expectOne('startPasskeyRegistration')
        },
      )

      it('takes any other browser error for a failure (never leaves the form spinning)', async () => {
        createCredential.mockRejectedValueOnce(new DOMException('x', 'SecurityError'))
        const ctx = setup()
        await toPrompt(ctx)

        expect(alertText(ctx.el)).toBe('The passkey could not be created, try again.')
        expect(submitButton(ctx).loading()).toBe(false)
      })

      it("takes a start answer that is not the server's options for a failure (the browser is never called)", async () => {
        const ctx = setup()
        await openAdd(ctx)
        await submitAdd(ctx)

        ctx.mfa.calls
          .expectOne('startPasskeyRegistration')
          .flush({ challengeId: 'c1', publicKey: {} })
        await ctx.refresh()

        expect(alertText(ctx.el)).toBe('The passkey could not be created, try again.')
        expect(createCredential).not.toHaveBeenCalled()
      })
    })

    describe('leaving the form', () => {
      it('"Cancel" closes it, drops the password and the name, and gives the focus back to the opener', async () => {
        const ctx = setup()
        await openAdd(ctx, { name: 'Phone' })

        button(ctx.el, 'Cancel')!.click()
        await ctx.refresh()

        expect(ctx.el.querySelector('form')).toBeNull()
        expect(ctx.component['password']()).toBe('')
        expect(ctx.component['name']()).toBe('')
        expect(document.activeElement).toBe(button(ctx.el, 'Add a passkey'))
      })

      it('opens no prompt at all when the form is closed before the server answered the start', async () => {
        const ctx = setup()
        await openAdd(ctx)
        await submitAdd(ctx)

        button(ctx.el, 'Cancel')!.click()
        ctx.mfa.calls
          .expectOne('startPasskeyRegistration')
          .flush({ challengeId: 'c1', publicKey: CREATION_OPTIONS })
        await ctx.refresh()

        expect(createCredential).not.toHaveBeenCalled()
        expect(ctx.component['busy']()).toBe(false)
        expect(ctx.el.querySelector('form')).toBeNull()
      })

      it("drops the browser's late answer when the form was closed meanwhile: nothing is finished, nothing is listed", async () => {
        let answer: (credential: unknown) => void = () => undefined
        createCredential.mockReturnValue(new Promise((resolve) => (answer = resolve)))
        const ctx = setup()
        await toPrompt(ctx)

        button(ctx.el, 'Cancel')!.click()
        await ctx.refresh()
        answer(fakeAttestation())
        await ctx.refresh()

        ctx.mfa.calls.expectNone('finishPasskeyRegistration')
        expect(rows(ctx.el)).toHaveLength(2)
        expect(ctx.el.querySelector('form')).toBeNull()
        expect(text(ctx.el.querySelector('.gbt-passkey-settings__result'))).toBe('')
        expect(
          ctx.el
            .querySelector('.gbt-passkey-settings__result [role="status"]')
            ?.getAttribute('data-state'),
        ).toBe('idle')
        expect(
          ctx.el.querySelector('.gbt-passkey-settings__result')?.classList.contains('sr-only'),
        ).toBe(true)
      })

      it('still counts a key whose finish answered after the form was left (it exists on the server), without listing it', async () => {
        const ctx = setup()
        await toPrompt(ctx)
        const finish = ctx.mfa.calls.expectOne('finishPasskeyRegistration')

        button(ctx.el, 'Cancel')!.click()
        await ctx.refresh()
        finish.flush({ id: 'p3', name: 'Passkey', createdAt: ago(1000), lastUsedAt: null })
        await ctx.refresh()

        expect(rows(ctx.el)).toHaveLength(2)
        expect(ctx.state.passkeyCount()).toBe(3)
      })

      it('drops a late browser refusal when the form was closed meanwhile', async () => {
        let refuse: (error: unknown) => void = () => undefined
        createCredential.mockReturnValue(new Promise((_, reject) => (refuse = reject)))
        const ctx = setup()
        await toPrompt(ctx)

        button(ctx.el, 'Cancel')!.click()
        await ctx.refresh()
        refuse(dismissedPrompt())
        await ctx.refresh()

        expect(ctx.el.querySelector('gbt-alert')).toBeNull()
      })

      it('never keeps the password once the component is destroyed', async () => {
        const ctx = setup()
        await openAdd(ctx, { password: 'hunter22' })

        ctx.fixture.destroy()

        expect(ctx.component['password']()).toBe('')
      })
    })
  })

  describe('one prompt at a time across the two cards', () => {
    it('claims the form for the passkeys card when adding or deleting', async () => {
      const ctx = setup()

      await openAdd(ctx)
      expect(ctx.state.formOwner()).toBe('passkeys')
      ctx.state.claimForm('app')
      await ctx.refresh()
      await openDelete(ctx, 'p1')

      expect(ctx.state.formOwner()).toBe('passkeys')
    })

    it('closes the add form quietly (password dropped, ceremony dropped) when the app card takes the ownership', async () => {
      const ctx = setup()
      await openAdd(ctx, { password: 'hunter22' })

      ctx.state.claimForm('app')
      await ctx.refresh()

      expect(ctx.el.querySelector('form')).toBeNull()
      expect(ctx.component['password']()).toBe('')
      expect(button(ctx.el, 'Add a passkey')).toBeTruthy()
    })

    it('closes the delete prompt and its dialog when the app card takes the ownership', async () => {
      const ctx = setup()
      await openDelete(ctx, 'p1', 'hunter22')
      await submitDelete(ctx)

      ctx.state.claimForm('app')
      await ctx.refresh()

      expect(ctx.el.querySelector('form')).toBeNull()
      expect(dialog(ctx)).toBeUndefined()
      expect(ctx.component['deletePassword']()).toBe('')
    })

    it('holds "Add a passkey" back, and says why, while the app card is in its enrolment or its codes', async () => {
      const ctx = setup()

      ctx.state.setAppFlowActive(true)
      await ctx.refresh()

      expect(button(ctx.el, 'Add a passkey')!.disabled).toBe(true)
      expect(text(ctx.el.querySelector('.gbt-passkey-settings__hint'))).toBe(
        'Finish setting up the authenticator app first.',
      )
      button(ctx.el, 'Add a passkey')!.click()
      await ctx.refresh()
      expect(ctx.el.querySelector('form')).toBeNull()

      ctx.state.setAppFlowActive(false)
      await ctx.refresh()
      expect(button(ctx.el, 'Add a passkey')!.disabled).toBe(false)
      expect(ctx.el.querySelector('.gbt-passkey-settings__hint')).toBeNull()
    })
  })
})

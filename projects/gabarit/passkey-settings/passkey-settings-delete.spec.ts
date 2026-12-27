import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { type Passkey } from '../auth/ports/mfa.port'
import {
  WRONG_PASSWORD,
  text,
  MACBOOK,
  YUBIKEY,
  withKeys,
  KEYS_ONLY,
  setup,
  button,
  buttons,
  primary,
  nameField,
  deleteField,
  fieldError,
  alertText,
  rows,
  row,
  names,
  openAdd,
  toPrompt,
  openDelete,
  submitDelete,
  dialog,
  stubBrowserAroundEach,
} from './testing/passkey-settings-testing'

describe('PasskeySettings', () => {
  stubBrowserAroundEach()

  describe('deleting a key', () => {
    it('opens a password prompt under that key only, with a quiet "Continue", and focuses the field', async () => {
      const ctx = setup()

      ;(
        row(ctx.el, 'p2').querySelector('[data-opener="delete"] button') as HTMLButtonElement
      ).click()
      await ctx.refresh()

      expect(row(ctx.el, 'p2').querySelector('form')).toBeTruthy()
      expect(row(ctx.el, 'p1').querySelector('form')).toBeNull()
      expect(deleteField(ctx.el)!.type).toBe('password')
      expect(deleteField(ctx.el)!.getAttribute('autocomplete')).toBe('current-password')
      expect(document.activeElement).toBe(deleteField(ctx.el))
      expect(text(row(ctx.el, 'p2').querySelector('.gbt-passkey-settings__form-lead'))).toBe(
        'Confirm your password to delete “YubiKey”.',
      )
      expect(button(ctx.el, 'Continue')!.classList).toContain('gbt-button--secondary')
      expect(primary(ctx.el)).toHaveLength(0)
      expect(row(ctx.el, 'p2').querySelector('[data-opener="delete"]')).toBeNull()
      expect(row(ctx.el, 'p1').querySelector('[data-opener="delete"]')).toBeTruthy()
    })

    it('does not open the dialog for an empty password', async () => {
      const ctx = setup()
      await openDelete(ctx, 'p1', '')

      await submitDelete(ctx)

      expect(dialog(ctx)).toBeUndefined()
      expect(fieldError(ctx.el)).toBe('Enter your password')
      expect(document.activeElement).toBe(deleteField(ctx.el))
    })

    it('asks for a confirmation before sending anything, and says honestly that everyone is signed out', async () => {
      const ctx = setup()
      await openDelete(ctx, 'p1')

      await submitDelete(ctx)

      ctx.mfa.calls.expectNone('deletePasskey')
      expect(dialog(ctx)!.heading()).toBe('Delete this passkey?')
      expect(dialog(ctx)!.message()).toBe(
        '“MacBook Touch ID” will no longer let you sign in. You will be signed out of all your devices and will have to sign in again.',
      )
      expect(dialog(ctx)!.confirmLabel()).toBe('Delete')
    })

    it('sets the last-factor warning apart, in a warning alert shown BEFORE "Continue"', async () => {
      const ctx = setup(KEYS_ONLY(MACBOOK))

      await openDelete(ctx, 'p1', '')

      const alert = row(ctx.el, 'p1').querySelector('gbt-alert')!
      expect(text(alert)).toBe(
        'This is your last factor: you will have to set up a new one the next time you sign in.',
      )
      expect(alert.querySelector('[role="alert"]')).toBeTruthy()
      expect(alert.querySelector('[data-variant="warning"]')).toBeTruthy()
    })

    it.each([
      ['another key remains', KEYS_ONLY(MACBOOK, YUBIKEY)],
      ['an authenticator app remains', withKeys(MACBOOK)],
    ])('shows no warning alert when %s', async (_, status) => {
      const ctx = setup(status)

      await openDelete(ctx, 'p1', '')

      expect(ctx.el.querySelector('gbt-alert')).toBeNull()
    })

    it('does not claim "last factor" once the app was enrolled from the sibling card after the load', async () => {
      const ctx = setup(KEYS_ONLY(MACBOOK))
      ctx.state.totpConfirmed()
      await ctx.refresh()
      await openDelete(ctx, 'p1')

      await submitDelete(ctx)

      expect(dialog(ctx)!.message()).not.toContain('last factor')
      expect(ctx.el.querySelector('gbt-alert')).toBeNull()
    })

    it('warns that it is the last factor when the account has no other key and no app', async () => {
      const ctx = setup(KEYS_ONLY(MACBOOK))
      await openDelete(ctx, 'p1')

      await submitDelete(ctx)

      expect(dialog(ctx)!.message()).toContain(
        'This is your last factor: you will have to set up a new one the next time you sign in.',
      )
    })

    it.each([
      ['another key remains', KEYS_ONLY(MACBOOK, YUBIKEY)],
      ['an authenticator app remains', withKeys(MACBOOK)],
    ])('does not claim it is the last factor when %s', async (_, status) => {
      const ctx = setup(status)
      await openDelete(ctx, 'p1')

      await submitDelete(ctx)

      expect(dialog(ctx)!.message()).not.toContain('last factor')
    })

    it('"Cancel" in the dialog keeps the prompt and the password, and refocuses the field', async () => {
      const ctx = setup()
      await openDelete(ctx, 'p1', 'hunter22')
      await submitDelete(ctx)

      dialog(ctx)!.closed.emit()
      await ctx.refresh()

      expect(dialog(ctx)).toBeUndefined()
      expect(deleteField(ctx.el)!.value).toBe('hunter22')
      expect(document.activeElement).toBe(deleteField(ctx.el))
      ctx.mfa.calls.expectNone('deletePasskey')
    })

    it('sends the password on confirmation, then emits sessionRevoked; no token is handed over, the password is dropped', async () => {
      const ctx = setup()
      await openDelete(ctx, 'p1', 'hunter22')
      await submitDelete(ctx)

      dialog(ctx)!.confirmed.emit()
      ctx.fixture.detectChanges()
      expect(dialog(ctx)!.busy()).toBe(true)
      const request = ctx.mfa.calls.expectOne('deletePasskey')
      expect(request.args).toEqual(['p1', 'hunter22'])
      expect(ctx.revoked()).toBe(0)
      request.flush()
      await ctx.refresh()

      expect(ctx.revoked()).toBe(1)
      expect(ctx.auth!.tokens).toEqual([])
      expect(dialog(ctx)).toBeUndefined()
      expect(ctx.component['deletePassword']()).toBe('')
      expect(ctx.component['deleteBusy']()).toBe(false)
      expect(ctx.state.passkeyCount()).toBe(1)
    })

    it('turns inert once the session is revoked (it does not count on sessionRevoked being bound): only "signed out", nothing to press', async () => {
      const ctx = setup()
      await openDelete(ctx, 'p1', 'hunter22')
      await submitDelete(ctx)
      dialog(ctx)!.confirmed.emit()
      ctx.mfa.calls.expectOne('deletePasskey').flush()
      await ctx.refresh()

      expect(text(ctx.el.querySelector('gbt-alert'))).toBe(
        'You have been signed out. Sign in again to continue.',
      )
      expect(rows(ctx.el)).toHaveLength(0)
      expect(ctx.el.querySelectorAll('button')).toHaveLength(0)
      expect(ctx.el.querySelector('form, input')).toBeNull()
      expect(ctx.el.querySelector('.gbt-card__count')).toBeNull()
      expect(document.activeElement).toBe(ctx.el.querySelector('[data-passkeys-anchor]'))
      await expectNoA11yViolations(ctx.el)
    })

    it('escapes the server id of a key in the selectors it focuses (a quote or a backslash does not break them)', async () => {
      const odd: Passkey = { ...YUBIKEY, id: 'p"2\\x' }
      const ctx = setup(withKeys(MACBOOK))
      await toPrompt(ctx, { name: 'YubiKey' })
      ctx.mfa.calls.expectOne('finishPasskeyRegistration').flush(odd)
      await ctx.refresh()

      const added = ctx.el.querySelector<HTMLElement>(`[data-passkey-id="${CSS.escape(odd.id)}"]`)!
      expect(added).toBeTruthy()
      expect(document.activeElement).toBe(added)

      ;(added.querySelector('[data-opener="delete"] button') as HTMLButtonElement).click()
      await ctx.refresh()
      button(added, 'Cancel')!.click()
      await ctx.refresh()

      expect(document.activeElement).toBe(added.querySelector('[data-opener="delete"] button'))
    })

    it('sends the request once even if the dialog confirms twice', async () => {
      const ctx = setup()
      await openDelete(ctx, 'p1')
      await submitDelete(ctx)

      dialog(ctx)!.confirmed.emit()
      dialog(ctx)!.confirmed.emit()

      ctx.mfa.calls.expectOne('deletePasskey')
    })

    it('a wrong password (400) closes the dialog, says so under the field and keeps the prompt; nothing is signed out', async () => {
      const ctx = setup()
      await openDelete(ctx, 'p1', 'nope')
      await submitDelete(ctx)
      dialog(ctx)!.confirmed.emit()

      ctx.mfa.calls.expectOne('deletePasskey').fail(400, WRONG_PASSWORD)
      await ctx.refresh()

      expect(dialog(ctx)).toBeUndefined()
      expect(fieldError(ctx.el)).toBe('Incorrect password')
      expect(row(ctx.el, 'p1').querySelector('form')).toBeTruthy()
      expect(document.activeElement).toBe(deleteField(ctx.el))
      expect(ctx.revoked()).toBe(0)
      expect(rows(ctx.el)).toHaveLength(2)
    })

    it('rolls the busy state back on a server failure or a 429, with a message, keeping the prompt', async () => {
      const ctx = setup()
      await openDelete(ctx, 'p1')
      await submitDelete(ctx)
      dialog(ctx)!.confirmed.emit()
      ctx.mfa.calls.expectOne('deletePasskey').fail(500, {})
      await ctx.refresh()
      expect(alertText(ctx.el)).toBe('The passkey could not be deleted, try again.')
      expect(ctx.component['deleteBusy']()).toBe(false)

      await submitDelete(ctx)
      dialog(ctx)!.confirmed.emit()
      ctx.mfa.calls.expectOne('deletePasskey').fail(429, {})
      await ctx.refresh()

      expect(alertText(ctx.el)).toBe('Too many attempts, try again in a few minutes')
      expect(ctx.revoked()).toBe(0)
    })

    it('takes a key that is already gone (404) off the list without signing anyone out', async () => {
      const ctx = setup()
      await openDelete(ctx, 'p1')
      await submitDelete(ctx)
      dialog(ctx)!.confirmed.emit()

      ctx.mfa.calls.expectOne('deletePasskey').fail(404, { error: 'passkey not found' })
      await ctx.refresh()

      expect(names(ctx.el)).toEqual(['YubiKey'])
      expect(text(ctx.el.querySelector('.gbt-passkey-settings__result'))).toBe(
        'The passkey “MacBook Touch ID” no longer exists.',
      )
      expect(ctx.revoked()).toBe(0)
      expect(ctx.component['deletePassword']()).toBe('')
      expect(document.activeElement).toBe(ctx.el.querySelector('[data-passkeys-anchor]'))
    })

    it('takes a key that is already gone (404) off the shared count too, so the app card stops believing in it', async () => {
      const ctx = setup(withKeys(MACBOOK, YUBIKEY))
      expect(ctx.state.passkeyCount()).toBe(2)
      await openDelete(ctx, 'p1')
      await submitDelete(ctx)
      dialog(ctx)!.confirmed.emit()

      ctx.mfa.calls.expectOne('deletePasskey').fail(404, { error: 'passkey not found' })
      await ctx.refresh()

      expect(ctx.state.passkeyCount()).toBe(1)
    })

    it('"Cancel" closes the prompt, drops the password and gives the focus back to that key\'s button', async () => {
      const ctx = setup()
      await openDelete(ctx, 'p2', 'hunter22')

      button(row(ctx.el, 'p2'), 'Cancel')!.click()
      await ctx.refresh()

      expect(ctx.el.querySelector('form')).toBeNull()
      expect(ctx.component['deletePassword']()).toBe('')
      expect(document.activeElement).toBe(
        row(ctx.el, 'p2').querySelector('[data-opener="delete"] button'),
      )
    })

    it('opening the delete prompt closes the add form and drops its password (one prompt at a time)', async () => {
      const ctx = setup()
      await openAdd(ctx, { password: 'hunter22' })

      ;(
        row(ctx.el, 'p1').querySelector('[data-opener="delete"] button') as HTMLButtonElement
      ).click()
      await ctx.refresh()

      expect(nameField(ctx.el)).toBeNull()
      expect(ctx.component['password']()).toBe('')
      expect(ctx.el.querySelectorAll('form')).toHaveLength(1)
    })

    it('opening the add form closes the delete prompt and drops its password', async () => {
      const ctx = setup()
      await openDelete(ctx, 'p1', 'hunter22')

      button(ctx.el, 'Add a passkey')!.click()
      await ctx.refresh()

      expect(deleteField(ctx.el)).toBeNull()
      expect(ctx.component['deletePassword']()).toBe('')
      expect(ctx.el.querySelectorAll('form')).toHaveLength(1)
      expect(buttons(ctx.el)).toContain('Create the passkey')
    })

    it('drops the delete password when the component is destroyed', async () => {
      const ctx = setup()
      await openDelete(ctx, 'p1', 'hunter22')

      ctx.fixture.destroy()

      expect(ctx.component['deletePassword']()).toBe('')
    })
  })
})

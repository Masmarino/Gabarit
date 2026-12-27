import { By } from '@angular/platform-browser'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { BackupCodes } from '../mfa-enrollment/backup-codes/backup-codes'
import {
  CODES,
  NEW_CODES,
  WRONG_PASSWORD,
  PASSKEY,
  TOO_MANY_ATTEMPTS,
  text,
  setup,
  button,
  buttons,
  primary,
  password,
  codeField,
  fieldError,
  anchor,
  alertText,
  badge,
  dialogOf,
  submitButton,
  type,
  openPrompt,
  submit,
  toScan,
  verifyPortAfterEach,
} from './testing/mfa-settings-testing'

describe('MfaSettings', () => {
  verifyPortAfterEach()

  describe('regenerating the backup codes', () => {
    it('opens a password prompt with a labelled current-password field, and focuses it', async () => {
      const ctx = setup()

      button(ctx.el, 'Regenerate backup codes')!.click()
      await ctx.refresh()

      const field = password(ctx.el)!
      expect(field.type).toBe('password')
      expect(field.getAttribute('autocomplete')).toBe('current-password')
      expect(text(ctx.el.querySelector(`label[for="${field.id}"]`))).toBe('Current password')
      expect(document.activeElement).toBe(field)
      expect(buttons(ctx.el)).toEqual(expect.arrayContaining(['Regenerate', 'Cancel']))
      expect(button(ctx.el, 'Regenerate backup codes')).toBeUndefined()
      expect(primary(ctx.el).map((b) => text(b))).toEqual(['Regenerate'])
    })

    it('does not send an empty password', async () => {
      const ctx = setup()
      button(ctx.el, 'Regenerate backup codes')!.click()
      await ctx.refresh()

      await submit(ctx)

      ctx.port.calls.expectNone('regenerate')
      expect(fieldError(ctx.el)).toBe('Enter your password')
      expect(document.activeElement).toBe(password(ctx.el))
    })

    it('sends the password, then shows the ten new codes, dropping the password', async () => {
      const ctx = setup()
      await openPrompt(ctx, 'Regenerate backup codes', 'hunter22')

      await submit(ctx)
      const call = ctx.port.calls.expectOne('regenerate')
      expect(call.args).toEqual(['hunter22'])
      call.flush({ backupCodes: NEW_CODES })
      await ctx.refresh()

      const codes = ctx.fixture.debugElement.query(By.directive(BackupCodes))
        .componentInstance as BackupCodes
      expect(codes.codes()).toEqual(NEW_CODES)
      expect(text(ctx.el)).toContain('The old codes no longer work')
      expect(document.activeElement).toBe(anchor(ctx.el))
      expect(ctx.component['password']()).toBe('')
      expect(ctx.el.querySelector('form')).toBeNull()
    })

    it('shows a spinner and ignores a second submit while the request runs', async () => {
      const ctx = setup()
      await openPrompt(ctx, 'Regenerate backup codes')

      await submit(ctx)
      await submit(ctx)

      ctx.port.calls.expectOne('regenerate')
      expect(submitButton(ctx, 'Regenerate').loading()).toBe(true)
    })

    it('says "Incorrect password" under the field on a 400, keeps the form and the focus, and rolls the spinner back', async () => {
      const ctx = setup()
      await openPrompt(ctx, 'Regenerate backup codes', 'nope')

      await submit(ctx)
      ctx.port.calls.expectOne('regenerate').fail(400, WRONG_PASSWORD)
      await ctx.refresh()

      expect(fieldError(ctx.el)).toBe('Incorrect password')
      expect(ctx.el.querySelector('form')).toBeTruthy()
      expect(ctx.el.querySelector('gbt-backup-codes')).toBeNull()
      expect(document.activeElement).toBe(password(ctx.el))
      expect(submitButton(ctx, 'Regenerate').loading()).toBe(false)
    })

    it('clears the wrong-password message as soon as the user types again', async () => {
      const ctx = setup()
      await openPrompt(ctx, 'Regenerate backup codes', 'nope')
      await submit(ctx)
      ctx.port.calls.expectOne('regenerate').fail(400, WRONG_PASSWORD)
      await ctx.refresh()

      type(password(ctx.el)!, 'nope2')
      await ctx.refresh()

      expect(fieldError(ctx.el)).toBeUndefined()
    })

    it('says to wait on a 429 and gives a generic message on any other failure, keeping the form', async () => {
      const ctx = setup()
      await openPrompt(ctx, 'Regenerate backup codes')

      await submit(ctx)
      ctx.port.calls.expectOne('regenerate').fail(429, {})
      await ctx.refresh()
      expect(alertText(ctx.el)).toBe(TOO_MANY_ATTEMPTS)
      expect(fieldError(ctx.el)).toBeUndefined()

      await submit(ctx)
      ctx.port.calls.expectOne('regenerate').fail(500, {})
      await ctx.refresh()
      expect(alertText(ctx.el)).toBe('The backup codes could not be regenerated, try again.')
      expect(ctx.el.querySelector('form')).toBeTruthy()
    })

    it('"Cancel" closes the prompt, drops the password and gives the focus back to the opener', async () => {
      const ctx = setup()
      await openPrompt(ctx, 'Regenerate backup codes', 'hunter22')

      button(ctx.el, 'Cancel')!.click()
      await ctx.refresh()

      expect(ctx.el.querySelector('form')).toBeNull()
      expect(ctx.component['password']()).toBe('')
      expect(document.activeElement).toBe(button(ctx.el, 'Regenerate backup codes'))
    })

    it('needs the acknowledgement before "Done", which then goes back to the enabled state with ten codes left, without asking the server again', async () => {
      const ctx = setup({ totpEnabled: true, backupCodesRemaining: 2 })
      await openPrompt(ctx, 'Regenerate backup codes')
      await submit(ctx)
      ctx.port.calls.expectOne('regenerate').flush({ backupCodes: NEW_CODES })
      await ctx.refresh()

      expect(button(ctx.el, 'Done')!.disabled).toBe(true)
      button(ctx.el, 'Done')!.click()
      await ctx.refresh()
      expect(ctx.el.querySelector('gbt-backup-codes')).toBeTruthy()

      ctx.component['acknowledged'].set(true)
      await ctx.refresh()
      button(ctx.el, 'Done')!.click()
      await ctx.refresh()

      expect(ctx.el.querySelector('gbt-backup-codes')).toBeNull()
      expect(text(ctx.el.querySelector('.gbt-mfa-settings__codes-left'))).toContain(
        '10 backup codes left',
      )
      expect(ctx.el.querySelector('[data-tone="warning"]')).toBeNull()
      expect(document.activeElement, 'the enabled state opens on its status line').toBe(
        anchor(ctx.el),
      )
      expect(ctx.component['backupCodes']()).toEqual([])
      ctx.port.calls.expectNone('status')
    })
  })

  describe("resetting the factor (the port's disable)", () => {
    it('opens the password prompt with a quiet "Continue" (the dialog carries the red one) and no primary button', async () => {
      const ctx = setup()

      button(ctx.el, 'Reset')!.click()
      await ctx.refresh()

      expect(document.activeElement).toBe(password(ctx.el))
      expect(button(ctx.el, 'Continue')!.classList).toContain('gbt-button--secondary')
      expect(ctx.el.querySelector('.gbt-button--danger')).toBeNull()
      expect(primary(ctx.el)).toHaveLength(0)
    })

    it('asks for a confirmation before sending anything, and "Cancel" in the dialog keeps the form and the password', async () => {
      const ctx = setup()
      await openPrompt(ctx, 'Reset', 'hunter22')

      await submit(ctx)
      expect(ctx.el.querySelector('gbt-confirm-danger-modal')).toBeTruthy()
      ctx.port.calls.expectNone('disable')

      dialogOf(ctx).closed.emit()
      await ctx.refresh()

      expect(ctx.el.querySelector('gbt-confirm-danger-modal')).toBeNull()
      expect(password(ctx.el)?.value).toBe('hunter22')
      ctx.port.calls.expectNone('disable')
    })

    it('does not open the dialog for an empty password', async () => {
      const ctx = setup()
      button(ctx.el, 'Reset')!.click()
      await ctx.refresh()

      await submit(ctx)

      expect(ctx.el.querySelector('gbt-confirm-danger-modal')).toBeNull()
      expect(fieldError(ctx.el)).toBe('Enter your password')
    })

    it('says honestly what will happen in the confirmation', async () => {
      const ctx = setup()
      await openPrompt(ctx, 'Reset')

      await submit(ctx)

      const dialog = dialogOf(ctx)
      expect(dialog.heading()).toBe('Reset two-factor authentication?')
      expect(dialog.message()).toBe(
        'You will be signed out and will have to set up a new authenticator app the next time you sign in.',
      )
      expect(dialog.confirmLabel()).toBe('Reset')
    })

    it('sends the password on confirmation, then emits sessionRevoked (the application signs out and leaves)', async () => {
      const ctx = setup()
      await openPrompt(ctx, 'Reset', 'hunter22')
      await submit(ctx)

      const dialog = dialogOf(ctx)
      dialog.confirmed.emit()
      ctx.fixture.detectChanges()
      expect(dialog.busy()).toBe(true)
      const call = ctx.port.calls.expectOne('disable')
      expect(call.args).toEqual(['hunter22'])
      expect(ctx.revoked).toBe(0)
      call.flush()
      await ctx.refresh()

      expect(ctx.revoked).toBe(1)
      expect(ctx.el.querySelector('gbt-confirm-danger-modal')).toBeNull()
      expect(ctx.el.querySelector('form')).toBeNull()
      expect(ctx.component['password']()).toBe('')
      expect(ctx.component['busy']()).toBe(false)
    })

    it('turns inert once the session is revoked (it does not count on sessionRevoked being bound): only "signed out", nothing to press', async () => {
      const ctx = setup()
      await openPrompt(ctx, 'Reset', 'hunter22')
      await submit(ctx)
      dialogOf(ctx).confirmed.emit()
      ctx.port.calls.expectOne('disable').flush()
      await ctx.refresh()

      expect(text(ctx.el.querySelector('gbt-alert'))).toBe(
        'You have been signed out. Sign in again to continue.',
      )
      expect(ctx.el.querySelectorAll('button')).toHaveLength(0)
      expect(ctx.el.querySelector('form, input')).toBeNull()
      expect(text(ctx.el)).not.toContain('App configured')
      expect(document.activeElement).toBe(anchor(ctx.el))
      await expectNoA11yViolations(ctx.el)
    })

    it('a wrong password (400) closes the dialog, says so under the field and keeps the form; the session is not revoked', async () => {
      const ctx = setup()
      await openPrompt(ctx, 'Reset', 'nope')
      await submit(ctx)
      dialogOf(ctx).confirmed.emit()

      ctx.port.calls.expectOne('disable').fail(400, WRONG_PASSWORD)
      await ctx.refresh()

      expect(ctx.el.querySelector('gbt-confirm-danger-modal')).toBeNull()
      expect(fieldError(ctx.el)).toBe('Incorrect password')
      expect(ctx.el.querySelector('form')).toBeTruthy()
      expect(document.activeElement).toBe(password(ctx.el))
      expect(ctx.revoked).toBe(0)
      expect(badge(ctx.el)).toBe('On')
    })

    it('rolls the busy state back on a server failure and keeps the form, with a generic message (429: wait)', async () => {
      const ctx = setup()
      await openPrompt(ctx, 'Reset')

      await submit(ctx)
      dialogOf(ctx).confirmed.emit()
      ctx.port.calls.expectOne('disable').fail(500, {})
      await ctx.refresh()
      expect(alertText(ctx.el)).toBe('Two-factor authentication could not be reset, try again.')
      expect(ctx.el.querySelector('gbt-confirm-danger-modal')).toBeNull()
      expect(ctx.component['busy']()).toBe(false)

      await submit(ctx)
      dialogOf(ctx).confirmed.emit()
      ctx.port.calls.expectOne('disable').fail(429, {})
      await ctx.refresh()
      expect(alertText(ctx.el)).toBe(TOO_MANY_ATTEMPTS)
      expect(ctx.revoked).toBe(0)
    })

    it('sends the request once even if the dialog confirms twice', async () => {
      const ctx = setup()
      await openPrompt(ctx, 'Reset')
      await submit(ctx)
      const dialog = dialogOf(ctx)

      dialog.confirmed.emit()
      dialog.confirmed.emit()

      ctx.port.calls.expectOne('disable')
    })
  })

  describe('one prompt at a time across the two cards', () => {
    it('claims the form for the app card when a prompt opens', async () => {
      const ctx = setup()

      button(ctx.el, 'Regenerate backup codes')!.click()
      await ctx.refresh()

      expect(ctx.state.formOwner()).toBe('app')
    })

    it('closes an open prompt quietly (password dropped, dialog gone) when the passkeys card takes the ownership', async () => {
      const ctx = setup()
      await openPrompt(ctx, 'Reset', 'hunter22')
      await submit(ctx)
      expect(ctx.el.querySelector('gbt-confirm-danger-modal')).toBeTruthy()

      ctx.state.claimForm('passkeys')
      await ctx.refresh()

      expect(ctx.el.querySelector('form')).toBeNull()
      expect(ctx.el.querySelector('gbt-confirm-danger-modal')).toBeNull()
      expect(ctx.component['password']()).toBe('')
      expect(button(ctx.el, 'Reset')).toBeTruthy()
    })

    it('never interrupts the enrolment on screen', async () => {
      const ctx = setup({ totpEnabled: false, backupCodesRemaining: 0 })
      await toScan(ctx)

      ctx.state.claimForm('passkeys')
      await ctx.refresh()

      expect(ctx.el.querySelector('gbt-totp-qr')).toBeTruthy()
    })

    it('tells the shared state while it is in its enrolment or showing its codes, and when it is done or destroyed', async () => {
      const ctx = setup({ totpEnabled: false, backupCodesRemaining: 0 })
      await ctx.refresh()
      expect(ctx.state.appFlowActive()).toBe(false)

      await toScan(ctx)
      expect(ctx.state.appFlowActive()).toBe(true)
      type(codeField(ctx.el)!, '123456')
      await ctx.refresh()
      await submit(ctx)
      ctx.port.calls.expectOne('confirm').flush({ backupCodes: CODES })
      await ctx.refresh()
      expect(ctx.state.appFlowActive(), 'the codes step too').toBe(true)
      ctx.component['acknowledged'].set(true)
      await ctx.refresh()
      button(ctx.el, 'Done')!.click()
      await ctx.refresh()
      expect(ctx.state.appFlowActive()).toBe(false)

      await toScan(ctx).catch(() => undefined)
      ctx.fixture.destroy()
      expect(ctx.state.appFlowActive()).toBe(false)
    })

    it('titles the running app "App configured", beside "On"', () => {
      const { el } = setup()

      expect(text(el.querySelector('.gbt-mfa-settings__row-title'))).toBe('App configured')
      expect(text(el.querySelector('gbt-badge'))).toBe('On')
    })

    it('shares what it read with the passkeys card', () => {
      const ctx = setup({ totpEnabled: true, backupCodesRemaining: 8, passkeys: [PASSKEY] })

      expect(ctx.state.passkeyCount()).toBe(1)
      expect(ctx.state.totpEnabled()).toBe(true)
    })
  })
})

import { By } from '@angular/platform-browser'
import { Badge } from '../badge/badge'
import { BackupCodes } from '../mfa-enrollment/backup-codes/backup-codes'
import { FAKE_QR_DATA_URL } from '../auth/testing/fake-ports'
import {
  OTPAUTH,
  CODES,
  NEW_CODES,
  WRONG_PASSWORD,
  INVALID_CODE,
  PASSKEY,
  TOO_MANY_ATTEMPTS,
  text,
  SetupStatus,
  setup,
  button,
  primary,
  password,
  codeField,
  fieldError,
  anchor,
  alertText,
  badge,
  dialogOf,
  type,
  openPrompt,
  submit,
  toScan,
  toEnrolledCodes,
  verifyPortAfterEach,
} from './testing/mfa-settings-testing'

describe('MfaSettings', () => {
  verifyPortAfterEach()

  describe('enrolling from the account', () => {
    it('shows the mandatory warning and a single primary "Set up now" when there is no factor', () => {
      const { el } = setup({ totpEnabled: false, backupCodesRemaining: 0 })

      expect(text(el)).toContain(
        'Two-factor authentication is required: you will have to set it up the next time you sign in.',
      )
      const warning = el.querySelector('gbt-alert .gbt-alert')!
      expect(warning.getAttribute('data-variant')).toBe('warning')
      expect(warning.hasAttribute('role')).toBe(false)
      expect(warning.hasAttribute('aria-live')).toBe(false)
      expect(primary(el).map((b) => text(b))).toEqual(['Set up now'])
      expect(el.querySelector('.gbt-mfa-settings__codes-left')).toBeNull()
    })

    it('asks for the password first, then shows the QR, the secret and a code field', async () => {
      const ctx = setup({ totpEnabled: false, backupCodesRemaining: 0 })
      await openPrompt(ctx, 'Set up now', 'hunter22')
      expect(primary(ctx.el).map((b) => text(b))).toEqual(['Continue'])

      await submit(ctx)
      const call = ctx.port.calls.expectOne('enroll')
      expect(call.args).toEqual(['hunter22'])
      call.flush({ secret: 'JBSWY3DPEHPK3PXP', otpauthUrl: OTPAUTH })
      await ctx.refresh()

      expect(ctx.el.querySelector('gbt-totp-qr')).toBeTruthy()
      expect(
        document.activeElement,
        'the scan step opens on its instruction line, not on the code field',
      ).toBe(anchor(ctx.el))
      expect(ctx.el.querySelector('gbt-totp-qr img')?.getAttribute('src')).toBe(FAKE_QR_DATA_URL)
      expect(ctx.render.mock.calls[0][0]).toBe(OTPAUTH)
      expect(ctx.component['password']()).toBe('')
      expect(text(ctx.el.querySelector('label[for^="gbt-mfa-settings-"][for$="-code"]'))).toBe(
        '6-digit code',
      )
      expect(codeField(ctx.el)!.getAttribute('autocomplete')).toBe('one-time-code')
      expect(codeField(ctx.el)!.getAttribute('inputmode')).toBe('numeric')
      expect(codeField(ctx.el)!.getAttribute('spellcheck')).toBe('false')
      expect(codeField(ctx.el)!.getAttribute('autocapitalize')).toBe('off')
      expect(codeField(ctx.el)!.getAttribute('enterkeyhint')).toBe('go')
      expect(primary(ctx.el).map((b) => text(b))).toEqual(['Activate'])
    })

    it('a wrong password at the start is shown under the field and the form is kept', async () => {
      const ctx = setup({ totpEnabled: false, backupCodesRemaining: 0 })
      await openPrompt(ctx, 'Set up now', 'nope')

      await submit(ctx)
      ctx.port.calls.expectOne('enroll').fail(400, WRONG_PASSWORD)
      await ctx.refresh()

      expect(fieldError(ctx.el)).toBe('Incorrect password')
      expect(ctx.el.querySelector('gbt-totp-qr')).toBeNull()
      expect(document.activeElement).toBe(password(ctx.el))
    })

    it('a server failure at the start keeps the form with a generic message', async () => {
      const ctx = setup({ totpEnabled: false, backupCodesRemaining: 0 })
      await openPrompt(ctx, 'Set up now')

      await submit(ctx)
      ctx.port.calls.expectOne('enroll').fail(500, {})
      await ctx.refresh()

      expect(alertText(ctx.el)).toBe('The setup could not start, try again.')
      expect(ctx.component['busy']()).toBe(false)
    })

    it('does not send an empty code', async () => {
      const ctx = setup({ totpEnabled: false, backupCodesRemaining: 0 })
      await toScan(ctx)

      await submit(ctx)

      ctx.port.calls.expectNone('confirm')
      expect(fieldError(ctx.el)).toBe('Enter the 6-digit code from your app')
      expect(document.activeElement).toBe(codeField(ctx.el))
    })

    it('sends the code without its spaces and shows the codes, dropping the secret and the code', async () => {
      const ctx = setup({ totpEnabled: false, backupCodesRemaining: 0 })
      await toScan(ctx)
      type(codeField(ctx.el)!, '123 456')
      await ctx.refresh()

      await submit(ctx)
      const call = ctx.port.calls.expectOne('confirm')
      expect(call.args).toEqual(['123456'])
      call.flush({ backupCodes: CODES })
      await ctx.refresh()

      expect(ctx.el.querySelector('gbt-totp-qr')).toBeNull()
      expect(ctx.component['secret']()).toBe('')
      expect(ctx.component['otpauthUrl']()).toBe('')
      expect(ctx.component['code']()).toBe('')
      const codes = ctx.fixture.debugElement.query(By.directive(BackupCodes))
        .componentInstance as BackupCodes
      expect(codes.codes()).toEqual(CODES)
      expect(text(ctx.el)).toContain('Two-factor authentication is on')
      expect(document.activeElement).toBe(anchor(ctx.el))
      expect(primary(ctx.el).map((b) => text(b))).toEqual(['Done'])
      expect(ctx.state.totpEnabled(), 'the passkeys card learns the app is on').toBe(true)
    })

    it('a refused code (400 "invalid code") says "Incorrect code" under the field, empties it and keeps the scan', async () => {
      const ctx = setup({ totpEnabled: false, backupCodesRemaining: 0 })
      await toScan(ctx)
      type(codeField(ctx.el)!, '000000')
      await ctx.refresh()

      await submit(ctx)
      ctx.port.calls.expectOne('confirm').fail(400, INVALID_CODE)
      await ctx.refresh()

      expect(fieldError(ctx.el)).toBe('Incorrect code')
      expect(codeField(ctx.el)!.value).toBe('')
      expect(ctx.el.querySelector('gbt-totp-qr')).toBeTruthy()
      expect(document.activeElement).toBe(codeField(ctx.el))
      expect(ctx.component['busy']()).toBe(false)
    })

    it('says to wait on a 429 (code kept) and gives a generic message on any other failure', async () => {
      const ctx = setup({ totpEnabled: false, backupCodesRemaining: 0 })
      await toScan(ctx)
      type(codeField(ctx.el)!, '123456')
      await ctx.refresh()

      await submit(ctx)
      ctx.port.calls.expectOne('confirm').fail(429, {})
      await ctx.refresh()
      expect(alertText(ctx.el)).toBe(TOO_MANY_ATTEMPTS)
      expect(codeField(ctx.el)!.value).toBe('123456')

      await submit(ctx)
      ctx.port.calls.expectOne('confirm').fail(400, { error: 'no TOTP enrolment to confirm' })
      await ctx.refresh()
      expect(alertText(ctx.el)).toBe('Activation failed, try again.')
    })

    it('"Cancel" on the scan drops the secret and goes back to the disabled state', async () => {
      const ctx = setup({ totpEnabled: false, backupCodesRemaining: 0 })
      await toScan(ctx)

      button(ctx.el, 'Cancel')!.click()
      await ctx.refresh()

      expect(ctx.el.querySelector('gbt-totp-qr')).toBeNull()
      expect(ctx.component['secret']()).toBe('')
      expect(button(ctx.el, 'Set up now')).toBeTruthy()
      expect(document.activeElement).toBe(button(ctx.el, 'Set up now'))
    })

    it('after the acknowledgement, "Done" shows the enabled state with the ten codes', async () => {
      const ctx = setup({ totpEnabled: false, backupCodesRemaining: 0 })
      await toEnrolledCodes(ctx)

      expect(button(ctx.el, 'Done')!.disabled).toBe(true)
      ctx.component['acknowledged'].set(true)
      await ctx.refresh()
      button(ctx.el, 'Done')!.click()
      await ctx.refresh()

      expect(badge(ctx.el)).toBe('On')
      expect(text(ctx.el.querySelector('.gbt-mfa-settings__codes-left'))).toContain(
        '10 backup codes left',
      )
      expect(ctx.component['backupCodes']()).toEqual([])
      expect(document.activeElement).toBe(anchor(ctx.el))
    })
  })

  describe('with a passkey on the account (the app becomes optional)', () => {
    const PASSKEY_ONLY: SetupStatus = {
      totpEnabled: false,
      backupCodesRemaining: 10,
      passkeys: [PASSKEY],
    }
    const BOTH: SetupStatus = { totpEnabled: true, backupCodesRemaining: 8, passkeys: [PASSKEY] }

    it('does not say two-factor authentication is missing: no mandatory warning, no "Set up now"', () => {
      const { el } = setup(PASSKEY_ONLY)

      expect(text(el)).not.toContain('Two-factor authentication is required')
      expect(button(el, 'Set up now')).toBeUndefined()
      expect(el.querySelector('gbt-alert')).toBeNull()
    })

    it('says no app is set up, that it is optional, and offers to add one (secondary: the passkeys card owns the primary)', () => {
      const { el, fixture } = setup(PASSKEY_ONLY)

      expect(text(el)).toContain('No app configured')
      expect(text(fixture.debugElement.query(By.directive(Badge)).nativeElement)).toBe('Optional')
      expect(text(el)).toContain('Your passkey is enough to sign in.')
      expect(button(el, 'Add an app')!.classList).toContain('gbt-button--secondary')
      expect(primary(el)).toHaveLength(0)
    })

    it('still shows the backup codes (they work with any factor), warns when few are left, and offers no reset of an app that is not there', () => {
      const { el } = setup({ ...PASSKEY_ONLY, backupCodesRemaining: 2 })

      const line = el.querySelector('.gbt-mfa-settings__codes-left')!
      expect(text(line)).toContain('2 backup codes left')
      expect(line.getAttribute('data-tone')).toBe('warning')
      expect(button(el, 'Regenerate backup codes')).toBeTruthy()
      expect(button(el, 'Reset')).toBeUndefined()
      expect(button(el, 'Remove')).toBeUndefined()
    })

    it('can regenerate the codes with the password, as ever', async () => {
      const ctx = setup(PASSKEY_ONLY)
      await openPrompt(ctx, 'Regenerate backup codes')

      await submit(ctx)
      ctx.port.calls.expectOne('regenerate').flush({ backupCodes: NEW_CODES })
      await ctx.refresh()

      expect(ctx.el.querySelector('gbt-backup-codes')).toBeTruthy()
    })

    it('adds an app: password, scan, code, backup codes, then the app is "On" beside the passkey', async () => {
      const ctx = setup(PASSKEY_ONLY)
      await openPrompt(ctx, 'Add an app', 'hunter22')
      expect(document.activeElement).toBe(password(ctx.el))

      await submit(ctx)
      ctx.port.calls.expectOne('enroll').flush({ secret: 'JBSWY3DPEHPK3PXP', otpauthUrl: OTPAUTH })
      await ctx.refresh()
      type(codeField(ctx.el)!, '123456')
      await ctx.refresh()
      await submit(ctx)
      ctx.port.calls.expectOne('confirm').flush({ backupCodes: CODES })
      await ctx.refresh()
      ctx.component['acknowledged'].set(true)
      await ctx.refresh()
      button(ctx.el, 'Done')!.click()
      await ctx.refresh()

      expect(badge(ctx.el)).toBe('On')
      expect(button(ctx.el, 'Remove')).toBeTruthy()
      expect(text(ctx.el)).not.toContain('No app configured')
    })

    it('cancelling the scan goes back to the ordinary state, not to the mandatory warning', async () => {
      const ctx = setup(PASSKEY_ONLY)
      await openPrompt(ctx, 'Add an app')
      await submit(ctx)
      ctx.port.calls.expectOne('enroll').flush({ secret: 'JBSWY3DPEHPK3PXP', otpauthUrl: OTPAUTH })
      await ctx.refresh()

      button(ctx.el, 'Cancel')!.click()
      await ctx.refresh()

      expect(text(ctx.el)).toContain('No app configured')
      expect(text(ctx.el)).not.toContain('Two-factor authentication is required')
      expect(document.activeElement).toBe(button(ctx.el, 'Add an app'))
    })

    it('leaves the mandatory warning as soon as a passkey is added elsewhere on the page (no factor before)', async () => {
      const ctx = setup({ totpEnabled: false, backupCodesRemaining: 0 })
      expect(text(ctx.el)).toContain('Two-factor authentication is required')

      ctx.state.passkeyAdded()
      await ctx.refresh()

      expect(text(ctx.el)).not.toContain('Two-factor authentication is required')
      expect(text(ctx.el)).toContain('No app configured')
    })

    it('with the app AND a passkey, removing the app says the passkey stays the way in (still signs out everywhere)', async () => {
      const ctx = setup(BOTH)

      expect(text(ctx.el)).toContain('Remove the authenticator app')
      expect(button(ctx.el, 'Reset')).toBeUndefined()
      await openPrompt(ctx, 'Remove')
      expect(text(ctx.el.querySelector('.gbt-mfa-settings__prompt-lead'))).toBe(
        'Confirm your password to remove your authenticator app.',
      )
      await submit(ctx)

      const dialog = dialogOf(ctx)
      expect(dialog.heading()).toBe('Remove the authenticator app?')
      expect(dialog.message()).toBe(
        'You will be signed out of all your devices. You will sign in again with your passkey, without an app.',
      )
      expect(dialog.confirmLabel()).toBe('Remove')
      dialog.confirmed.emit()
      const call = ctx.port.calls.expectOne('disable')
      expect(call.args).toEqual(['hunter22'])
      call.flush()
      await ctx.refresh()
      expect(ctx.revoked).toBe(1)
    })

    it('keeps the "required" wording of the reset when the app is the only factor', () => {
      const { el } = setup({ totpEnabled: true, backupCodesRemaining: 8 })

      expect(text(el)).toContain('Reset two-factor authentication')
      expect(text(el)).toContain('will have to set up a new one the next time you sign in')
      expect(button(el, 'Reset')).toBeTruthy()
    })

    it('has at most one primary button, in every state', async () => {
      const ctx = setup(PASSKEY_ONLY)
      expect(primary(ctx.el).length).toBeLessThanOrEqual(1)
      await openPrompt(ctx, 'Add an app')
      expect(primary(ctx.el).map((b) => text(b))).toEqual(['Continue'])
    })
  })

  describe('leaving the codes step', () => {
    const leaves = () => {
      const event = new Event('beforeunload', { cancelable: true })
      window.dispatchEvent(event)
      return event.defaultPrevented
    }

    it('warns on the page (until acknowledged) that the codes must be saved before leaving', async () => {
      const ctx = setup({ totpEnabled: false, backupCodesRemaining: 0 })
      await toEnrolledCodes(ctx)

      expect(text(ctx.el)).toContain('Do not leave this page before you have saved them')
      const warning = ctx.el.querySelector('gbt-alert .gbt-alert')!
      expect(warning.getAttribute('data-variant')).toBe('warning')
      expect(warning.hasAttribute('role')).toBe(false)
      ctx.component['acknowledged'].set(true)
      await ctx.refresh()
      expect(text(ctx.el)).not.toContain('Do not leave this page')
    })

    it('asks the browser to confirm closing or reloading while the codes are not acknowledged, and stops once they are', async () => {
      const ctx = setup({ totpEnabled: false, backupCodesRemaining: 0 })
      expect(leaves()).toBe(false)
      await toEnrolledCodes(ctx)
      expect(leaves()).toBe(true)

      ctx.component['acknowledged'].set(true)
      await ctx.refresh()
      expect(leaves()).toBe(false)
    })

    it('removes the browser prompt when the component is destroyed on the codes step', async () => {
      const ctx = setup({ totpEnabled: false, backupCodesRemaining: 0 })
      await toEnrolledCodes(ctx)
      expect(leaves()).toBe(true)

      ctx.fixture.destroy()

      expect(leaves()).toBe(false)
    })
  })
})

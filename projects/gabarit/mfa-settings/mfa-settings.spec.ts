import { By } from '@angular/platform-browser'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { Badge } from '../badge/badge'
import { BackupCodes } from '../mfa-enrollment/backup-codes/backup-codes'
import {
  WRONG_PASSWORD,
  INVALID_CODE,
  PASSKEY,
  text,
  setup,
  button,
  primary,
  password,
  codeField,
  fieldError,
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

  describe('loading and failing', () => {
    it('asks for the status and shows a busy placeholder meanwhile', () => {
      const ctx = setup('pending')

      expect(ctx.el.querySelector('[aria-busy="true"]')).toBeTruthy()
      expect(text(ctx.el.querySelector('[role="status"]'))).toBe(
        'Loading two-factor authentication…',
      )
      ctx.port.calls.expectOne('status')
    })

    it('announces the loading from a status that no aria-busy element contains (it would be kept quiet)', () => {
      const ctx = setup('pending')

      const statuses = Array.from(ctx.el.querySelectorAll('[role="status"]'))
      expect(statuses.map((status) => text(status))).toContain('Loading two-factor authentication…')
      for (const status of statuses) {
        expect(status.closest('[aria-busy="true"]')).toBeNull()
      }
      ctx.port.calls.expectOne('status')
    })

    it('says it could not be loaded and retries on "Retry"', async () => {
      const ctx = setup('failed')

      const failed = ctx.el.querySelector('gbt-alert .gbt-alert')
      expect(text(failed)).toContain('Two-factor authentication could not be loaded.')
      expect(failed?.getAttribute('data-variant')).toBe('error')
      expect(failed?.getAttribute('role')).toBe('alert')
      expect(failed?.getAttribute('aria-live')).toBeNull()
      expect(failed?.querySelector('button')?.textContent?.trim()).toBe('Retry')
      expect(ctx.el.querySelectorAll('[role="alert"]')).toHaveLength(1)
      button(ctx.el, 'Retry')!.click()
      ctx.fixture.detectChanges()
      expect(ctx.el.querySelector('[aria-busy="true"]')).toBeTruthy()
      ctx.port.calls
        .expectOne('status')
        .flush({ totpEnabled: true, backupCodesRemaining: 10, passkeys: [] })
      ctx.fixture.detectChanges()

      expect(badge(ctx.el)).toBe('On')
    })
  })

  describe('enabled', () => {
    it('shows the success badge "On" and how many backup codes are left', () => {
      const { el, fixture } = setup({ totpEnabled: true, backupCodesRemaining: 8 })

      const found = fixture.debugElement.query(By.directive(Badge))
      expect(text(found.nativeElement)).toBe('On')
      expect((found.componentInstance as Badge).variant()).toBe('success')
      expect(text(el.querySelector('.gbt-mfa-settings__codes-left'))).toContain(
        '8 backup codes left',
      )
      expect(el.querySelector('[data-tone="warning"]')).toBeNull()
    })

    it.each([
      [3, '3 backup codes left'],
      [1, '1 backup code left'],
      [0, 'No backup codes left'],
    ])(
      'warns (with words and icon, not colour alone) when %i codes are left',
      (remaining, expected) => {
        const { el } = setup({ totpEnabled: true, backupCodesRemaining: remaining })

        const line = el.querySelector('.gbt-mfa-settings__codes-left')!
        expect(line.getAttribute('data-tone')).toBe('warning')
        expect(text(line)).toContain(expected)
        expect(text(line)).toContain(
          'Regenerate some so that you do not lose access to your account.',
        )
        expect(line.querySelector('gbt-icon')).toBeTruthy()
      },
    )

    it('does not warn with 4 codes left', () => {
      const { el } = setup({ totpEnabled: true, backupCodesRemaining: 4 })

      expect(
        el.querySelector('.gbt-mfa-settings__codes-left')?.getAttribute('data-tone'),
      ).toBeNull()
    })

    it('offers "Regenerate backup codes" and "Reset" (both quiet secondary: the red belongs to the dialog), and no primary button', () => {
      const { el } = setup()

      expect(button(el, 'Regenerate backup codes')!.classList).toContain('gbt-button--secondary')
      expect(button(el, 'Reset')!.classList).toContain('gbt-button--secondary')
      expect(el.querySelector('.gbt-button--danger')).toBeNull()
      expect(primary(el)).toHaveLength(0)
      expect(el.querySelector('form')).toBeNull()
    })
  })

  describe('the low-codes threshold (lowCodesThreshold input)', () => {
    it('warns from the given count down', () => {
      const { el } = setup({ totpEnabled: true, backupCodesRemaining: 5 }, { lowCodesThreshold: 5 })

      expect(el.querySelector('.gbt-mfa-settings__codes-left')?.getAttribute('data-tone')).toBe(
        'warning',
      )
    })

    it('does not warn above it', () => {
      const { el } = setup({ totpEnabled: true, backupCodesRemaining: 3 }, { lowCodesThreshold: 2 })

      const line = el.querySelector('.gbt-mfa-settings__codes-left')!
      expect(line.getAttribute('data-tone')).toBeNull()
      expect(line.querySelector('gbt-icon')).toBeNull()
      expect(text(line)).not.toContain('Regenerate some')
    })
  })

  describe('robustness', () => {
    it('opens one prompt at a time: opening another closes the first and drops its password', async () => {
      const ctx = setup()
      await openPrompt(ctx, 'Regenerate backup codes', 'hunter22')
      expect(button(ctx.el, 'Reset')).toBeTruthy()

      button(ctx.el, 'Reset')!.click()
      await ctx.refresh()

      expect(ctx.el.querySelectorAll('form')).toHaveLength(1)
      expect(password(ctx.el)!.value).toBe('')
      expect(button(ctx.el, 'Regenerate backup codes')).toBeTruthy()
      expect(button(ctx.el, 'Continue')).toBeTruthy()
    })

    it('has at most one primary button in each state', async () => {
      const enabled = setup()
      expect(primary(enabled.el).length).toBeLessThanOrEqual(1)
      await openPrompt(enabled, 'Regenerate backup codes')
      expect(primary(enabled.el).length).toBeLessThanOrEqual(1)
    })

    it('keeps the same references for what it binds to its children across change detection (no fresh literals)', async () => {
      const ctx = setup({ totpEnabled: false, backupCodesRemaining: 0 })
      await toEnrolledCodes(ctx)

      const codes = () =>
        (
          ctx.fixture.debugElement.query(By.directive(BackupCodes)).componentInstance as BackupCodes
        ).codes()
      const first = codes()
      ctx.fixture.detectChanges()
      ctx.fixture.detectChanges()

      expect(codes()).toBe(first)
    })

    it('empties every secret when it is destroyed', async () => {
      const ctx = setup({ totpEnabled: false, backupCodesRemaining: 0 })
      await toEnrolledCodes(ctx)
      ctx.component['password'].set('leftover')

      ctx.fixture.destroy()

      expect(ctx.component['password']()).toBe('')
      expect(ctx.component['backupCodes']()).toEqual([])
      expect(ctx.component['code']()).toBe('')
      expect(ctx.component['secret']()).toBe('')
    })
  })

  describe('labels', () => {
    it('takes its strings from the labels input', async () => {
      const ctx = setup(
        { totpEnabled: true, backupCodesRemaining: 8 },
        {
          labels: {
            enabled: 'Activée',
            regenerateCodes: 'Régénérer les codes de secours',
            codesLeft: (count) => `${count} codes de secours restants`,
            currentPassword: 'Mot de passe actuel',
          },
        },
      )

      expect(badge(ctx.el)).toBe('Activée')
      expect(text(ctx.el.querySelector('.gbt-mfa-settings__codes-left'))).toContain(
        '8 codes de secours restants',
      )
      button(ctx.el, 'Régénérer les codes de secours')!.click()
      await ctx.refresh()
      expect(text(ctx.el.querySelector(`label[for="${password(ctx.el)!.id}"]`))).toBe(
        'Mot de passe actuel',
      )
      expect(button(ctx.el, 'Cancel')).toBeTruthy()
    })

    it('takes the strings the application provides with provideAuthLabels, under its own labels input', () => {
      const ctx = setup(
        { totpEnabled: true, backupCodesRemaining: 8 },
        {
          provided: {
            mfaSettings: {
              heading: "Application d'authentification",
              enabled: 'Activée',
              resetAction: 'Réinitialiser',
            },
          },
          labels: { resetAction: 'Tout réinitialiser' },
        },
      )

      expect(text(ctx.el.querySelector('h2'))).toBe("Application d'authentification")
      expect(badge(ctx.el)).toBe('Activée')
      expect(button(ctx.el, 'Tout réinitialiser')).toBeTruthy()
      expect(button(ctx.el, 'Réinitialiser')).toBeUndefined()
    })

    it('words the confirmation dialog and its failures from the labels', async () => {
      const ctx = setup(
        { totpEnabled: true, backupCodesRemaining: 8 },
        {
          labels: {
            resetDialogHeading: 'Réinitialiser la double authentification ?',
            wrongPassword: 'Mot de passe incorrect',
          },
        },
      )
      await openPrompt(ctx, 'Reset', 'nope')
      await submit(ctx)
      expect(dialogOf(ctx).heading()).toBe('Réinitialiser la double authentification ?')

      dialogOf(ctx).confirmed.emit()
      ctx.port.calls.expectOne('disable').fail(400, WRONG_PASSWORD)
      await ctx.refresh()
      expect(fieldError(ctx.el)).toBe('Mot de passe incorrect')
    })
  })

  describe('accessibility (axe)', () => {
    it('has no violation while loading', async () => {
      const ctx = setup('pending')
      await expectNoA11yViolations(ctx.el)
      ctx.port.calls.expectOne('status')
    })

    it('has no violation when the status could not be loaded', async () => {
      const ctx = setup('failed')
      await expectNoA11yViolations(ctx.el)
    })

    it('has no violation with the app on, and with its password prompt open', async () => {
      const ctx = setup()
      await expectNoA11yViolations(ctx.el)
      await openPrompt(ctx, 'Regenerate backup codes')
      await expectNoA11yViolations(ctx.el)
    })

    it('has no violation with a passkey only', async () => {
      const ctx = setup({ totpEnabled: false, backupCodesRemaining: 2, passkeys: [PASSKEY] })
      await expectNoA11yViolations(ctx.el)
    })

    it('has no violation without any factor', async () => {
      const ctx = setup({ totpEnabled: false, backupCodesRemaining: 0 })
      await expectNoA11yViolations(ctx.el)
    })

    it('has no violation on the scan step, with a refused code', async () => {
      const ctx = setup({ totpEnabled: false, backupCodesRemaining: 0 })
      await toScan(ctx)
      await expectNoA11yViolations(ctx.el)
      type(codeField(ctx.el)!, '000000')
      await ctx.refresh()
      await submit(ctx)
      ctx.port.calls.expectOne('confirm').fail(400, INVALID_CODE)
      await ctx.refresh()
      await expectNoA11yViolations(ctx.el)
    })

    it('has no violation on the backup codes step', async () => {
      const ctx = setup({ totpEnabled: false, backupCodesRemaining: 0 })
      await toEnrolledCodes(ctx)
      await expectNoA11yViolations(ctx.el)
    })

    it('has no violation with the confirmation dialog open', async () => {
      const ctx = setup()
      await openPrompt(ctx, 'Reset')
      await submit(ctx)
      expect(ctx.el.querySelector('gbt-confirm-danger-modal')).toBeTruthy()
      await expectNoA11yViolations(ctx.el)
    })
  })
})

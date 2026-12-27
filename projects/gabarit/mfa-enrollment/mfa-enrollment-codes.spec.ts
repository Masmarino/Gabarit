import { By } from '@angular/platform-browser'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { BackupCodes } from './backup-codes/backup-codes'
import { CODES, setup, primary, toCodes } from './testing/mfa-enrollment-testing'

describe('MfaEnrollment', () => {
  describe('codes step', () => {
    it('shows the ten codes and does NOT hand out the session token yet', async () => {
      const ctx = setup()
      await toCodes(ctx)

      const list = ctx.fixture.debugElement.query(By.directive(BackupCodes))
        .componentInstance as BackupCodes
      expect(list.codes()).toEqual(CODES)
      expect(ctx.el.textContent).toContain('Step 3 of 3')
      expect(ctx.port.tokens).toEqual([])
      expect(ctx.completed).toEqual([])
    })

    it('drops the secret and the code once the factor is confirmed', async () => {
      const ctx = setup()
      await toCodes(ctx)

      expect(ctx.el.querySelector('gbt-totp-qr')).toBeNull()
      expect(ctx.component['code']()).toBe('')
      expect(ctx.component['secret']()).toBe('')
      expect(ctx.component['otpauthUrl']()).toBe('')
    })

    it('has one primary "Continue", disabled until the codes are acknowledged', async () => {
      const ctx = setup()
      await toCodes(ctx)
      const buttons = primary(ctx.el)

      expect(buttons.map((b) => b.textContent?.trim())).toEqual(['Continue'])
      expect(buttons[0].disabled).toBe(true)

      ctx.el.querySelector<HTMLInputElement>('input[type="checkbox"]')!.click()
      ctx.fixture.detectChanges()

      expect(primary(ctx.el)[0].disabled).toBe(false)
    })

    it('does not complete when "Continue" is forced before the acknowledgement', async () => {
      const ctx = setup()
      await toCodes(ctx)

      ctx.component.finish()

      expect(ctx.completed).toEqual([])
    })

    it('emits the SESSION token once the codes are acknowledged and "Continue" is pressed', async () => {
      const ctx = setup()
      await toCodes(ctx)
      ctx.el.querySelector<HTMLInputElement>('input[type="checkbox"]')!.click()
      ctx.fixture.detectChanges()

      primary(ctx.el)[0].click()

      expect(ctx.completed).toEqual(['session-jwt'])
      expect(ctx.port.tokens).toEqual([])
    })

    it('moves the focus to the step heading', async () => {
      const ctx = setup()
      await toCodes(ctx)
      await ctx.fixture.whenStable()

      expect(document.activeElement).toBe(ctx.el.querySelector('h2'))
      expect(ctx.el.querySelector('h2')?.textContent).toContain('backup codes')
    })

    it('has no "Back": once confirmed, the codes are not shown again', async () => {
      const ctx = setup()
      await toCodes(ctx)

      expect(
        Array.from(ctx.el.querySelectorAll('button')).some((b) => b.textContent?.trim() === 'Back'),
      ).toBe(false)
    })

    it('words the codes for a lost app on the authenticator path', async () => {
      const ctx = setup()
      await toCodes(ctx)

      expect(ctx.el.querySelector('.gbt-mfa-enrollment__lead')?.textContent).toContain(
        'lose access to your app',
      )
    })

    it('has no accessibility violations', async () => {
      const ctx = setup()
      await toCodes(ctx)

      await expectNoA11yViolations(ctx.el)
    })
  })

  describe('leaving the codes step', () => {
    const leaves = () => {
      const event = new Event('beforeunload', { cancelable: true })
      window.dispatchEvent(event)
      return event.defaultPrevented
    }

    it('asks the browser to confirm closing or reloading while the codes are not acknowledged, and stops once they are', async () => {
      const ctx = setup()
      expect(leaves()).toBe(false)
      await toCodes(ctx)
      expect(leaves()).toBe(true)

      ctx.component['acknowledged'].set(true)
      ctx.fixture.detectChanges()
      expect(leaves()).toBe(false)
    })

    it('removes the browser prompt when the component is destroyed on the codes step', async () => {
      const ctx = setup()
      await toCodes(ctx)
      expect(leaves()).toBe(true)

      ctx.fixture.destroy()

      expect(leaves()).toBe(false)
    })
  })
})

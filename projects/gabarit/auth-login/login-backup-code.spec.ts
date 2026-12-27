import {
  alertText,
  codeField,
  backupField,
  linkByText,
  toChallenge,
  toEnrollment,
} from './testing/login-testing'

describe('AuthLogin', () => {
  describe('MFA', () => {
    describe('backup code', () => {
      it('swaps the code field for a backup-code field, focused, and back', async () => {
        const { el, fixture, component } = await toChallenge()

        linkByText(el, 'Use a backup code').click()
        fixture.detectChanges()
        await fixture.whenStable()

        expect(component.useBackupCode()).toBe(true)
        expect(codeField(el)).toBeNull()
        expect(
          el
            .querySelector('label[for^="gbt-login-"][for$="-mfa-backup-code"]')
            ?.textContent?.trim(),
        ).toBe('Backup code')
        expect(document.activeElement).toBe(backupField(el))
        expect(backupField(el).getAttribute('inputmode')).toBe('text')
        expect(backupField(el).getAttribute('spellcheck')).toBe('false')
        expect(backupField(el).getAttribute('autocapitalize')).toBe('off')
        expect(backupField(el).getAttribute('enterkeyhint')).toBe('go')

        linkByText(el, 'Use the code from my app').click()
        fixture.detectChanges()
        await fixture.whenStable()

        expect(component.useBackupCode()).toBe(false)
        expect(backupField(el)).toBeNull()
        expect(document.activeElement).toBe(codeField(el))
      })

      it('sends the backup code as backupCode, spaces stripped, capitals untouched', async () => {
        const { component, port, el, fixture } = await toChallenge()
        linkByText(el, 'Use a backup code').click()
        fixture.detectChanges()
        component['backupCode'].set(' 00112233 44556677 ')

        component.verify()
        const call = port.calls.expectOne('verifyMfa')

        expect(call.args).toEqual(['pending', { backupCode: '0011223344556677' }])
      })

      it('shows "Incorrect code" for a refused backup code and refocuses the backup field', async () => {
        const { component, port, el, fixture } = await toChallenge()
        linkByText(el, 'Use a backup code').click()
        fixture.detectChanges()
        component['backupCode'].set('deadbeef')

        component.verify()
        port.calls.expectOne('verifyMfa').fail(401, {})
        fixture.detectChanges()
        await fixture.whenStable()

        expect(alertText(el)).toBe('Incorrect code')
        expect(document.activeElement).toBe(backupField(el))
      })

      it('says what is missing when the backup code is empty', async () => {
        const { component, port, el, fixture } = await toChallenge()
        linkByText(el, 'Use a backup code').click()
        fixture.detectChanges()

        component.verify()
        fixture.detectChanges()

        port.calls.expectNone('verifyMfa')
        expect(alertText(el)).toBe('Enter a backup code')
      })

      it('drops the previous error when switching', async () => {
        const { component, port, el, fixture } = await toChallenge()
        component['code'].set('000000')
        component.verify()
        port.calls.expectOne('verifyMfa').fail(401, {})
        fixture.detectChanges()

        linkByText(el, 'Use a backup code').click()
        fixture.detectChanges()

        expect(el.querySelector('gbt-alert')).toBeNull()
      })
    })

    describe('"Back"', () => {
      it('goes back to the credentials: the username stays, the password is empty, the focus is on it', async () => {
        const { component, el, fixture } = await toChallenge()

        linkByText(el, 'Back').click()
        fixture.detectChanges()
        await fixture.whenStable()
        fixture.detectChanges() // The ngModel writes the retained username after the first pass.

        expect(component['mfaToken']()).toBeNull()
        expect(el.querySelector('h1')?.textContent?.trim()).toBe('Sign in')
        expect(
          el.querySelector<HTMLInputElement>('input[id^="gbt-login-"][id$="-username"]')!.value,
        ).toBe('admin')
        expect(
          el.querySelector<HTMLInputElement>('input[id^="gbt-login-"][id$="-password"]')!.value,
        ).toBe('')
        expect(document.activeElement).toBe(
          el.querySelector('input[id^="gbt-login-"][id$="-password"]'),
        )
      })

      it('leaves the backup-code mode, so the next challenge starts on the authenticator', async () => {
        const { component, el, fixture } = await toChallenge()
        linkByText(el, 'Use a backup code').click()
        fixture.detectChanges()

        linkByText(el, 'Back').click()

        expect(component.useBackupCode()).toBe(false)
      })

      it('is what the enrolment\'s own "Back" (its `cancelled` output) does', async () => {
        const { component, el, fixture, host } = await toEnrollment()

        Array.from(el.querySelectorAll<HTMLButtonElement>('button'))
          .find((b) => b.textContent?.trim() === 'Back')!
          .click()
        fixture.detectChanges()

        expect(component['mfaToken']()).toBeNull()
        expect(el.querySelector('h1')?.textContent?.trim()).toBe('Sign in')
        expect(el.querySelector('gbt-mfa-enrollment')).toBeNull()
        expect(host.loggedIn).toBe(0)
      })
    })
  })
})

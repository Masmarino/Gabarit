import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import {
  OTPAUTH,
  settle,
  setup,
  buttonByText,
  browser,
  buttons,
  restoreBrowserAfterEach,
} from './testing/mfa-enrollment-testing'

describe('MfaEnrollment', () => {
  describe('the choice of a factor', () => {
    restoreBrowserAfterEach()

    describe('which factors are offered', () => {
      it('offers both, the passkey as the single primary, on a browser and a server that can', () => {
        browser(vi.fn())
        const { el } = setup(true)

        expect(buttons(el)).toEqual([
          'primary:Use a passkey',
          'secondary:Use an app',
          'secondary:Back',
        ])
        expect(el.textContent).toContain('Passkey')
        expect(el.textContent).toContain('Authenticator app')
        expect(el.textContent).toContain('Recommended')
        expect(el.textContent).toContain('Step 1 of 3')
      })

      it('offers the authenticator alone (the "Get started" introduction) when the server cannot run passkeys', () => {
        browser(vi.fn())
        const { el } = setup(false)

        expect(buttons(el)).toEqual(['primary:Get started', 'secondary:Back'])
        expect(el.textContent?.toLowerCase()).not.toContain('passkey')
      })

      it('offers the authenticator alone when the browser has no WebAuthn', () => {
        browser()
        const { el } = setup(true)

        expect(buttons(el)).toEqual(['primary:Get started', 'secondary:Back'])
        expect(el.textContent?.toLowerCase()).not.toContain('passkey')
      })

      it('does not ask the server anything before a choice is made', () => {
        browser(vi.fn())
        const { port } = setup(true)

        port.calls.expectNone('enrollTotp')
        port.calls.expectNone('startPasskeySetup')
        port.calls.verify()
      })

      it('"Use an app" starts the existing TOTP path', async () => {
        browser(vi.fn())
        const ctx = setup(true)

        buttonByText(ctx.el, 'Use an app').click()
        const call = ctx.port.calls.expectOne('enrollTotp')
        expect(call.args).toEqual(['pending'])
        call.flush({ secret: 'JBSWY3DPEHPK3PXP', otpauthUrl: OTPAUTH })
        ctx.fixture.detectChanges()

        expect(ctx.el.textContent).toContain('Step 2 of 3')
        expect(ctx.el.querySelector('gbt-totp-qr')).toBeTruthy()
      })

      it('"Back" of the scan step comes back to the choice when there is one, and drops the secret', async () => {
        browser(vi.fn())
        const ctx = setup(true)
        buttonByText(ctx.el, 'Use an app').click()
        ctx.port.calls
          .expectOne('enrollTotp')
          .flush({ secret: 'JBSWY3DPEHPK3PXP', otpauthUrl: OTPAUTH })
        ctx.fixture.detectChanges()
        await settle()

        buttonByText(ctx.el, 'Back').click()
        ctx.fixture.detectChanges()

        expect(ctx.cancelled.length).toBe(0)
        expect(ctx.el.textContent).toContain('Step 1 of 3')
        expect(ctx.component['secret']()).toBe('')
        expect(ctx.el.querySelector('gbt-totp-qr')).toBeNull()
      })

      it('"Back" of the choice emits `cancelled`', () => {
        browser(vi.fn())
        const ctx = setup(true)

        buttonByText(ctx.el, 'Back').click()

        expect(ctx.cancelled.length).toBe(1)
      })

      it('has no accessibility violations', async () => {
        browser(vi.fn())
        const { el } = setup(true)

        await expectNoA11yViolations(el)
      })
    })
  })
})

import { By } from '@angular/platform-browser'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { Button } from '../button/button'
import {
  TOKEN,
  setup,
  field,
  alertText,
  heading,
  fill,
  INVALID_LINK,
  DEAD_LINK_BODY,
} from './testing/reset-password-testing'

describe('AuthResetPassword', () => {
  describe('setting the new password', () => {
    it('sends the token from the link and the new password, once, through resetPassword and nothing else', async () => {
      const { component, port } = await setup()
      fill(component)

      component.submit()
      const call = port.calls.expectOne('resetPassword')

      expect(call.args).toEqual([TOKEN, 'a-long-password'])
      port.calls.expectNone('activate')
      port.calls.verify()
    })

    it('shows a loading, disabled button while in flight and ignores a second submit', async () => {
      const { fixture, component, port, el } = await setup()
      fill(component)
      const button = fixture.debugElement.query(By.css('form gbt-button')).injector.get(Button)

      component.submit()
      fixture.detectChanges()
      expect(button.loading()).toBe(true)
      expect(el.querySelector<HTMLButtonElement>('button[type="submit"]')!.disabled).toBe(true)
      expect(el.textContent).toContain('Setting the password')

      component.submit()
      port.calls.expectOne('resetPassword').fail(500, { error: 'internal error' })
      fixture.detectChanges()

      expect(button.loading()).toBe(false)
    })

    describe('on success', () => {
      async function changed() {
        const ctx = await setup()
        fill(ctx.component)
        ctx.component.submit()
        ctx.port.calls.expectOne('resetPassword').flush()
        ctx.fixture.detectChanges()
        await ctx.fixture.whenStable()
        ctx.fixture.detectChanges()
        return ctx
      }

      it('says the password has been changed, with a single primary "Sign in" button that emits signIn', async () => {
        const { fixture, el, host } = await changed()

        expect(heading(el)).toBe('Your password has been changed')
        expect(el.textContent).toContain('You can now sign in with your new password.')
        expect(el.querySelector('form')).toBeNull()
        const buttons = el.querySelectorAll('button.gbt-button')
        expect(buttons.length).toBe(1)
        expect(buttons[0].classList).toContain('gbt-button--primary')
        expect(buttons[0].textContent?.trim()).toBe('Sign in')
        expect(host.signIn).toBe(0)
        ;(buttons[0] as HTMLButtonElement).click()
        fixture.detectChanges()

        expect(host.signIn).toBe(1)
      })

      it('emits passwordReset, and does not keep the passwords, nor open a session', async () => {
        const { component, host, port } = await changed()

        expect(host.passwordReset).toBe(1)
        expect(component['password']()).toBe('')
        expect(component['confirmation']()).toBe('')
        expect(port.tokens).toEqual([])
      })

      it('moves the focus to the heading, so the change is announced', async () => {
        const { el } = await changed()

        expect(document.activeElement).toBe(el.querySelector('h1'))
      })

      it('draws the success as a state with the green glyph, the h1 being a focus target that is no tab stop', async () => {
        const { el } = await changed()

        const state = el.querySelector('gbt-empty-state')!
        expect(state.classList).toContain('gbt-auth-panel__status--success')
        expect(state.querySelector('.gbt-empty-state')?.getAttribute('data-tone')).toBeNull()
        expect(state.querySelector('h1')?.getAttribute('tabindex')).toBe('-1')
        expect(state.querySelector('.gbt-empty-state__icon')?.getAttribute('aria-hidden')).toBe(
          'true',
        )
      })

      it('cannot be submitted again: the token was spent', async () => {
        const { component, port } = await changed()

        component.submit()

        port.calls.expectNone('resetPassword')
      })

      it('has no accessibility violation', async () => {
        const { el } = await changed()

        await expectNoA11yViolations(el)
      })
    })
  })

  describe('a link that does not work', () => {
    it.each([[null], ['']])(
      'is invalid, without calling the server, when the token is %j',
      async (token) => {
        const { el, port, component, host } = await setup(token)

        port.calls.expectNone('resetPassword')
        expect(heading(el)).toBe('This link does not work')
        expect(el.textContent).toContain(INVALID_LINK)
        expect(el.querySelector('form')).toBeNull()
        expect(el.querySelector('input')).toBeNull()
        component.submit()
        port.calls.expectNone('resetPassword')
        expect(host.passwordReset).toBe(0)
      },
    )

    it('has a single, primary "Sign in" button that emits signIn', async () => {
      const { fixture, el, host } = await setup(null)

      const buttons = el.querySelectorAll('button.gbt-button')
      expect(buttons.length).toBe(1)
      expect(buttons[0].classList).toContain('gbt-button--primary')
      ;(buttons[0] as HTMLButtonElement).click()
      fixture.detectChanges()

      expect(host.signIn).toBe(1)
    })

    it('moves the focus to the heading', async () => {
      const { el } = await setup(null)

      expect(document.activeElement).toBe(el.querySelector('h1'))
    })

    it.each([
      ["the server's dead-link body", DEAD_LINK_BODY],
      ['any other 400 body', { error: 'something else' }],
      ['no body at all', null],
    ])(
      'is what an unknown, expired or used token turns the form into (%s): the passwords are dropped and the token is not sent again',
      async (_case, body) => {
        const { fixture, component, port, el, host } = await setup()
        fill(component)

        component.submit()
        port.calls.expectOne('resetPassword').fail(400, body)
        fixture.detectChanges()
        await fixture.whenStable()
        fixture.detectChanges()

        expect(heading(el)).toBe('This link does not work')
        expect(el.textContent).toContain(INVALID_LINK)
        expect(component['password']()).toBe('')
        expect(component['confirmation']()).toBe('')
        expect(document.activeElement).toBe(el.querySelector('h1'))
        expect(host.passwordReset).toBe(0)
        component.view.set('form')
        fill(component)
        component.submit()
        port.calls.expectNone('resetPassword')
      },
    )

    it('has no accessibility violation', async () => {
      const { el } = await setup(null)

      await expectNoA11yViolations(el)
    })
  })

  describe('how the other failures are worded', () => {
    async function failed(status: number, error: string) {
      const ctx = await setup()
      fill(ctx.component)
      ctx.component.submit()
      ctx.port.calls.expectOne('resetPassword').fail(status, { error })
      ctx.fixture.detectChanges()
      await ctx.fixture.whenStable()
      ctx.fixture.detectChanges()
      return ctx
    }

    it('keeps the form and names the rule on a weak-password 400 (the link is still good)', async () => {
      const { el, component } = await failed(400, 'password must be at least 8 characters')

      expect(heading(el)).toBe('Choose a new password')
      expect(alertText(el)).toBe('The password must be at least 8 characters long')
      expect(document.activeElement).toBe(field(el, 'password'))
      expect(component.submitting()).toBe(false)
    })

    it('says to wait on a 429, keeps the form, and focuses the password', async () => {
      const { el } = await failed(429, 'too many attempts, try again later')

      expect(heading(el)).toBe('Choose a new password')
      expect(alertText(el)).toBe('Too many attempts, try again in a few minutes')
      expect(document.activeElement).toBe(field(el, 'password'))
    })

    it('says the password could not be set on a 500, and the same token can be retried', async () => {
      const { fixture, el, component, port } = await failed(500, 'internal error')

      expect(alertText(el)).toBe('The new password could not be set, try again.')
      component.submit()
      fixture.detectChanges()
      expect(port.calls.expectOne('resetPassword').args).toEqual([TOKEN, 'a-long-password'])
      expect(el.querySelector('gbt-alert')).toBeNull()
    })

    it('says the password could not be set on a network error', async () => {
      const ctx = await setup()
      fill(ctx.component)
      ctx.component.submit()
      ctx.port.calls.expectOne('resetPassword').fail(0)
      ctx.fixture.detectChanges()

      expect(alertText(ctx.el)).toBe('The new password could not be set, try again.')
    })

    it('has no accessibility violation with the alert shown', async () => {
      const { el } = await failed(429, 'too many attempts, try again later')

      await expectNoA11yViolations(el)
    })
  })
})

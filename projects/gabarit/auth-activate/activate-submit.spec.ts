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
} from './testing/activate-testing'

describe('AuthActivate', () => {
  describe('activating', () => {
    it('sends the token from the link and the new password, once', async () => {
      const { component, port } = await setup()
      fill(component)

      component.submit()
      const call = port.calls.expectOne('activate')

      expect(call.args).toEqual([TOKEN, 'a-long-password'])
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
      expect(el.textContent).toContain('Activating')

      component.submit()
      port.calls.expectOne('activate').fail(500, { error: 'internal error' })
      fixture.detectChanges()

      expect(button.loading()).toBe(false)
    })

    describe('on success', () => {
      async function activated() {
        const ctx = await setup()
        fill(ctx.component)
        ctx.component.submit()
        ctx.port.calls.expectOne('activate').flush()
        ctx.fixture.detectChanges()
        await ctx.fixture.whenStable()
        ctx.fixture.detectChanges()
        return ctx
      }

      it('says the account is activated, with a single primary "Sign in" button that emits signIn', async () => {
        const { fixture, el, host } = await activated()

        expect(heading(el)).toBe('Your account is activated')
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

      it('emits activated, and does not keep the passwords, nor open a session', async () => {
        const { component, host, port } = await activated()

        expect(host.activated).toBe(1)
        expect(component['password']()).toBe('')
        expect(component['confirmation']()).toBe('')
        expect(port.tokens).toEqual([])
      })

      it('moves the focus to the heading, so the change is announced', async () => {
        const { el } = await activated()

        expect(document.activeElement).toBe(el.querySelector('h1'))
      })

      it('draws the success as a state with the green glyph, the h1 being a focus target that is no tab stop', async () => {
        const { el } = await activated()

        const state = el.querySelector('gbt-empty-state')!
        expect(state.classList).toContain('gbt-auth-panel__status--success')
        expect(state.querySelector('.gbt-empty-state')?.getAttribute('data-tone')).toBeNull()
        expect(state.querySelector('h1')?.getAttribute('tabindex')).toBe('-1')
        expect(state.querySelector('.gbt-empty-state__icon')?.getAttribute('aria-hidden')).toBe(
          'true',
        )
      })

      it('cannot be submitted again: the token was spent', async () => {
        const { component, port } = await activated()

        component.submit()

        port.calls.expectNone('activate')
      })

      it('has no accessibility violation', async () => {
        const { el } = await activated()

        await expectNoA11yViolations(el)
      })
    })
  })

  describe('a link that does not work', () => {
    it.each([[null], ['']])(
      'is invalid, without calling the server, when the token is %j',
      async (token) => {
        const { el, port, component, host } = await setup(token)

        port.calls.expectNone('activate')
        expect(heading(el)).toBe('This link does not work')
        expect(el.textContent).toContain(INVALID_LINK)
        expect(el.querySelector('form')).toBeNull()
        expect(el.querySelector('input')).toBeNull()
        component.submit()
        port.calls.expectNone('activate')
        expect(host.activated).toBe(0)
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

    it('is what an unknown, expired or used token turns the form into, the passwords are dropped and the token is not sent again', async () => {
      const { fixture, component, port, el, host } = await setup()
      fill(component)

      component.submit()
      port.calls.expectOne('activate').fail(400, { error: 'invalid or expired invitation' })
      fixture.detectChanges()
      await fixture.whenStable()
      fixture.detectChanges()

      expect(heading(el)).toBe('This link does not work')
      expect(el.textContent).toContain(INVALID_LINK)
      expect(component['password']()).toBe('')
      expect(component['confirmation']()).toBe('')
      expect(document.activeElement).toBe(el.querySelector('h1'))
      expect(host.activated).toBe(0)
      component.view.set('form')
      fill(component)
      component.submit()
      port.calls.expectNone('activate')
    })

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
      ctx.port.calls.expectOne('activate').fail(status, { error })
      ctx.fixture.detectChanges()
      await ctx.fixture.whenStable()
      ctx.fixture.detectChanges()
      return ctx
    }

    it('keeps the form and names the rule on a weak-password 400 (the link is still good)', async () => {
      const { el, component } = await failed(400, 'password must be at least 8 characters')

      expect(heading(el)).toBe('Activate your account')
      expect(alertText(el)).toBe('The password must be at least 8 characters long')
      expect(document.activeElement).toBe(field(el, 'password'))
      expect(component.submitting()).toBe(false)
    })

    it('says to wait on a 429, keeps the form, and focuses the password', async () => {
      const { el } = await failed(429, 'too many attempts, try again later')

      expect(heading(el)).toBe('Activate your account')
      expect(alertText(el)).toBe('Too many attempts, try again in a few minutes')
      expect(document.activeElement).toBe(field(el, 'password'))
    })

    it('says the activation failed on a 500, and the same token can be retried', async () => {
      const { fixture, el, component, port } = await failed(500, 'internal error')

      expect(alertText(el)).toBe('Activation failed, try again.')
      component.submit()
      fixture.detectChanges()
      expect(port.calls.expectOne('activate').args).toEqual([TOKEN, 'a-long-password'])
      expect(el.querySelector('gbt-alert')).toBeNull()
    })

    it('says the activation failed on a network error', async () => {
      const ctx = await setup()
      fill(ctx.component)
      ctx.component.submit()
      ctx.port.calls.expectOne('activate').fail(0)
      ctx.fixture.detectChanges()

      expect(alertText(ctx.el)).toBe('Activation failed, try again.')
    })

    it('has no accessibility violation with the alert shown', async () => {
      const { el } = await failed(429, 'too many attempts, try again later')

      await expectNoA11yViolations(el)
    })
  })
})

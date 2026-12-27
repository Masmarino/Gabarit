import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { provideAuthLabels } from '../auth/auth-labels'
import { AUTH_PORT } from '../auth/ports/auth.port'
import { fakeAuthPort } from '../auth/testing/fake-ports'
import { AuthResetPassword } from './reset-password'
import {
  TOKEN,
  setup,
  fromLink,
  field,
  describedBy,
  fieldErrors,
  heading,
  fill,
  INVALID_LINK,
  DEAD_LINK_BODY,
} from './testing/reset-password-testing'

describe('AuthResetPassword', () => {
  describe('the link', () => {
    it('sends the token read from the fragment', async () => {
      const { component, port } = await fromLink(`token=${TOKEN}`)
      fill(component)

      component.submit()

      expect(port.calls.expectOne('resetPassword').args).toEqual([TOKEN, 'a-long-password'])
    })

    it('is tolerant of other parameters in the fragment', async () => {
      const { component, port } = await fromLink(`token=${TOKEN}&utm=mail`)
      fill(component)

      component.submit()

      expect(port.calls.expectOne('resetPassword').args).toEqual([TOKEN, 'a-long-password'])
    })

    it('treats a malformed token as a dead link without calling the API', async () => {
      const { port, el } = await fromLink('token=not-a-token')

      port.calls.expectNone('resetPassword')
      expect(el.querySelector('h1')?.textContent?.trim()).toBe('This link does not work')
    })

    it('draws the dead link as an error state: the h1 focusable by script, the text, then the way back to the sign-in', async () => {
      const { el } = await setup(null)

      const state = el.querySelector('gbt-empty-state')!
      expect(state.querySelector('.gbt-empty-state')?.getAttribute('data-tone')).toBe('error')
      const h1 = state.querySelector('h1')!
      expect(h1.getAttribute('tabindex')).toBe('-1')
      expect(state.querySelector('.gbt-empty-state__icon')?.getAttribute('aria-hidden')).toBe(
        'true',
      )
      const order = Array.from(
        state.querySelectorAll('.gbt-empty-state__icon, h1, .gbt-empty-state__message, button'),
      ).map((node) => node.className || node.tagName.toLowerCase())
      expect(order).toEqual([
        'gbt-empty-state__icon',
        'gbt-empty-state__heading',
        'gbt-empty-state__message',
        expect.stringContaining('gbt-button'),
      ])
      expect(state.querySelector('button')?.textContent?.trim()).toBe('Sign in')
    })

    it('starts over with a new token after a spent one', async () => {
      const { fixture, host, component, port, el } = await setup()
      fill(component)
      component.submit()
      port.calls.expectOne('resetPassword').fail(400, DEAD_LINK_BODY)
      fixture.detectChanges()
      expect(heading(el)).toBe('This link does not work')

      host.token.set('cd34'.repeat(16))
      fixture.detectChanges()
      expect(heading(el)).toBe('Choose a new password')
      fill(component)
      component.submit()
      expect(port.calls.expectOne('resetPassword').args[0]).toBe('cd34'.repeat(16))
    })
  })

  describe('the form', () => {
    it('shows the heading, the intro, the two labelled password fields and the projected sign-in link', async () => {
      const { el } = await setup()

      expect(heading(el)).toBe('Choose a new password')
      expect(el.textContent).toContain(
        'An administrator has reset the password of your account. Choose a new one to sign in again.',
      )
      expect(el.querySelector('.gbt-auth-panel__logo img')?.getAttribute('alt')).toBe('Acme')
      expect(
        el
          .querySelector('label[for^="gbt-reset-password-"][for$="-password"]')
          ?.textContent?.trim(),
      ).toBe('New password')
      expect(
        el
          .querySelector('label[for^="gbt-reset-password-"][for$="-confirmation"]')
          ?.textContent?.trim(),
      ).toBe('Confirm the new password')
      expect(field(el, 'password').type).toBe('password')
      expect(field(el, 'password').getAttribute('autocomplete')).toBe('new-password')
      expect(field(el, 'confirmation').getAttribute('autocomplete')).toBe('new-password')
      expect(describedBy(el, 'password')).toEqual(['At least 8 characters.'])
      expect(describedBy(el, 'confirmation')).toEqual([])
      expect(el.querySelector('gbt-auth-footer')?.textContent).toContain(
        'Already set your new password?',
      )
      const link = el.querySelector<HTMLAnchorElement>('gbt-auth-footer a')!
      expect(link.textContent?.trim()).toBe('Sign in')
      expect(link.getAttribute('href')).toBe('/login')
    })

    it('has a single, primary "Set new password" button', async () => {
      const { el } = await setup()

      const buttons = el.querySelectorAll('button.gbt-button')
      expect(buttons.length).toBe(1)
      expect(buttons[0].classList).toContain('gbt-button--primary')
      expect(buttons[0].textContent?.trim()).toBe('Set new password')
    })

    it('starts in the new-password field', async () => {
      const { el } = await setup()

      expect(document.activeElement).toBe(field(el, 'password'))
    })

    it('never displays the token', async () => {
      const { el } = await setup()

      expect(el.innerHTML).not.toContain(TOKEN)
      expect(
        Array.from(el.querySelectorAll('input')).every((input) => !input.value.includes(TOKEN)),
      ).toBe(true)
    })

    it('does not call the server just for opening', async () => {
      const { port } = await setup()

      port.calls.expectNone('resetPassword')
      port.calls.verify()
    })

    it('submits when the form is submitted (Enter in a field)', async () => {
      const { component, el, port } = await setup()
      fill(component)

      el.querySelector('form')!.dispatchEvent(new Event('submit'))

      port.calls.expectOne('resetPassword')
    })

    it('shows no footer when the application projects no sign-in link', async () => {
      TestBed.configureTestingModule({
        providers: [{ provide: AUTH_PORT, useValue: fakeAuthPort() }],
      })
      const fixture = TestBed.createComponent(AuthResetPassword)
      fixture.componentRef.setInput('token', TOKEN)
      fixture.detectChanges()
      const el = fixture.nativeElement as HTMLElement

      expect(el.querySelector('form')).toBeTruthy()
      expect(el.querySelector('gbt-auth-footer')).toBeNull()
    })

    it('has no accessibility violation', async () => {
      const { el } = await setup()

      await expectNoA11yViolations(el)
    })
  })

  describe('checks before the request', () => {
    it('shows nothing before the first attempt', async () => {
      const { fixture, component, el } = await setup()
      component['password'].set('x')
      fixture.detectChanges()

      expect(fieldErrors(el)).toEqual([])
    })

    it('sends nothing and names both fields after a first attempt with an empty form, focusing the first', async () => {
      const { fixture, component, port, el } = await setup()

      component.submit()
      fixture.detectChanges()
      await fixture.whenStable()

      port.calls.expectNone('resetPassword')
      expect(fieldErrors(el)).toEqual(['Enter a new password', 'Confirm your new password'])
      expect(document.activeElement).toBe(field(el, 'password'))
    })

    it('refuses a password under 8 characters', async () => {
      const { fixture, component, port, el } = await setup()
      fill(component, 'short')

      component.submit()
      fixture.detectChanges()

      port.calls.expectNone('resetPassword')
      expect(fieldErrors(el)).toEqual(['At least 8 characters'])
    })

    it('refuses a confirmation that differs, says so under the confirmation, and focuses it', async () => {
      const { fixture, component, port, el } = await setup()
      fill(component, 'a-long-password', 'a-long-passwore')

      component.submit()
      fixture.detectChanges()
      await fixture.whenStable()

      port.calls.expectNone('resetPassword')
      expect(fieldErrors(el)).toEqual(['The passwords do not match'])
      expect(document.activeElement).toBe(field(el, 'confirmation'))
    })

    it('keeps checking live once an attempt was made, and lets the fixed form through', async () => {
      const { fixture, component, port, el } = await setup()
      fill(component, 'a-long-password', 'other')
      component.submit()
      fixture.detectChanges()
      expect(fieldErrors(el)).toEqual(['The passwords do not match'])

      component['confirmation'].set('a-long-password')
      fixture.detectChanges()
      expect(fieldErrors(el)).toEqual([])

      component.submit()
      port.calls.expectOne('resetPassword')
    })

    it('checks the password against minPasswordLength, and says so in the hint and the error', async () => {
      const { fixture, component, port, el } = await setup(TOKEN, { minPasswordLength: 12 })

      expect(describedBy(el, 'password')).toEqual(['At least 12 characters.'])
      fill(component, 'eleven-char')
      component.submit()
      fixture.detectChanges()

      port.calls.expectNone('resetPassword')
      expect(fieldErrors(el)).toEqual(['At least 12 characters'])

      fill(component, 'twelve-chars')
      component.submit()
      port.calls.expectOne('resetPassword')
    })

    it('has no accessibility violation with the field errors shown', async () => {
      const { fixture, component, el } = await setup()
      component.submit()
      fixture.detectChanges()

      await expectNoA11yViolations(el)
    })
  })

  describe('localisation', () => {
    it('takes its strings from the labels input', async () => {
      const { el } = await setup(TOKEN, {
        labels: { heading: 'Choisissez un nouveau mot de passe', submit: 'Enregistrer' },
      })

      expect(heading(el)).toBe('Choisissez un nouveau mot de passe')
      expect(el.querySelector('button[type="submit"]')?.textContent?.trim()).toBe('Enregistrer')
    })

    it('takes its strings from provideAuthLabels, the labels input winning string by string', async () => {
      const { el } = await setup(null, {
        providers: [
          provideAuthLabels({
            resetPassword: { invalidHeading: 'Ce lien ne fonctionne pas', signIn: 'Se connecter' },
          }),
        ],
        labels: { signIn: 'Connexion' },
      })

      expect(heading(el)).toBe('Ce lien ne fonctionne pas')
      expect(el.querySelector('button')?.textContent?.trim()).toBe('Connexion')
      expect(el.textContent).toContain(INVALID_LINK)
    })

    it("does not read the activation page's labels", async () => {
      const { el } = await setup(TOKEN, {
        providers: [provideAuthLabels({ activate: { heading: 'Activez votre compte' } })],
      })

      expect(heading(el)).toBe('Choose a new password')
    })
  })
})

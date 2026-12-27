import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { provideAuthLabels } from '../auth/auth-labels'
import { AUTH_PORT } from '../auth/ports/auth.port'
import { fakeAuthPort } from '../auth/testing/fake-ports'
import { AuthRegister } from './register'
import {
  setup,
  settle,
  open,
  field,
  describedBy,
  alertText,
  fieldErrors,
  fill,
} from './testing/register-testing'

describe('AuthRegister', () => {
  describe('while the instance is being read', () => {
    it('asks the instance once and shows neither the form nor the closed state until it answered', () => {
      const { fixture, port, el } = setup()

      port.calls.expectOne('authConfig')
      fixture.detectChanges()

      expect(el.querySelector('form')).toBeNull()
      expect(el.textContent).not.toContain('Registration is closed')
      expect(el.querySelector('.gbt-auth-panel__logo img')).toBeTruthy()
      expect(el.querySelector('[aria-busy="true"]')).toBeTruthy()
      expect(el.querySelector('[role="status"].sr-only')?.textContent).toBe('Loading')
      expect(el.querySelector('h1')).toBeNull()
    })

    it('announces the loading from a status that no aria-busy element contains (it would be kept quiet)', () => {
      const { fixture, port, el } = setup()

      port.calls.expectOne('authConfig')
      fixture.detectChanges()

      const statuses = Array.from(el.querySelectorAll('[role="status"]'))
      expect(statuses.map((status) => status.textContent?.trim())).toContain('Loading')
      for (const status of statuses) {
        expect(status.closest('[aria-busy="true"]')).toBeNull()
      }
    })

    it('has no accessibility violation', async () => {
      const { el } = setup()

      await expectNoA11yViolations(el)
    })
  })

  describe('when registration is closed', () => {
    async function closed() {
      const ctx = setup()
      ctx.port.calls
        .expectOne('authConfig')
        .flush({ registrationEnabled: false, passkeysAvailable: false })
      await settle(ctx)
      return ctx
    }

    it('says so instead of showing the form, with the way back to the sign-in', async () => {
      const { el } = await closed()

      expect(el.querySelector('h1')?.textContent?.trim()).toBe('Registration is closed')
      expect(el.querySelector('form')).toBeNull()
      expect(el.querySelector('input')).toBeNull()
      expect(el.textContent).toContain('Ask an administrator for an invitation')
    })

    it('has a single, primary "Sign in" button that emits signIn', async () => {
      const { fixture, el, host } = await closed()

      const buttons = el.querySelectorAll('button.gbt-button')
      expect(buttons.length).toBe(1)
      expect(buttons[0].classList).toContain('gbt-button--primary')
      expect(buttons[0].textContent?.trim()).toBe('Sign in')
      ;(buttons[0] as HTMLButtonElement).click()
      fixture.detectChanges()

      expect(host.signIn).toBe(1)
      expect(host.registered).toBe(0)
    })

    it('moves the focus to the heading, so the state is announced', async () => {
      const { el } = await closed()

      expect(document.activeElement).toBe(el.querySelector('h1'))
    })

    it('has no accessibility violation', async () => {
      const { el } = await closed()

      await expectNoA11yViolations(el)
    })
  })

  it('shows the form when the instance cannot be read: the server stays the authority', async () => {
    const ctx = setup()

    ctx.port.calls.expectOne('authConfig').fail(500, { error: 'internal error' })
    await settle(ctx)

    expect(ctx.el.querySelector('form')).toBeTruthy()
    expect(document.activeElement).toBe(field(ctx.el, 'username'))
  })

  describe('the form', () => {
    it('shows the heading, the three labelled fields with their hints, and the projected sign-in link', async () => {
      const { el } = await open()

      expect(el.querySelector('h1')?.textContent?.trim()).toBe('Create an account')
      expect(el.querySelector('.gbt-auth-panel__logo img')?.getAttribute('alt')).toBe('Acme')
      expect(
        el.querySelector('label[for^="gbt-register-"][for$="-username"]')?.textContent?.trim(),
      ).toBe('Username')
      expect(
        el.querySelector('label[for^="gbt-register-"][for$="-email"]')?.textContent?.trim(),
      ).toBe('Email address')
      expect(
        el.querySelector('label[for^="gbt-register-"][for$="-password"]')?.textContent?.trim(),
      ).toBe('Password')
      expect(el.textContent).toContain('3 to 32 characters: letters, digits, - and _')
      expect(el.textContent).toContain('At least 8 characters')
      expect(el.querySelector('gbt-auth-footer')?.textContent).toContain('Already have an account?')
      const link = el.querySelector<HTMLAnchorElement>('gbt-auth-footer a')!
      expect(link.textContent?.trim()).toBe('Sign in')
      expect(link.getAttribute('href')).toBe('/login')
    })

    it('says under the username field that the name is saved in lower case', async () => {
      const { el } = await open()

      expect(describedBy(el, 'username')).toEqual([
        '3 to 32 characters: letters, digits, - and _. Saved in lower case.',
      ])
    })

    it('links each hint to its field, and gives way to the field error once there is one', async () => {
      const { fixture, component, el } = await open()

      expect(describedBy(el, 'password')).toEqual(['At least 8 characters.'])
      expect(describedBy(el, 'email')).toEqual([])

      fill(component, { password: 'short' })
      component.submit()
      fixture.detectChanges()
      await fixture.whenStable()

      expect(describedBy(el, 'password')).toEqual(['At least 8 characters'])
      expect(el.textContent).not.toContain('At least 8 characters.')
    })

    it('gives the fields the right types and autocomplete hints', async () => {
      const { el } = await open()

      expect(field(el, 'username').getAttribute('autocomplete')).toBe('username')
      expect(field(el, 'email').getAttribute('autocomplete')).toBe('email')
      expect(field(el, 'email').type).toBe('email')
      expect(field(el, 'password').getAttribute('autocomplete')).toBe('new-password')
      expect(field(el, 'password').type).toBe('password')
    })

    it('has a single, primary "Create my account" button', async () => {
      const { el } = await open()

      const buttons = el.querySelectorAll('button.gbt-button')
      expect(buttons.length).toBe(1)
      expect(buttons[0].classList).toContain('gbt-button--primary')
      expect(buttons[0].textContent?.trim()).toBe('Create my account')
    })

    it('starts in the username field', async () => {
      const { el } = await open()

      expect(document.activeElement).toBe(field(el, 'username'))
    })

    it('keeps the signals in step with what is typed, and shows what the signals hold', async () => {
      const { fixture, component, el } = await open()

      const input = field(el, 'username')
      input.value = 'bob'
      input.dispatchEvent(new Event('input'))
      expect(component.username()).toBe('bob')

      component.email.set('bob@example.com')
      fixture.detectChanges()
      await fixture.whenStable()
      fixture.detectChanges()
      expect(field(el, 'email').value).toBe('bob@example.com')
    })

    it('submits when the form is submitted (Enter in a field)', async () => {
      const { component, el, port } = await open()
      fill(component)

      el.querySelector('form')!.dispatchEvent(new Event('submit'))

      port.calls.expectOne('register')
    })

    it('shows no footer when the application projects no sign-in link', async () => {
      const port = fakeAuthPort()
      TestBed.configureTestingModule({ providers: [{ provide: AUTH_PORT, useValue: port }] })
      const fixture = TestBed.createComponent(AuthRegister)
      fixture.detectChanges()
      port.calls
        .expectOne('authConfig')
        .flush({ registrationEnabled: true, passkeysAvailable: false })
      fixture.detectChanges()
      await fixture.whenStable()
      const el = fixture.nativeElement as HTMLElement

      expect(el.querySelector('form')).toBeTruthy()
      expect(el.querySelector('gbt-auth-footer')).toBeNull()
    })

    it('has no accessibility violation', async () => {
      const { el } = await open()

      await expectNoA11yViolations(el)
    })
  })

  describe('checks before the request', () => {
    it('shows nothing before the first attempt', async () => {
      const { el, component, fixture } = await open()
      component.username.set('a')
      fixture.detectChanges()

      expect(fieldErrors(el)).toEqual([])
    })

    it('sends nothing and names every wrong field after a first attempt with an empty form', async () => {
      const { fixture, component, port, el } = await open()

      component.submit()
      fixture.detectChanges()

      port.calls.expectNone('register')
      expect(fieldErrors(el)).toEqual([
        'Enter a username',
        'Enter your email address',
        'Enter a password',
      ])
      expect(component.submitting()).toBe(false)
    })

    it('states the rule for a wrong username, e-mail and short password, and moves the focus to the first wrong field', async () => {
      const { fixture, component, port, el } = await open()
      fill(component, { username: '1a', email: 'nope', password: 'short' })

      component.submit()
      fixture.detectChanges()
      await fixture.whenStable()

      port.calls.expectNone('register')
      expect(fieldErrors(el)).toEqual([
        'Start with a letter; 3 to 32 characters: letters, digits, - and _',
        'Enter a valid email address, for example name@example.com',
        'At least 8 characters',
      ])
      expect(document.activeElement).toBe(field(el, 'username'))
    })

    it('focuses the e-mail field when it is the first wrong one', async () => {
      const { fixture, component, el } = await open()
      fill(component, { email: 'nope' })

      component.submit()
      fixture.detectChanges()
      await fixture.whenStable()

      expect(document.activeElement).toBe(field(el, 'email'))
    })

    it('keeps checking live once an attempt was made, and lets the fixed form through', async () => {
      const { fixture, component, port, el } = await open()
      fill(component, { password: 'short' })
      component.submit()
      fixture.detectChanges()
      expect(fieldErrors(el)).toEqual(['At least 8 characters'])

      component['password'].set('a-long-password')
      fixture.detectChanges()
      expect(fieldErrors(el)).toEqual([])

      component.submit()
      port.calls.expectOne('register')
    })

    it('has no accessibility violation with the field errors shown', async () => {
      const { fixture, component, el } = await open()
      fill(component, { username: '1a', email: 'nope', password: 'short' })
      component.submit()
      fixture.detectChanges()

      await expectNoA11yViolations(el)
    })
  })

  describe('the server rules the application passes', () => {
    it('checks the password against minPasswordLength, and says so in the hint and the error', async () => {
      const { fixture, component, port, el } = await open({ minPasswordLength: 12 })

      expect(describedBy(el, 'password')).toEqual(['At least 12 characters.'])
      fill(component, { password: 'eleven-char' })
      component.submit()
      fixture.detectChanges()

      port.calls.expectNone('register')
      expect(fieldErrors(el)).toEqual(['At least 12 characters'])

      component['password'].set('twelve-chars')
      component.submit()
      port.calls.expectOne('register')
    })

    it('checks the trimmed username against usernamePattern', async () => {
      const { fixture, component, port, el } = await open({
        usernamePattern: /^[a-z]{2,}\.[a-z]{2,}$/,
      })

      fill(component, { username: 'alice' })
      component.submit()
      fixture.detectChanges()

      port.calls.expectNone('register')
      expect(fieldErrors(el)).toEqual([
        'Start with a letter; 3 to 32 characters: letters, digits, - and _',
      ])

      component.username.set(' alice.martin ')
      component.submit()
      expect(port.calls.expectOne('register').args[0]).toBe('alice.martin')
    })
  })

  describe('localisation', () => {
    it('takes its strings from the labels input', async () => {
      const ctx = await open({
        labels: { heading: 'Créer un compte', submit: 'Créer mon compte', invalid: 'Vérifiez' },
      })

      expect(ctx.el.querySelector('h1')?.textContent?.trim()).toBe('Créer un compte')
      expect(ctx.el.querySelector('button[type="submit"]')?.textContent?.trim()).toBe(
        'Créer mon compte',
      )
      fill(ctx.component)
      ctx.component.submit()
      ctx.port.calls.expectOne('register').fail(400, { error: 'something new' })
      await settle(ctx)
      expect(alertText(ctx.el)).toBe('Vérifiez')
    })

    it('takes its strings from provideAuthLabels, the labels input winning string by string', async () => {
      const { el } = await open({
        providers: [
          provideAuthLabels({
            register: { heading: 'Créer un compte', username: "Nom d'utilisateur" },
          }),
        ],
        labels: { heading: 'Inscription' },
      })

      expect(el.querySelector('h1')?.textContent?.trim()).toBe('Inscription')
      expect(
        el.querySelector('label[for^="gbt-register-"][for$="-username"]')?.textContent?.trim(),
      ).toBe("Nom d'utilisateur")
      expect(
        el.querySelector('label[for^="gbt-register-"][for$="-email"]')?.textContent?.trim(),
      ).toBe('Email address')
    })
  })
})

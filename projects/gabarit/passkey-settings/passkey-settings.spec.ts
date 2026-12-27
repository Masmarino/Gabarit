import { LOCALE_ID } from '@angular/core'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { provideAuthLabels } from '../auth/auth-labels'
import { type Passkey } from '../auth/ports/mfa.port'
import { CREATION_OPTIONS } from '../auth/testing/webauthn-testing'
import {
  WRONG_PASSWORD,
  AVAILABLE,
  text,
  HOUR,
  DAY,
  ago,
  MACBOOK,
  YUBIKEY,
  withKeys,
  KEYS_ONLY,
  FRENCH_DATES,
  createCredential,
  browser,
  setup,
  button,
  primary,
  passwordField,
  fieldError,
  rows,
  row,
  names,
  type,
  openAdd,
  submitAdd,
  openDelete,
  submitDelete,
  stubBrowserAroundEach,
} from './testing/passkey-settings-testing'

describe('PasskeySettings', () => {
  stubBrowserAroundEach()

  describe('loading and failing', () => {
    it('asks for the status and shows a busy placeholder meanwhile', () => {
      const ctx = setup('pending')

      expect(ctx.el.querySelectorAll('gbt-skeleton-list .gbt-skeleton-list__row')).toHaveLength(2)
      expect(text(ctx.el.querySelector('gbt-skeleton-list [role="status"]'))).toBe(
        'Loading passkeys…',
      )
      expect(ctx.el.querySelector('[aria-busy="true"]')).toBeNull()
      ctx.mfa.calls.expectOne('status')
      ctx.auth!.calls.expectOne('authConfig')
    })

    it('says it could not be loaded and retries on "Retry"', () => {
      const ctx = setup('failed')

      const failed = ctx.el.querySelector('gbt-alert .gbt-alert')
      expect(text(failed)).toContain('Passkeys could not be loaded.')
      expect(failed?.getAttribute('data-variant')).toBe('error')
      expect(failed?.getAttribute('role')).toBe('alert')
      expect(failed?.getAttribute('aria-live')).toBeNull()
      expect(failed?.querySelector('button')?.textContent?.trim()).toBe('Retry')
      expect(ctx.el.querySelectorAll('[role="alert"]')).toHaveLength(1)
      expect(ctx.el.querySelector('.gbt-passkey-settings__rows')).toBeNull()
      button(ctx.el, 'Retry')!.click()
      ctx.fixture.detectChanges()
      expect(ctx.el.querySelector('gbt-skeleton-list')).toBeTruthy()
      ctx.mfa.calls.expectOne('status').flush(withKeys(MACBOOK))
      ctx.auth!.calls.expectOne('authConfig').flush(AVAILABLE)
      ctx.fixture.detectChanges()

      expect(rows(ctx.el)).toHaveLength(1)
    })
  })

  describe('the list', () => {
    it('lists each key by name, with the count next to the card heading', () => {
      const { el } = setup()

      expect(names(el)).toEqual(['MacBook Touch ID', 'YubiKey'])
      expect(text(el.querySelector('.gbt-card__count'))).toBe('2')
      expect(el.querySelector('ul')?.getAttribute('aria-label')).toBe('Registered passkeys')
    })

    it('marks each key with a decorative key tile (the name says what it is)', () => {
      const { el } = setup()

      const markers = rows(el).map((r) => r.querySelector('gbt-icon-marker .gbt-icon-marker'))
      expect(markers).toHaveLength(2)
      for (const marker of markers) {
        expect(marker?.getAttribute('data-shape')).toBe('tile')
        expect(marker?.getAttribute('aria-hidden')).toBe('true')
      }
    })

    it('says when a key was added (a date once it is old, a relative time when it is recent) and when it was last used', () => {
      const { el } = setup()

      const [macbook, yubikey] = rows(el)
      expect(text(macbook.querySelector('.gbt-passkey-settings__meta'))).toBe(
        'Added on 03/12/2025 Last used 2 hr. ago',
      )
      expect(text(yubikey.querySelector('.gbt-passkey-settings__meta'))).toBe(
        'Added 3 days ago Never used',
      )
    })

    it('words the dates in the locale input, with the prefixes of the labels', () => {
      const { el } = setup(undefined, undefined, { locale: 'fr', labels: FRENCH_DATES })

      const [macbook, yubikey] = rows(el)
      expect(text(macbook.querySelector('.gbt-passkey-settings__meta'))).toBe(
        'Ajoutée le 12/03/2025 Dernière utilisation il y a 2 h',
      )
      expect(text(yubikey.querySelector('.gbt-passkey-settings__meta'))).toBe(
        'Ajoutée il y a 3 j Jamais utilisée',
      )
    })

    it("falls back to Angular's LOCALE_ID when there is no locale input", () => {
      const { el } = setup(undefined, undefined, {
        providers: [{ provide: LOCALE_ID, useValue: 'fr' }],
      })

      expect(text(row(el, 'p1').querySelector('.gbt-passkey-settings__meta'))).toBe(
        'Added on 12/03/2025 Last used il y a 2 h',
      )
    })

    it('hands the prefixes whether the date is shown as a date (30 days and more) or as a relative time', () => {
      const added = vi.fn((absolute: boolean) => (absolute ? '[added on]' : '[added]'))
      const lastUsed = vi.fn((absolute: boolean) => (absolute ? '[used on]' : '[used]'))
      const OLD: Passkey = {
        id: 'p3',
        name: 'Old',
        createdAt: ago(30 * DAY + HOUR),
        lastUsedAt: ago(29 * DAY),
      }
      const { el } = setup(withKeys(OLD), undefined, { labels: { added, lastUsed } })

      expect(text(row(el, 'p3').querySelector('.gbt-passkey-settings__meta'))).toMatch(
        /^\[added on\] \d{2}\/\d{2}\/\d{4} \[used\] 29 days ago$/,
      )
    })

    it('gives the exact date and time on hover', () => {
      const { el } = setup()

      const added = row(el, 'p1').querySelector('time')!
      expect(added.getAttribute('datetime')).toBe(MACBOOK.createdAt)
      expect(added.getAttribute('title')).toMatch(/^03\/12\/2025, \d{2}:\d{2} [AP]M$/)
      const lastUsed = row(el, 'p1').querySelectorAll('time')[1]
      expect(lastUsed.getAttribute('datetime')).toBe(MACBOOK.lastUsedAt)
      expect(lastUsed.getAttribute('title')).toMatch(/^\d{2}\/\d{2}\/\d{4}, \d{2}:\d{2} [AP]M$/)
    })

    it('gives the exact date and time on hover in the locale input', () => {
      const { el } = setup(undefined, undefined, { locale: 'fr' })

      expect(row(el, 'p1').querySelector('time')!.getAttribute('title')).toMatch(
        /^12\/03\/2025 \d{2}:\d{2}$/,
      )
    })

    it('names the key in each delete button, so that a screen reader can tell them apart', () => {
      const { el } = setup()

      const labels = rows(el).map((r) =>
        r.querySelector('[data-opener="delete"] button')?.getAttribute('aria-label'),
      )
      expect(labels).toEqual(['Delete the key MacBook Touch ID', 'Delete the key YubiKey'])
    })

    it('has no primary button while nothing is being added', () => {
      const { el } = setup()

      expect(primary(el)).toHaveLength(0)
      expect(button(el, 'Add a passkey')!.classList).toContain('gbt-button--secondary')
    })

    it('says "No passkeys" when there is none, and still offers to add one', () => {
      const { el } = setup(withKeys())

      expect(text(el.querySelector('gbt-empty-state .gbt-empty-state__heading'))).toBe(
        'No passkeys',
      )
      expect(el.querySelector('.gbt-card__count'), 'no "0" beside the heading').toBeNull()
      expect(el.querySelector('.gbt-passkey-settings__rows')).toBeNull()
      expect(button(el, 'Add a passkey')!.disabled).toBe(false)
    })

    it('shares what it read with the sibling card (MfaSettingsState)', () => {
      const ctx = setup(KEYS_ONLY(MACBOOK, YUBIKEY))

      expect(ctx.state.passkeyCount()).toBe(2)
      expect(ctx.state.totpEnabled()).toBe(false)
    })
  })

  describe('where a key cannot be added', () => {
    it('explains it in a browser without WebAuthn, disables adding and still lists and removes the keys', () => {
      browser(null)
      const { el } = setup()

      expect(text(el.querySelector('gbt-alert'))).toContain(
        'This browser does not support passkeys',
      )
      const reason = el.querySelector('gbt-alert .gbt-alert')!
      expect(reason.getAttribute('data-variant')).toBe('info')
      expect(reason.hasAttribute('role')).toBe(false)
      expect(reason.hasAttribute('aria-live')).toBe(false)
      expect(button(el, 'Add a passkey')!.disabled).toBe(true)
      expect(rows(el)).toHaveLength(2)
      expect(
        (row(el, 'p1').querySelector('[data-opener="delete"] button') as HTMLButtonElement)
          .disabled,
      ).toBe(false)
    })

    it('explains it when the server cannot run WebAuthn (passkeysAvailable: false), and the keys stay manageable', () => {
      const { el } = setup(withKeys(MACBOOK), {
        registrationEnabled: false,
        passkeysAvailable: false,
      })

      expect(text(el.querySelector('gbt-alert'))).toContain(
        'Passkeys are not available on this server.',
      )
      expect(button(el, 'Add a passkey')!.disabled).toBe(true)
      expect(rows(el)).toHaveLength(1)
    })

    it('does not take an unreadable server configuration for "unavailable"', () => {
      const { el } = setup(withKeys(MACBOOK), 'unreadable')

      expect(el.querySelector('gbt-alert')).toBeNull()
      expect(button(el, 'Add a passkey')!.disabled).toBe(false)
    })

    it('loads without any AUTH_PORT: the availability is unknown, so adding is not blocked', () => {
      const { el } = setup(withKeys(MACBOOK), undefined, { authPort: false })

      expect(rows(el)).toHaveLength(1)
      expect(el.querySelector('gbt-alert')).toBeNull()
      expect(button(el, 'Add a passkey')!.disabled).toBe(false)
    })

    it('does not open the form when adding is blocked', async () => {
      browser(null)
      const ctx = setup(withKeys())

      button(ctx.el, 'Add a passkey')!.click()
      await ctx.refresh()

      expect(ctx.el.querySelector('form')).toBeNull()
    })
  })

  describe('labels', () => {
    it('takes its strings from the labels input', async () => {
      const ctx = setup(undefined, undefined, {
        labels: {
          heading: "Clés d'accès",
          addPasskey: "Ajouter une clé d'accès",
          deleteKey: (name) => `Supprimer la clé ${name}`,
        },
      })

      expect(
        text(ctx.el.querySelector('.gbt-card__header h2')),
        'the heading, then its count',
      ).toBe("Clés d'accès 2")
      expect(button(ctx.el, "Ajouter une clé d'accès")).toBeTruthy()
      expect(
        row(ctx.el, 'p1')
          .querySelector('[data-opener="delete"] button')
          ?.getAttribute('aria-label'),
      ).toBe('Supprimer la clé MacBook Touch ID')
    })

    it('takes the application-wide strings of provideAuthLabels, under its own labels input', () => {
      const ctx = setup(undefined, undefined, {
        providers: [
          provideAuthLabels({
            passkeySettings: { heading: "Clés d'accès", addPasskey: 'Ajouter une clé' },
          }),
        ],
        labels: { addPasskey: "Ajouter une clé d'accès" },
      })

      expect(
        text(ctx.el.querySelector('.gbt-card__header h2')),
        'the heading, then its count',
      ).toBe("Clés d'accès 2")
      expect(button(ctx.el, "Ajouter une clé d'accès")).toBeTruthy()
      expect(button(ctx.el, 'Ajouter une clé')).toBeUndefined()
    })

    it('words the failures from its labels too', async () => {
      const ctx = setup(undefined, undefined, {
        labels: { wrongPassword: 'Mot de passe incorrect' },
      })
      await openAdd(ctx, { password: 'nope' })
      await submitAdd(ctx)
      ctx.mfa.calls.expectOne('startPasskeyRegistration').fail(400, WRONG_PASSWORD)
      await ctx.refresh()

      expect(fieldError(ctx.el)).toBe('Mot de passe incorrect')
    })
  })

  describe('accessibility', () => {
    it('has no axe violations while loading', async () => {
      const ctx = setup('pending')
      await expectNoA11yViolations(ctx.el)
      ctx.mfa.calls.expectOne('status')
      ctx.auth!.calls.expectOne('authConfig')
    })

    it('has no axe violations when the load failed', async () => {
      const ctx = setup('failed')
      await expectNoA11yViolations(ctx.el)
    })

    it('has no axe violations with a list of keys', async () => {
      const ctx = setup()
      await expectNoA11yViolations(ctx.el)
    })

    it('has no axe violations without any key', async () => {
      const ctx = setup(withKeys())
      await expectNoA11yViolations(ctx.el)
    })

    it('has no axe violations when adding is blocked', async () => {
      browser(null)
      const ctx = setup()
      await expectNoA11yViolations(ctx.el)
    })

    it('has no axe violations with the add form open, a field in error and the prompt open', async () => {
      const ctx = setup()
      await openAdd(ctx, { password: '' })
      await submitAdd(ctx)
      await expectNoA11yViolations(ctx.el)

      createCredential.mockReturnValue(new Promise(() => undefined))
      type(passwordField(ctx.el)!, 'hunter22')
      await ctx.refresh()
      await submitAdd(ctx)
      ctx.mfa.calls
        .expectOne('startPasskeyRegistration')
        .flush({ challengeId: 'c1', publicKey: CREATION_OPTIONS })
      await ctx.refresh()
      await expectNoA11yViolations(ctx.el)
    })

    it('has no axe violations with the delete prompt and its last-factor warning', async () => {
      const ctx = setup(KEYS_ONLY(MACBOOK))
      await openDelete(ctx, 'p1')
      await expectNoA11yViolations(ctx.el)
    })

    it('has no axe violations with the confirmation dialog open', async () => {
      const ctx = setup()
      await openDelete(ctx, 'p1')
      await submitDelete(ctx)
      await expectNoA11yViolations(ctx.el)
    })
  })
})

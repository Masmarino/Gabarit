import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { setup, button, collapseToggle } from './testing/app-shell-testing'

describe('AppShell', () => {
  it('renders the drawer collapsed, and the button denotes it', () => {
    const fixture = setup()
    const nav: HTMLElement = fixture.nativeElement.querySelector('nav')
    expect(button(fixture).getAttribute('aria-expanded')).toBe('false')
    expect(button(fixture).getAttribute('aria-controls')).toBe(nav.id)
    expect(button(fixture).getAttribute('aria-label')).toBe('Ouvrir la navigation')
    expect(fixture.nativeElement.querySelector('.gbt-app-shell__scrim')).toBeNull()
  })

  it("expands the drawer and changes the button's label", () => {
    const fixture = setup()
    button(fixture).click()
    fixture.detectChanges()
    expect(button(fixture).getAttribute('aria-expanded')).toBe('true')
    expect(button(fixture).getAttribute('aria-label')).toBe('Fermer la navigation')
    expect(fixture.nativeElement.querySelector('.gbt-app-shell__scrim')).not.toBeNull()
  })

  it('moves focus into the drawer on open', async () => {
    const fixture = setup()
    button(fixture).focus()
    button(fixture).click()
    fixture.detectChanges()
    await Promise.resolve()

    const nav: HTMLElement = fixture.nativeElement.querySelector('nav')
    expect(document.activeElement).toBe(nav)
  })

  it('closes on Escape and returns focus to the button', () => {
    // jsdom ignores media queries and cannot focus a hidden element.
    const phone = document.createElement('style')
    phone.textContent = '.gbt-app-shell__toggle { display: block !important; }'
    document.head.appendChild(phone)
    try {
      const fixture = setup()
      button(fixture).focus()
      button(fixture).click()
      fixture.detectChanges()

      document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))
      fixture.detectChanges()

      expect(button(fixture).getAttribute('aria-expanded')).toBe('false')
      expect(document.activeElement).toBe(button(fixture))
    } finally {
      phone.remove()
    }
  })

  it('closes on a click in the backdrop, and not on a click in the drawer', () => {
    const fixture = setup()
    button(fixture).click()
    fixture.detectChanges()

    fixture.nativeElement.querySelector('nav').click()
    fixture.detectChanges()
    expect(button(fixture).getAttribute('aria-expanded')).toBe('true')

    fixture.nativeElement.querySelector('.gbt-app-shell__scrim').click()
    fixture.detectChanges()
    expect(button(fixture).getAttribute('aria-expanded')).toBe('false')
  })

  it('traps focus within the expanded drawer', () => {
    const fixture = setup()
    button(fixture).click()
    fixture.detectChanges()

    const nav = fixture.nativeElement.querySelector('nav')
    const focusableElements = [
      ...(nav.querySelectorAll(
        'a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])',
      ) as NodeListOf<HTMLElement>),
    ]
    const first = focusableElements[0]
    const last = focusableElements[focusableElements.length - 1]

    last.focus()
    nav.dispatchEvent(new KeyboardEvent('keydown', { key: 'Tab', bubbles: true }))
    fixture.detectChanges()
    expect(document.activeElement).toBe(first)

    first.focus()
    nav.dispatchEvent(new KeyboardEvent('keydown', { key: 'Tab', shiftKey: true, bubbles: true }))
    fixture.detectChanges()
    expect(document.activeElement).toBe(last)
  })

  it('collapse toggle button is reachable by tab and wraps focus back to first', () => {
    const fixture = setup()
    button(fixture).click()
    fixture.detectChanges()

    const nav = fixture.nativeElement.querySelector('nav')
    const collapseBtn = collapseToggle(fixture)
    const links = [...(nav.querySelectorAll('a[href]') as NodeListOf<HTMLAnchorElement>)]
    const firstLink = links[0]

    collapseBtn.focus()
    expect(document.activeElement).toBe(collapseBtn)

    nav.dispatchEvent(new KeyboardEvent('keydown', { key: 'Tab', bubbles: true }))
    fixture.detectChanges()
    expect(document.activeElement).toBe(firstLink)
  })

  it('leaves out of the focus trap an element that is not rendered (the collapse toggle in the drawer)', () => {
    const fixture = setup()
    button(fixture).click()
    fixture.detectChanges()

    // jsdom has no layout: a real browser hides the collapse toggle in the mobile drawer.
    const toggle = collapseToggle(fixture)
    Object.defineProperty(toggle, 'checkVisibility', { configurable: true, value: () => false })
    const nav = fixture.nativeElement.querySelector('nav')
    const links = [...(nav.querySelectorAll('a[href]') as NodeListOf<HTMLAnchorElement>)]
    const first = links[0]
    const last = links[links.length - 1]
    expect(nav.contains(toggle)).toBe(true)

    first.focus()
    nav.dispatchEvent(
      new KeyboardEvent('keydown', { key: 'Tab', shiftKey: true, bubbles: true, cancelable: true }),
    )
    expect(document.activeElement).toBe(last)

    const event = new KeyboardEvent('keydown', { key: 'Tab', bubbles: true, cancelable: true })
    last.focus()
    nav.dispatchEvent(event)
    expect(event.defaultPrevented).toBe(true)
    expect(document.activeElement).toBe(first)
  })

  it('has no violation detected by axe, drawer expanded', async () => {
    const fixture = setup()
    button(fixture).click()
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})

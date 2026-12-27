import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import {
  CustomHeaderHost,
  ProjectedLinkHost,
  mount,
  cardRoot,
  cardHeader,
  CARD_SCSS,
  CARD_LINK_SCSS,
  LinkWithControlsHost,
} from './testing/card-testing'
describe('Card — link mode', () => {
  it('turns the heading text into the link, with the count outside it', () => {
    const fixture = mount({ heading: 'Guide', href: '/guide', count: 3 })
    const link = fixture.nativeElement.querySelector('h2 a.gbt-card__link') as HTMLAnchorElement
    expect(link.getAttribute('href')).toBe('/guide')
    expect(link.textContent).toBe('Guide')
    expect(link.querySelector('.gbt-card__count')).toBeNull()
    expect(cardHeader(fixture)!.contains(link)).toBe(true)
    expect(cardRoot(fixture).hasAttribute('data-link')).toBe(true)
    expect(cardHeader(fixture)!.hasAttribute('data-link')).toBe(false)
  })

  it('renders the heading-less overlay anchor inside the box', () => {
    const fixture = mount({ href: '/x', linkLabel: 'Ouvrir' })
    expect(cardRoot(fixture).querySelector(':scope > a.gbt-card__link')).not.toBeNull()
  })

  it('stretches the overlay over the box area of the host grid, above the box', () => {
    const flat = CARD_LINK_SCSS.replace(/\s+/g, ' ')
    expect(flat).toMatch(
      /&::after \{[^}]*position: absolute; inset: 0;[^}]*z-index: 1;[^}]*grid-area: gbt-card-box;/,
    )
    const card = CARD_SCSS.replace(/\s+/g, ' ')
    expect(card).toMatch(/:host \{ --gbt-card-radius: var\(--gbt-radius-glass\);/)
    expect(card).toMatch(
      /:host:has\(> \.gbt-card\[data-selected\]\) \{ --gbt-card-focus-offset: -5px; \}/,
    )
    expect(card).toContain(
      ':host:has(> .gbt-card__header .gbt-card__link:hover) > .gbt-card[data-link] { background: var(--gbt-glass-thick);',
    )
  })

  it('has no link and no data-link without href', () => {
    const fixture = mount({ heading: 'Guide' })
    expect(fixture.nativeElement.querySelector('a')).toBeNull()
    expect(cardRoot(fixture).hasAttribute('data-link')).toBe(false)
  })

  it('renders a named overlay anchor when there is no heading', () => {
    const fixture = mount({ href: '/x', linkLabel: 'Ouvrir la release' })
    const link = fixture.nativeElement.querySelector('a.gbt-card__link') as HTMLAnchorElement
    expect(link.getAttribute('href')).toBe('/x')
    expect(link.getAttribute('aria-label')).toBe('Ouvrir la release')
  })

  it('never nests interactive content in the link (anchor holds the heading text only)', () => {
    const fixture = mount({ heading: 'Guide', href: '/guide', description: 'Texte' })
    const link = fixture.nativeElement.querySelector('a.gbt-card__link') as HTMLElement
    expect(link.querySelector('a, button, input, select, textarea, [tabindex]')).toBeNull()
    expect(fixture.nativeElement.querySelectorAll('a').length).toBe(1)
  })

  it('detects a projected <a gbtCardLink> and keeps other controls as siblings', () => {
    const fixture = TestBed.createComponent(ProjectedLinkHost)
    fixture.detectChanges()
    const card = fixture.nativeElement.querySelector('gbt-card') as HTMLElement
    const root = card.querySelector('.gbt-card') as HTMLElement
    expect(root.hasAttribute('data-link')).toBe(true)
    const link = card.querySelector('.gbt-card__header a.gbt-card__link') as HTMLElement
    expect(link.textContent).toBe('Release 1.2.0')
    expect(root.contains(link)).toBe(false)
    for (const other of [card.querySelector('.act'), root.querySelector('.inner')]) {
      expect(other).not.toBeNull()
      expect(link.contains(other)).toBe(false)
    }
  })

  it('a card with an <a gbtCardLink> keeps a single link as the card target', () => {
    const fixture = TestBed.createComponent(ProjectedLinkHost)
    fixture.detectChanges()
    expect(fixture.nativeElement.querySelectorAll('a.gbt-card__link').length).toBe(1)
  })
})

describe('Card — link-mode lifting leaves controls their own position', () => {
  it('lifts the controls with a zero-specificity :where() so a component position wins', () => {
    const flat = CARD_SCSS.replace(/\s+/g, ' ')
    expect(flat).toMatch(/:where\(\.gbt-card\[data-link\]\) ::ng-deep :where\(/)
    expect(flat).not.toMatch(/\.gbt-card\[data-link\] \{[^}]*::ng-deep/)
  })

  it('renders a switch and a checkbox inside a link card as siblings of the link', () => {
    const fixture = TestBed.createComponent(LinkWithControlsHost)
    fixture.detectChanges()
    const root = fixture.nativeElement.querySelector('.gbt-card') as HTMLElement
    expect(root.hasAttribute('data-link')).toBe(true)
    const link = fixture.nativeElement.querySelector(
      '.gbt-card__header a.gbt-card__link',
    ) as HTMLElement
    expect(link).not.toBeNull()
    for (const input of Array.from(root.querySelectorAll('input'))) {
      expect(link.contains(input)).toBe(false)
    }
    expect(root.querySelectorAll('input').length).toBe(2)
  })

  it('has no accessibility violation with a switch and a checkbox in a link card', async () => {
    const fixture = TestBed.createComponent(LinkWithControlsHost)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})

describe('Card — linkLabel never replaces a visible heading as the link name', () => {
  it('leaves the heading text as the link name even when linkLabel is set', () => {
    const fixture = mount({
      heading: 'Guide',
      href: '/guide',
      linkLabel: 'Ouvrir le guide complet',
    })
    const link = fixture.nativeElement.querySelector('a.gbt-card__link') as HTMLAnchorElement
    expect(link.hasAttribute('aria-label')).toBe(false)
    expect(link.textContent).toBe('Guide')
  })

  it('still names a heading-less overlay link', () => {
    const fixture = mount({ href: '/x', linkLabel: 'Ouvrir' })
    expect(fixture.nativeElement.querySelector('a.gbt-card__link').getAttribute('aria-label')).toBe(
      'Ouvrir',
    )
  })
})

describe('Card — the keyboard focus ring of a selected link card', () => {
  it('moves inside the selection ring instead of sharing its band', () => {
    const flat = CARD_SCSS.replace(/\s+/g, ' ')
    expect(flat).toMatch(/\.gbt-card\[data-selected\] \{[^}]*--gbt-card-focus-offset: -5px/)
    expect(flat).toMatch(
      /:host:has\(> \.gbt-card\[data-selected\]\) \{ --gbt-card-focus-offset: -5px/,
    )
    expect(CARD_LINK_SCSS.replace(/\s+/g, ' ')).toContain(
      'outline-offset: var(--gbt-card-focus-offset, -2px)',
    )
  })
})

describe('Card — link-mode lifting also covers the header controls', () => {
  const flat = CARD_SCSS.replace(/\/\/.*$/gm, '').replace(/\s+/g, ' ')
  const HEADER_LIFT =
    /(:where\(\.gbt-card__header:has\(~ \.gbt-card\[data-link\]\)\)) ::ng-deep (:where\([^{]*\)) \{ position: relative; z-index: 2; \}/

  it('lifts the header controls with the same zero-specificity rule as the body controls', () => {
    const match = HEADER_LIFT.exec(flat)
    expect(match).not.toBeNull()
    const body = /:where\(\.gbt-card\[data-link\]\) ::ng-deep (:where\([^{]*\)) \{/.exec(flat)
    expect(match![2]).toBe(body![1])
    expect(match![2]).toContain('a:not(.gbt-card__link)')
  })

  it('targets a [card-header-actions] control of a link card, never the link, nothing without a link', () => {
    const [, header, controls] = HEADER_LIFT.exec(flat)!
    // `::ng-deep` is gone from the compiled selector.
    const selector = `${header} ${controls}`

    const linked = TestBed.createComponent(ProjectedLinkHost)
    linked.detectChanges()
    const action = linked.nativeElement.querySelector('.gbt-card__header .act') as HTMLElement
    expect(action.matches(selector)).toBe(true)
    expect(linked.nativeElement.querySelector('a.gbt-card__link').matches(selector)).toBe(false)

    const plain = TestBed.createComponent(CustomHeaderHost)
    plain.detectChanges()
    expect(plain.nativeElement.querySelector('.gbt-card__header .act').matches(selector)).toBe(
      false,
    )
  })
})

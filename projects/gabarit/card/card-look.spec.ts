import { reflectComponentType } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { Card } from './card'
import { readStylesheet, ruleBody } from '../src/testing/stylesheet'
import { mount, cardRoot, cardHeader, iconName, CARD_SCSS } from './testing/card-testing'
describe('Card — the header sits above the box, outside it', () => {
  it('renders the header as the sibling right before the box, never inside it', () => {
    const fixture = mount({ heading: 'Variables', description: 'Texte', count: 2 })
    const host = fixture.nativeElement as HTMLElement
    const header = cardHeader(fixture)!
    const box = cardRoot(fixture)
    expect(Array.from(host.children)).toEqual([header, box])
    expect(header.nextElementSibling).toBe(box)
    expect(box.contains(header)).toBe(false)
    expect(box.querySelector('h2, .gbt-card__description, .gbt-card__count')).toBeNull()
  })

  it('renders the box alone, as the only child, when there is no header', () => {
    const fixture = mount()
    const host = fixture.nativeElement as HTMLElement
    expect(host.children.length).toBe(1)
    expect(host.firstElementChild).toBe(cardRoot(fixture))
  })

  it('gives the header no background, border, radius, shadow or padding of its own', () => {
    const header = ruleBody(CARD_SCSS, '.gbt-card__header') ?? ''
    expect(header).toContain('grid-area: gbt-card-header;')
    for (const property of ['background', 'border', 'border-radius', 'box-shadow', 'padding']) {
      expect(header, property).not.toMatch(new RegExp(`(^|[; ])${property}\\s*:`))
    }
    expect(CARD_SCSS).not.toMatch(/data-header-style|--bg-hover|gbt-card__tile/)
    expect(CARD_SCSS.replace(/\s+/g, ' ')).not.toMatch(/\.gbt-card__header[^{>]*\{[^}]*background/)
  })

  it('places the header then the box in the host grid, with a gap under the header', () => {
    const host = ruleBody(CARD_SCSS, ':host') ?? ''
    expect(host).toContain('position: relative;')
    expect(host).toContain('display: grid;')
    expect(host).toContain("grid-template-areas: 'gbt-card-header' 'gbt-card-box';")
    expect(host).toContain('grid-template-columns: minmax(0, 1fr);')
    expect(ruleBody(CARD_SCSS, '.gbt-card__header')).toContain('margin-bottom: 0.5rem;')
    expect(ruleBody(CARD_SCSS, '.gbt-card')).toContain('grid-area: gbt-card-box;')
  })
})

describe('Card — the box always has its full radius', () => {
  it('rounds the box on all four corners, whatever sits above it', () => {
    expect(ruleBody(CARD_SCSS, '.gbt-card')).toContain('border-radius: var(--gbt-card-radius);')
    for (const [, value] of CARD_SCSS.matchAll(/border-radius:\s*([^;]+);/g)) {
      expect(value.trim().replace(/\([^)]*\)/g, '()'), value).not.toMatch(/\s/)
    }
  })

  it('clips a flush body to the four inner corners of the box', () => {
    const flat = CARD_SCSS.replace(/\s+/g, ' ')
    expect(flat).toMatch(
      /\.gbt-card\[data-flush\] \.gbt-card__body \{ display: block; overflow: clip; border-radius: var\(--gbt-card-inner-radius\); \}/,
    )
  })

  it('draws no edge on the box: light is its edge', () => {
    const flat = CARD_SCSS.replace(/\s+/g, ' ')
    expect(flat).not.toContain('data-variant')
    expect(flat).not.toMatch(/(^|[;{ ])border: 1px/)
    expect(flat).not.toMatch(/> \.gbt-card__body \{ border/)
  })

  it('makes flush only drop the box padding (no header special case left)', () => {
    expect(ruleBody(CARD_SCSS, '.gbt-card[data-flush]')).toBe('padding: 0;')
    expect(CARD_SCSS).not.toMatch(/data-flush\][^{]*\.gbt-card__header/)
  })
})

describe('Card — tone colours the header icon and title only', () => {
  it('uses the --color-*-text pair of gbt-badge (outline) on the icon and the title', () => {
    const flat = CARD_SCSS.replace(/\s+/g, ' ')
    expect(flat).toContain('@each $tone in (success, warning, error)')
    expect(flat).toMatch(
      /\.gbt-card__header\[data-tone='#\{\$tone\}'\] \{ \.gbt-card__icon, \.gbt-card__title \{ color: var\(--color-#\{\$tone\}-text\); \}/,
    )
    const badge = readStylesheet('badge/badge.scss')
    for (const tone of ['success', 'warning', 'error']) {
      expect(badge, `badge reuses --color-${tone}-text`).toContain(
        `color: var(--color-${tone}-text)`,
      )
    }
  })

  it('never tints the box, its edge or the header background', () => {
    expect(CARD_SCSS).not.toMatch(/\.gbt-card\[data-tone/)
    expect(CARD_SCSS).not.toMatch(/--color-[^;]*-bg\b/)
  })

  it("pairs the tone with an icon: the tone's own (as gbt-alert) when none is given", () => {
    const expected = { success: 'check-circle', warning: 'alert-triangle', error: 'alert-circle' }
    for (const [tone, icon] of Object.entries(expected)) {
      const fixture = mount({ heading: 'Registre', tone })
      expect(iconName(fixture, '.gbt-card__header[data-tone] .gbt-card__icon'), tone).toBe(icon)
      expect(
        fixture.nativeElement
          .querySelector('.gbt-card__icon')
          .classList.contains('gbt-card__icon--status'),
        tone,
      ).toBe(true)
    }
    const ring = ruleBody(CARD_SCSS, '.gbt-card__icon--status gbt-icon') ?? ''
    expect(ring).toContain('border: 1.5px solid currentColor;')
    expect(ring).toContain('border-radius: 50%;')
  })

  it('keeps the given icon (no ring) on a toned header, and shows none on a neutral one without an icon', () => {
    expect(
      mount({ heading: 'Registre', tone: 'error', icon: 'server' }).nativeElement.querySelector(
        '.gbt-card__icon--status',
      ),
    ).toBeNull()
    expect(
      iconName(mount({ heading: 'Registre', tone: 'error', icon: 'server' }), '.gbt-card__icon'),
    ).toBe('server')
    expect(mount({ heading: 'Registre' }).nativeElement.querySelector('gbt-icon')).toBeNull()
  })
})

describe('Card — count pill', () => {
  it('uses the primary text colour on a faint wash (contrast measured in contrast.spec.ts)', () => {
    const body = ruleBody(CARD_SCSS, '.gbt-card__count') ?? ''
    expect(body).toContain('color-mix(in srgb, var(--border-color) 8%, transparent)')
    expect(body).toContain('color: var(--text-primary)')
  })
})

describe("Card — a form card is its fields' frame", () => {
  it('marks the box only when asked, and takes the fields out of their frame through hooks', () => {
    const fixture = TestBed.createComponent(Card)
    fixture.detectChanges()
    const box = fixture.nativeElement.querySelector('.gbt-card') as HTMLElement
    expect(box.hasAttribute('data-form')).toBe(false)
    fixture.componentRef.setInput('form', true)
    fixture.detectChanges()
    expect(box.hasAttribute('data-form')).toBe(true)
    const flat = CARD_SCSS.replace(/\s+/g, ' ')
    expect(flat).toMatch(/\.gbt-card\[data-form\] \{ --gbt-field-border: transparent;/)
  })
})

describe('Card — the selection ring follows the inner corners of the box', () => {
  it('rounds the ring with the inner radius', () => {
    expect(ruleBody(CARD_SCSS, '.gbt-card[data-selected]::before')).toContain(
      'border-radius: var(--gbt-card-inner-radius);',
    )
  })
})

describe('Card — the glass', () => {
  it('has no variant: the content glass, its rim of light and its shadow, no border', () => {
    expect(reflectComponentType(Card)!.inputs.map((i) => i.templateName)).not.toContain('variant')
    const box = ruleBody(CARD_SCSS, '.gbt-card') ?? ''
    expect(box).toContain('@include glass.glass;')
    expect(box).toContain('--gbt-card-radius: var(--gbt-radius-glass);')
    expect(box).not.toMatch(/(^|[; ])border\s*:/)
  })
})

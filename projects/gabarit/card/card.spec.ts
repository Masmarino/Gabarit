import { reflectComponentType } from '@angular/core'
import { ComponentFixture, TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { Card } from './card'
import { ruleBody } from '../src/testing/stylesheet'
import {
  CustomHeaderHost,
  ProjectedLinkHost,
  mount,
  cardRoot,
  cardHeader,
  iconName,
  userAttrs,
  CARD_SCSS,
  CardOnlyHost,
  TonedCustomHeaderHost,
} from './testing/card-testing'
describe('Card', () => {
  let component: Card
  let fixture: ComponentFixture<Card>
  beforeEach(async () => {
    await TestBed.configureTestingModule({
      imports: [Card],
    }).compileComponents()

    fixture = TestBed.createComponent(Card)
    component = fixture.componentInstance
    await fixture.whenStable()
  })

  it('should create', () => {
    expect(component).toBeTruthy()
  })

  it('renders no header when title is empty', () => {
    fixture.detectChanges()
    expect(fixture.nativeElement.querySelector('.gbt-card__header')).toBeNull()
  })

  it('renders a header with the title once set', () => {
    fixture.componentRef.setInput('heading', 'Serveur mail')
    fixture.detectChanges()

    const header = fixture.nativeElement.querySelector('.gbt-card__header')
    expect(header).toBeTruthy()
    expect(header.textContent).toContain('Serveur mail')
    expect(fixture.nativeElement.querySelector('gbt-icon')).toBeNull()
  })

  it('renders the icon alongside the title when set', () => {
    fixture.componentRef.setInput('heading', 'Serveur mail')
    fixture.componentRef.setInput('icon', 'mail')
    fixture.detectChanges()

    expect(fixture.nativeElement.querySelector('gbt-icon')).toBeTruthy()
  })

  it('renders an h2 by default', () => {
    const fixture = TestBed.createComponent(Card)
    fixture.componentRef.setInput('heading', 'Dépôts')
    fixture.detectChanges()
    expect(fixture.nativeElement.querySelector('h2')?.textContent).toContain('Dépôts')
  })

  it('respects the requested heading level', () => {
    const fixture = TestBed.createComponent(Card)
    fixture.componentRef.setInput('heading', 'Dépôts')
    fixture.componentRef.setInput('headingLevel', 3)
    fixture.detectChanges()
    expect(fixture.nativeElement.querySelector('h3')?.textContent).toContain('Dépôts')
    expect(fixture.nativeElement.querySelector('h2')).toBeNull()
  })

  it('presents no accessibility violation', async () => {
    fixture.componentRef.setInput('heading', 'Dépôts')
    fixture.componentRef.setInput('icon', 'check')
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})

describe('Card — defaults', () => {
  it('renders a bare div.gbt-card with no attribute and no header', () => {
    const fixture = mount()
    const root = cardRoot(fixture)
    expect(userAttrs(root)).toEqual(['class'])
    expect(root.className).toBe('gbt-card')
    expect(fixture.nativeElement.querySelector('.gbt-card__header')).toBeNull()
    expect(fixture.nativeElement.querySelector('.gbt-card__selected-label')).toBeNull()
    expect(fixture.nativeElement.querySelector('a')).toBeNull()
  })

  it('keeps header > h2.gbt-card__title (no wrapper) and the hoverable class', () => {
    const fixture = mount({ heading: 'Dépôts', hoverable: true })
    const header = fixture.nativeElement.querySelector('.gbt-card__header') as HTMLElement
    expect(header.firstElementChild?.tagName).toBe('H2')
    expect(header.querySelector('.gbt-card__titles')).toBeNull()
    expect(header.querySelector('.gbt-card__count')).toBeNull()
    expect(header.querySelector('.gbt-card__description')).toBeNull()
    expect(cardRoot(fixture).className).toBe('gbt-card gbt-card--hoverable')
  })

  it('puts the icon beside the heading, before it in the header (not inside the heading)', () => {
    const fixture = mount({ heading: 'Serveur', icon: 'check' })
    const header = cardHeader(fixture)!
    const icon = header.querySelector(':scope > .gbt-card__icon') as HTMLElement
    expect(icon).not.toBeNull()
    expect(icon.nextElementSibling?.tagName).toBe('H2')
    expect(icon.querySelector('gbt-icon')?.getAttribute('aria-hidden')).toBe('true')
    expect(fixture.nativeElement.querySelector('.gbt-card__title gbt-icon')).toBeNull()
    expect(fixture.nativeElement.querySelectorAll('gbt-icon').length).toBe(1)
    expect(iconName(fixture, '.gbt-card__icon')).toBe('check')
  })

  it('projects the body inside .gbt-card__body', () => {
    const fixture = TestBed.createComponent(CustomHeaderHost)
    fixture.detectChanges()
    expect(fixture.nativeElement.querySelector('.gbt-card__body .body')).not.toBeNull()
  })
})

describe('Card — variant, flush, tone', () => {
  it('marks flush on the box, and the tone on the header, only when asked', () => {
    const fixture = mount({ heading: 'X' })
    const root = cardRoot(fixture)
    for (const attr of ['data-variant', 'data-flush', 'data-tone']) {
      expect(root.hasAttribute(attr), attr).toBe(false)
    }
    expect(cardHeader(fixture)!.hasAttribute('data-tone')).toBe(false)
    fixture.componentRef.setInput('flush', true)
    fixture.componentRef.setInput('tone', 'error')
    fixture.detectChanges()
    expect(root.hasAttribute('data-variant')).toBe(false)
    expect(root.hasAttribute('data-flush')).toBe(true)
    expect(cardHeader(fixture)!.getAttribute('data-tone')).toBe('error')
    expect(root.hasAttribute('data-tone')).toBe(false)
  })

  it('has exactly these inputs', () => {
    const inputs = reflectComponentType(Card)!.inputs.map((i) => i.templateName)
    expect([...inputs].sort()).toEqual(
      [
        'count',
        'description',
        'flush',
        'form',
        'heading',
        'headingLevel',
        'hoverable',
        'href',
        'icon',
        'linkLabel',
        'selected',
        'selectedLabel',
        'tone',
      ].sort(),
    )
  })

  it('renders no header-style attribute anywhere', () => {
    const fixture = mount({ heading: 'X', icon: 'check', flush: true })
    expect(fixture.nativeElement.querySelector('[data-header-style]')).toBeNull()
    expect(fixture.nativeElement.querySelector('.gbt-card__tile')).toBeNull()
  })
})

describe('Card — description and count', () => {
  it('renders the description under the heading, in a titles wrapper', () => {
    const fixture = mount({ heading: 'Variables', description: 'Injectées dans chaque job.' })
    const titles = fixture.nativeElement.querySelector('.gbt-card__titles') as HTMLElement
    expect(titles.children[0].tagName).toBe('H2')
    expect(titles.children[1].className).toBe('gbt-card__description')
    expect(titles.children[1].textContent).toBe('Injectées dans chaque job.')
  })

  it('renders the count in the heading, including 0, and nothing for null', () => {
    const fixture = mount({ heading: 'Variables', count: 0 })
    expect(fixture.nativeElement.querySelector('.gbt-card__count')?.textContent).toBe('0')
    fixture.componentRef.setInput('count', 12)
    fixture.detectChanges()
    expect(fixture.nativeElement.querySelector('h2 .gbt-card__count')?.textContent).toBe('12')
    fixture.componentRef.setInput('count', null)
    fixture.detectChanges()
    expect(fixture.nativeElement.querySelector('.gbt-card__count')).toBeNull()
  })
})

describe('Card — selected', () => {
  it('marks the card and tells screen readers, with an overridable label', () => {
    const fixture = mount({ heading: 'Option A', selected: true })
    expect(cardRoot(fixture).hasAttribute('data-selected')).toBe(true)
    expect(cardRoot(fixture).firstElementChild?.className).toBe('gbt-card__selected-label')
    expect(cardHeader(fixture)!.hasAttribute('data-selected')).toBe(false)
    expect(fixture.nativeElement.querySelector('.gbt-card__selected-label')?.textContent).toBe(
      'Selected',
    )
    fixture.componentRef.setInput('selectedLabel', 'Recommandé')
    fixture.detectChanges()
    expect(fixture.nativeElement.querySelector('.gbt-card__selected-label')?.textContent).toBe(
      'Recommandé',
    )
    fixture.componentRef.setInput('selectedLabel', '')
    fixture.detectChanges()
    expect(fixture.nativeElement.querySelector('.gbt-card__selected-label')).toBeNull()
  })

  it('is neutral when not selected', () => {
    const fixture = mount({ heading: 'Option A', selectedLabel: 'Sélectionné' })
    expect(cardRoot(fixture).hasAttribute('data-selected')).toBe(false)
    expect(fixture.nativeElement.querySelector('.gbt-card__selected-label')).toBeNull()
  })
})

describe('Card — [card-header] slot', () => {
  it('replaces the heading block and keeps [card-header-actions]', () => {
    const fixture = TestBed.createComponent(CustomHeaderHost)
    fixture.componentInstance.heading.set('Ignoré')
    fixture.detectChanges()
    const header = fixture.nativeElement.querySelector('.gbt-card__header') as HTMLElement
    expect(header.querySelector('.gbt-card__header-slot > .custom')?.textContent).toBe(
      'Chemin/du/fichier.ts',
    )
    expect(header.querySelector('.act')).not.toBeNull()
    expect(header.nextElementSibling).toBe(fixture.nativeElement.querySelector('.gbt-card'))
    expect(fixture.nativeElement.querySelector('h2')).toBeNull()
    expect(fixture.nativeElement.textContent).not.toContain('Ignoré')
  })

  it('renders the header even without a heading', () => {
    const fixture = TestBed.createComponent(CustomHeaderHost)
    fixture.detectChanges()
    expect(fixture.nativeElement.querySelector('.gbt-card__header .custom')).not.toBeNull()
  })
})

describe('Card — accessibility of the options', () => {
  it('has no violations: outlined card with description, count, tone and selection', async () => {
    const fixture = mount({
      heading: 'Variables',
      icon: 'check',
      description: 'Injectées dans chaque job.',
      count: 3,
      tone: 'success',
      selected: true,
      flush: true,
    })
    await expectNoA11yViolations(fixture.nativeElement)
  })

  it('has no violations in href link mode (heading, and heading-less named overlay)', async () => {
    await expectNoA11yViolations(mount({ heading: 'Guide', href: '/guide' }).nativeElement)
    await expectNoA11yViolations(mount({ href: '/x', linkLabel: 'Ouvrir' }).nativeElement)
  })

  it('has no violations with a custom header, a projected link and separate controls', async () => {
    const fixture = TestBed.createComponent(ProjectedLinkHost)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
    const custom = TestBed.createComponent(CustomHeaderHost)
    custom.detectChanges()
    await expectNoA11yViolations(custom.nativeElement)
  })
})

describe('Card — a forgotten CardHeader import does not drop the slot', () => {
  it('shows the [card-header] content when only Card is imported, without a heading', () => {
    const fixture = TestBed.createComponent(CardOnlyHost)
    fixture.detectChanges()
    expect(fixture.nativeElement.querySelector('.custom')?.textContent).toBe('Chemin/du/fichier.ts')
    expect(fixture.nativeElement.querySelector('.gbt-card__body .body')).not.toBeNull()
  })

  it('shows it next to the built-in heading when only Card is imported', () => {
    const fixture = TestBed.createComponent(CardOnlyHost)
    fixture.componentInstance.heading.set('Dépôts')
    fixture.detectChanges()
    expect(fixture.nativeElement.querySelector('h2')?.textContent).toContain('Dépôts')
    expect(fixture.nativeElement.querySelector('.custom')?.textContent).toBe('Chemin/du/fichier.ts')
  })

  it('adds nothing to a card that does not use the slot', () => {
    const fixture = mount()
    expect(cardRoot(fixture).children.length).toBe(1)
    expect((cardRoot(fixture).firstElementChild as HTMLElement).className).toBe('gbt-card__body')
  })

  it('still replaces the built-in heading when the directive is imported', () => {
    const fixture = TestBed.createComponent(CustomHeaderHost)
    fixture.componentInstance.heading.set('Ignoré')
    fixture.detectChanges()
    expect(fixture.nativeElement.querySelectorAll('.custom').length).toBe(1)
    expect(fixture.nativeElement.querySelector('h2')).toBeNull()
  })
})

describe('Card — the body wrapper does not change the default layout', () => {
  it('is display: contents by default, so a consumer flex/gap on the card still reaches the children', () => {
    expect(ruleBody(CARD_SCSS, '.gbt-card__body')).toBe('display: contents;')
  })

  it('only becomes a real box where a feature needs it (flush clipping)', () => {
    const flat = CARD_SCSS.replace(/\s+/g, ' ')
    expect(flat).toMatch(/\.gbt-card\[data-flush\] \.gbt-card__body \{ display: block;/)
    expect(flat.match(/\.gbt-card__body \{ display: block;/g)?.length).toBe(1)
  })

  it('keeps the projected children inside the wrapper, in order', () => {
    const fixture = TestBed.createComponent(CustomHeaderHost)
    fixture.detectChanges()
    const body = fixture.nativeElement.querySelector('.gbt-card__body') as HTMLElement
    expect(Array.from(body.children).map((c) => c.className)).toEqual(['body'])
  })
})

describe('Card — tone with a custom [card-header]', () => {
  it('only marks the header with data-tone: no tone icon, no built-in title to colour', () => {
    const fixture = TestBed.createComponent(TonedCustomHeaderHost)
    fixture.detectChanges()
    const header = fixture.nativeElement.querySelector('.gbt-card__header') as HTMLElement
    expect(header.getAttribute('data-tone')).toBe('warning')
    expect(header.querySelector('.gbt-card__header-slot > .custom')?.textContent).toBe('Quota')
    expect(fixture.nativeElement.querySelector('.gbt-card__icon')).toBeNull()
    expect(fixture.nativeElement.querySelector('.gbt-card__title')).toBeNull()
    expect(fixture.nativeElement.querySelector('gbt-icon')).toBeNull()
  })
})

import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { SearchBar, SearchResultCategory } from './search-bar'
import { readStylesheet } from '../src/testing/stylesheet'
import { Item } from './testing/search-bar-testing'
describe('SearchBar compact mode (collapsible)', () => {
  const CATEGORIES: SearchResultCategory<Item>[] = [
    { label: 'Repos', items: [{ id: 'r1', label: 'gabarit' }] },
  ]

  function render(collapsible: boolean | string = true) {
    const fixture = TestBed.createComponent(SearchBar<Item>)
    fixture.componentRef.setInput('collapsible', collapsible)
    fixture.componentRef.setInput('groupedResults', CATEGORIES)
    fixture.detectChanges()
    const root: HTMLElement = fixture.nativeElement
    return {
      fixture,
      root,
      toggle: () => root.querySelector<HTMLButtonElement>('.gbt-sb-toggle'),
      trigger: () => root.querySelector<HTMLElement>('.gbt-sb-trigger')!,
      input: () => root.querySelector<HTMLInputElement>('.gbt-sb-trigger__input')!,
    }
  }

  function type(input: HTMLInputElement, value: string) {
    input.value = value
    input.dispatchEvent(new Event('input'))
  }

  it('changes nothing by default: no toggle, no id, no hidden field, no host attribute', () => {
    const fixture = TestBed.createComponent(SearchBar<Item>)
    fixture.detectChanges()
    const root: HTMLElement = fixture.nativeElement

    expect(root.querySelector('.gbt-sb-toggle')).toBeNull()
    expect(root.querySelector('.gbt-sb-trigger')?.hasAttribute('hidden')).toBe(false)
    expect(root.querySelector('.gbt-sb-trigger')?.hasAttribute('id')).toBe(false)
    expect(root.hasAttribute('data-collapsible')).toBe(false)
    expect(root.hasAttribute('data-expanded')).toBe(false)
  })

  it('an expanded model alone never folds a search bar that is not collapsible', () => {
    const fixture = TestBed.createComponent(SearchBar<Item>)
    fixture.componentRef.setInput('expanded', false)
    fixture.detectChanges()

    expect(fixture.nativeElement.querySelector('.gbt-sb-trigger')?.hasAttribute('hidden')).toBe(
      false,
    )
  })

  it('shows an icon button and hides the field, until expanded', () => {
    const { toggle, trigger, root } = render()

    expect(toggle()).not.toBeNull()
    expect(toggle()?.getAttribute('type')).toBe('button')
    expect(toggle()?.getAttribute('aria-label')).toBe('Search')
    expect(toggle()?.getAttribute('aria-expanded')).toBe('false')
    expect(toggle()?.getAttribute('aria-controls')).toBe(trigger().id)
    expect(trigger().hasAttribute('hidden')).toBe(true)
    expect(root.getAttribute('data-collapsible')).toBe('always')
    expect(root.hasAttribute('data-expanded')).toBe(false)
  })

  it('names the icon button with openLabel', () => {
    const { fixture, toggle } = render()
    fixture.componentRef.setInput('openLabel', 'Rechercher')
    fixture.detectChanges()

    expect(toggle()?.getAttribute('aria-label')).toBe('Rechercher')
  })

  it('expands on click, focuses the field and emits expandedChange', async () => {
    const { fixture, toggle, trigger, input, root } = render()
    const emitted: boolean[] = []
    fixture.componentInstance.expanded.subscribe((value) => emitted.push(value))

    toggle()!.click()
    fixture.detectChanges()
    await fixture.whenStable()

    expect(emitted).toEqual([true])
    expect(toggle()).toBeNull()
    expect(trigger().hasAttribute('hidden')).toBe(false)
    expect(root.hasAttribute('data-expanded')).toBe(true)
    expect(document.activeElement).toBe(input())
  })

  it('follows the expanded model when the header sets it', () => {
    const { fixture, toggle, trigger } = render()

    fixture.componentRef.setInput('expanded', true)
    fixture.detectChanges()

    expect(toggle()).toBeNull()
    expect(trigger().hasAttribute('hidden')).toBe(false)
  })

  it('folds on Escape when the field is empty, and returns focus to the icon button', async () => {
    const { fixture, toggle, trigger, input } = render()
    toggle()!.click()
    fixture.detectChanges()
    await fixture.whenStable()

    input().dispatchEvent(new FocusEvent('focus'))
    input().dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))
    fixture.detectChanges()
    await fixture.whenStable()

    expect(trigger().hasAttribute('hidden')).toBe(true)
    expect(toggle()).not.toBeNull()
    expect(document.activeElement).toBe(toggle())
  })

  it('closes the results first on Escape, and stays expanded', async () => {
    const { fixture, toggle, trigger, input } = render()
    toggle()!.click()
    fixture.detectChanges()
    await fixture.whenStable()

    input().dispatchEvent(new FocusEvent('focus'))
    type(input(), 'g')
    fixture.detectChanges()
    expect(input().getAttribute('aria-expanded')).toBe('true')

    input().dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))
    fixture.detectChanges()

    expect(input().getAttribute('aria-expanded')).toBe('false')
    expect(trigger().hasAttribute('hidden')).toBe(false)
  })

  it('folds when focus leaves an empty field, without stealing focus back', async () => {
    const { fixture, toggle, trigger, input } = render()
    toggle()!.click()
    fixture.detectChanges()
    await fixture.whenStable()

    input().dispatchEvent(new FocusEvent('blur', { relatedTarget: document.body }))
    fixture.detectChanges()
    await fixture.whenStable()

    expect(trigger().hasAttribute('hidden')).toBe(true)
    expect(document.activeElement).not.toBe(toggle())
  })

  it('stays expanded when focus leaves a field that holds a query', async () => {
    const { fixture, toggle, trigger, input } = render()
    toggle()!.click()
    fixture.detectChanges()
    await fixture.whenStable()

    type(input(), 'g')
    input().dispatchEvent(new FocusEvent('blur', { relatedTarget: document.body }))
    fixture.detectChanges()

    expect(trigger().hasAttribute('hidden')).toBe(false)
  })

  it('folds after a result is selected, unless keepQueryOnSelect is set', async () => {
    const { fixture, toggle, trigger, input, root } = render()
    toggle()!.click()
    fixture.detectChanges()
    await fixture.whenStable()

    type(input(), 'g')
    fixture.detectChanges()
    root.querySelector<HTMLButtonElement>('[role="option"]')!.click()
    fixture.detectChanges()

    expect(trigger().hasAttribute('hidden')).toBe(true)

    const kept = render()
    kept.fixture.componentRef.setInput('keepQueryOnSelect', true)
    kept.toggle()!.click()
    kept.fixture.detectChanges()
    type(kept.input(), 'g')
    kept.fixture.detectChanges()
    kept.root.querySelector<HTMLButtonElement>('[role="option"]')!.click()
    kept.fixture.detectChanges()
    expect(kept.trigger().hasAttribute('hidden')).toBe(false)
  })

  it('shows a close button only while the compact field is shown, and names it with closeLabel', async () => {
    const { fixture, toggle, root } = render()
    const close = () => root.querySelector<HTMLButtonElement>('.gbt-sb-trigger__close')

    expect(close()).toBeNull()
    toggle()!.click()
    fixture.detectChanges()
    await fixture.whenStable()

    expect(close()).not.toBeNull()
    expect(close()?.getAttribute('type')).toBe('button')
    expect(close()?.getAttribute('aria-label')).toBe('Close search')
    fixture.componentRef.setInput('closeLabel', 'Fermer la recherche')
    fixture.detectChanges()
    expect(close()?.getAttribute('aria-label')).toBe('Fermer la recherche')
  })

  it('the close button folds a field that holds text, keeps the text and returns focus', async () => {
    const { fixture, toggle, trigger, input, root } = render()
    const emitted: boolean[] = []
    fixture.componentInstance.expanded.subscribe((value) => emitted.push(value))
    toggle()!.click()
    fixture.detectChanges()
    await fixture.whenStable()
    type(input(), 'gab')
    fixture.detectChanges()

    root.querySelector<HTMLButtonElement>('.gbt-sb-trigger__close')!.click()
    fixture.detectChanges()
    await fixture.whenStable()

    expect(emitted).toEqual([true, false])
    expect(trigger().hasAttribute('hidden')).toBe(true)
    expect(input().value).toBe('gab')
    expect(input().getAttribute('aria-expanded')).toBe('false')
    expect(document.activeElement).toBe(toggle())
  })

  it('has no close button when the search bar is not collapsible', () => {
    const fixture = TestBed.createComponent(SearchBar<Item>)
    fixture.detectChanges()
    expect(fixture.nativeElement.querySelector('.gbt-sb-trigger__close')).toBeNull()
  })

  it('accepts collapsible="narrow" and the bare attribute (an empty string means always)', () => {
    expect(render('narrow').root.getAttribute('data-collapsible')).toBe('narrow')
    expect(render('').root.getAttribute('data-collapsible')).toBe('always')
    expect(render(false).root.hasAttribute('data-collapsible')).toBe(false)
  })

  it('shows the icon button in narrow mode only up to 768px, in CSS (nothing to observe)', () => {
    const scss = readStylesheet('search-bar/search-bar.scss')
    expect(scss).toContain('$narrow-breakpoint: 768px')
    expect(scss).toContain('@media (min-width: #{$narrow-breakpoint + 1})')
    const narrow = scss.slice(scss.indexOf("data-collapsible='narrow'"))
    expect(narrow).toContain('.gbt-sb-toggle')
    expect(narrow).toContain('display: none')
    expect(scss).toContain('.gbt-sb-trigger[hidden]')
    expect(narrow).toContain('.gbt-sb-trigger--folded')
    expect(narrow).not.toContain('[hidden]')
  })

  it('folds the narrow field with a class, not the hidden attribute, since CSS shows it above 768px', () => {
    const { fixture, toggle, trigger } = render('narrow')

    expect(trigger().hasAttribute('hidden')).toBe(false)
    expect(trigger().classList).toContain('gbt-sb-trigger--folded')

    toggle()!.click()
    fixture.detectChanges()
    expect(trigger().classList).not.toContain('gbt-sb-trigger--folded')
  })

  it('keeps the hidden attribute on a field folded at every width', () => {
    const { trigger } = render(true)

    expect(trigger().hasAttribute('hidden')).toBe(true)
    expect(trigger().classList).toContain('gbt-sb-trigger--folded')
  })

  it('has no violation detected by axe, folded', async () => {
    const { root } = render()
    await expectNoA11yViolations(root)
  })

  it('has no violation detected by axe, expanded', async () => {
    const { fixture, toggle, root } = render()
    toggle()!.click()
    fixture.detectChanges()
    await expectNoA11yViolations(root)
  })
})

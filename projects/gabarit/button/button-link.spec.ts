import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { TestBed } from '@angular/core/testing'
import { resolveControlHeight } from '../src/testing/control-height'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { readStylesheet } from '../src/testing/stylesheet'
import {
  FakeNavigate,
  renderLink,
  TabindexHost,
  ClassHost,
  IconOnlyHost,
} from './testing/button-testing'
describe('Button as a[gbtButton] (anchor form)', () => {
  beforeEach(() => {
    FakeNavigate.navigations = 0
  })

  it('keeps the native anchor: same element, same href, projected text', () => {
    const { link } = renderLink()
    expect(link.tagName).toBe('A')
    expect(link.getAttribute('href')).toBe('#/groups')
    expect(link.textContent?.trim()).toBe('Groupes')
  })

  it('carries the button classes on the anchor itself, primary and medium by default', () => {
    const { link } = renderLink()
    expect(link.classList.contains('gbt-button')).toBe(true)
    expect(link.classList.contains('gbt-button--primary')).toBe(true)
    expect(link.classList.contains('gbt-button--medium')).toBe(true)
    expect(link.classList.contains('gbt-button--icon-only')).toBe(false)
    expect(link.classList.contains('gbt-button-host--block')).toBe(false)
  })

  it('renders exactly what a gbt-button of the same variant renders, plus the anchor semantics', () => {
    const { link } = renderLink()
    expect(link.hasAttribute('aria-disabled')).toBe(false)
    expect(link.hasAttribute('tabindex')).toBe(false)
    expect(link.hasAttribute('role')).toBe(false)
  })

  it.each(['primary', 'secondary', 'danger', 'ghost', 'ghost-danger', 'link'] as const)(
    'supports the %s variant',
    (variant) => {
      const { link } = renderLink((host) => host.variant.set(variant))
      expect(link.classList.contains(`gbt-button--${variant}`)).toBe(true)
    },
  )

  it.each(['small', 'medium', 'large'] as const)('supports the %s size', (size) => {
    const { link } = renderLink((host) => host.size.set(size))
    expect(link.classList.contains(`gbt-button--${size}`)).toBe(true)
  })

  it('reaches 44px tall at the large size', () => {
    const { link } = renderLink((host) => host.size.set('large'))
    expect(getComputedStyle(link).minHeight).toBe('var(--gbt-control-height-lg)')
    expect(resolveControlHeight(getComputedStyle(link).minHeight)).toBe(44)
  })

  it('renders the icon before the projected text', () => {
    const { link } = renderLink((host) => host.iconName.set('check'))
    expect(link.firstElementChild?.tagName.toLowerCase()).toBe('gbt-icon')
    expect(link.textContent?.trim()).toBe('Groupes')
  })

  it('squares an icon-only link, and stretches a block link', () => {
    const { fixture, link } = renderLink((host) => {
      host.iconName.set('plus')
      host.iconOnly.set(true)
      host.block.set(true)
    })
    expect(link.classList.contains('gbt-button--icon-only')).toBe(true)
    expect(link.classList.contains('gbt-button-host--block')).toBe(true)
    expect(getComputedStyle(link).width).toBe('100%')
    expect(fixture.nativeElement.querySelector('a gbt-icon')).not.toBeNull()
  })

  it('keeps a consumer tabindex while the link is enabled', () => {
    const fixture = TestBed.createComponent(TabindexHost)
    fixture.detectChanges()
    expect(fixture.nativeElement.querySelector('a').getAttribute('tabindex')).toBe('0')
  })

  it('restores the consumer tabindex after a disabled spell, and removes the attribute when there was none', () => {
    const { fixture, link } = renderLink((host) => host.disabled.set(true))
    expect(link.getAttribute('tabindex')).toBe('-1')
    fixture.componentInstance.disabled.set(false)
    fixture.detectChanges()
    expect(link.hasAttribute('tabindex')).toBe(false)

    fixture.componentInstance.disabled.set(true)
    fixture.detectChanges()
    fixture.componentInstance.disabled.set(false)
    fixture.detectChanges()
    expect(link.hasAttribute('tabindex')).toBe(false)

    const withTabindex = TestBed.createComponent(TabindexHost)
    withTabindex.detectChanges()
    const anchor: HTMLAnchorElement = withTabindex.nativeElement.querySelector('a')
    expect(anchor.getAttribute('tabindex')).toBe('0')
    withTabindex.componentInstance.disabled.set(true)
    withTabindex.detectChanges()
    expect(anchor.getAttribute('tabindex')).toBe('-1')
    withTabindex.componentInstance.disabled.set(false)
    withTabindex.detectChanges()
    expect(anchor.getAttribute('tabindex')).toBe('0')
  })

  it('forces text-decoration: none with one class more than a global a:hover rule', () => {
    const scss = readStylesheet('button/button.scss')
    expect(scss).toMatch(/:host\(a\.gbt-button\)\s*\{[^}]*text-decoration:\s*none/)
  })

  it('lets a consumer class through next to the button classes', () => {
    const fixture = TestBed.createComponent(ClassHost)
    fixture.detectChanges()
    const link: HTMLAnchorElement = fixture.nativeElement.querySelector('a')
    expect(link.classList.contains('my-link')).toBe(true)
    expect(link.classList.contains('gbt-button')).toBe(true)
  })

  describe('disabled', () => {
    it('exposes aria-disabled and takes the link out of the tab order', () => {
      const { link } = renderLink((host) => host.disabled.set(true))
      expect(link.getAttribute('aria-disabled')).toBe('true')
      expect(link.getAttribute('tabindex')).toBe('-1')
    })

    it('does not navigate: the default action is prevented', () => {
      const { link } = renderLink((host) => host.disabled.set(true))
      const event = new MouseEvent('click', { bubbles: true, cancelable: true })
      link.dispatchEvent(event)
      expect(event.defaultPrevented).toBe(true)
    })

    it('stops the click before a router-link-like listener on the same anchor, and before the consumer (click)', () => {
      const { fixture, link } = renderLink((host) => host.disabled.set(true))
      link.click()
      expect(FakeNavigate.navigations).toBe(0)
      expect(fixture.componentInstance.clicks()).toBe(0)
    })

    it('blocks a click that lands on the icon inside the link as well', () => {
      const { fixture, link } = renderLink((host) => {
        host.iconName.set('check')
        host.disabled.set(true)
      })
      link.querySelector<HTMLElement>('gbt-icon')!.click()
      expect(FakeNavigate.navigations).toBe(0)
      expect(fixture.componentInstance.clicks()).toBe(0)
    })

    it('also blocks a middle click (auxclick) from opening the link', () => {
      const { link } = renderLink((host) => host.disabled.set(true))
      const event = new MouseEvent('auxclick', { bubbles: true, cancelable: true, button: 1 })
      link.dispatchEvent(event)
      expect(event.defaultPrevented).toBe(true)
    })

    it('dims the link and shows the not-allowed cursor', () => {
      const { link } = renderLink((host) => host.disabled.set(true))
      expect(getComputedStyle(link).cursor).toBe('not-allowed')
      expect(getComputedStyle(link).opacity).toBe('0.5')
    })

    it('behaves normally again once re-enabled', () => {
      const { fixture, link } = renderLink((host) => host.disabled.set(true))
      fixture.componentInstance.disabled.set(false)
      fixture.detectChanges()
      expect(link.hasAttribute('aria-disabled')).toBe(false)
      expect(link.hasAttribute('tabindex')).toBe(false)

      const event = new MouseEvent('click', { bubbles: true, cancelable: true })
      link.dispatchEvent(event)
      expect(event.defaultPrevented).toBe(false)
      expect(FakeNavigate.navigations).toBe(1)
      expect(fixture.componentInstance.clicks()).toBe(1)
    })
  })

  describe('enabled', () => {
    it('lets the click through to the router link and to the consumer handler', () => {
      const { fixture, link } = renderLink()
      const event = new MouseEvent('click', { bubbles: true, cancelable: true })
      link.dispatchEvent(event)
      expect(event.defaultPrevented).toBe(false)
      expect(FakeNavigate.navigations).toBe(1)
      expect(fixture.componentInstance.clicks()).toBe(1)
    })
  })

  it('presents no accessibility violation as a text link-button', async () => {
    const { fixture } = renderLink()
    await expectNoA11yViolations(fixture.nativeElement)
  })

  it('presents no accessibility violation when disabled, with an icon, and in each variant', async () => {
    for (const variant of ['secondary', 'danger', 'ghost', 'ghost-danger', 'link'] as const) {
      const { fixture } = renderLink((host) => {
        host.variant.set(variant)
        host.iconName.set('check')
        host.disabled.set(true)
      })
      await expectNoA11yViolations(fixture.nativeElement)
    }
  })

  it('presents no accessibility violation as an icon-only link with an accessible name', async () => {
    const fixture = TestBed.createComponent(IconOnlyHost)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })

  it('never imports @angular/router: the button module stays router-agnostic', () => {
    const ts = readFileSync(join(process.cwd(), 'projects/gabarit/button/button.ts'), 'utf8')
    expect(ts).not.toMatch(/from ['"]@angular\/router['"]/)
  })
})

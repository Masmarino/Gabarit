import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { readStylesheet } from '../src/testing/stylesheet'
describe('AppShell collapsed rail flyout', () => {
  const root = join(process.cwd(), 'projects/gabarit/src/lib')

  it('lets the flyout label out: neither the collapsed rail nor its links clip their box', () => {
    const componentScss = readFileSync(join(root, '../../app-shell/app-shell.scss'), 'utf8')
    const collapsedRail = componentScss.slice(
      componentScss.indexOf('&--collapsed {'),
      componentScss.indexOf('&__brand'),
    )
    expect(collapsedRail).toContain('width: 64px')
    expect(collapsedRail).toContain('overflow: visible')

    const utilities = readFileSync(join(root, 'tokens/_utilities.scss'), 'utf8')
    const collapsedLink = utilities.slice(
      utilities.indexOf('.gbt-app-shell__nav--collapsed'),
      utilities.indexOf('> span {', utilities.indexOf('.gbt-app-shell__nav--collapsed')),
    )
    expect(collapsedLink).toContain('overflow: visible')
  })

  it('still clips when expanded and in the drawer', () => {
    const componentScss = readFileSync(join(root, '../../app-shell/app-shell.scss'), 'utf8')
    const baseNav = componentScss.slice(
      componentScss.indexOf('&__nav {'),
      componentScss.indexOf('&--collapsed {'),
    )
    expect(baseNav).toContain('overflow-x: hidden')

    const utilities = readStylesheet(join(root, 'tokens/_utilities.scss'))
    const baseLink = utilities.slice(
      utilities.indexOf('.gbt-app-shell__link {'),
      utilities.indexOf('@media (min-width: 769px)'),
    )
    expect(baseLink).toContain('overflow: hidden')
  })

  function flyoutSource(): string {
    const utilities = readFileSync(join(root, 'tokens/_utilities.scss'), 'utf8')
    const start = utilities.indexOf('@mixin flyout')
    return utilities.slice(start, utilities.indexOf('@media (min-width: 769px)', start))
  }

  it('paints the flyout in the primary text colour, above the header, never in the white of the current link', () => {
    const flyout = flyoutSource()
    expect(flyout).toContain('color: var(--text-primary)')
    const zIndex = Number(/z-index:\s*(\d+)/.exec(flyout)?.[1])
    expect(zIndex).toBeGreaterThan(1010)
  })

  it('shows the flyout on hover only where a pointer hovers, and on keyboard focus always', () => {
    const utilities = readFileSync(join(root, 'tokens/_utilities.scss'), 'utf8')
    const collapsed = utilities.slice(utilities.indexOf('.gbt-app-shell__nav--collapsed'))
    const hoverMedia = collapsed.indexOf('@media (hover: hover)')
    expect(hoverMedia).toBeGreaterThan(-1)
    expect(collapsed.indexOf('&:hover > span')).toBeGreaterThan(hoverMedia)
    expect(collapsed.indexOf('&:focus-visible > span')).toBeLessThan(hoverMedia)
    expect(collapsed.match(/:hover > span/g)?.length).toBe(1)
  })

  it('bridges the gap between the link and the flyout, so the pointer can reach it', () => {
    const flyout = flyoutSource()
    const gap = Number(/left:\s*calc\(100% \+ ([\d.]+)rem\)/.exec(flyout)?.[1])
    const bridge = flyout.slice(flyout.indexOf('&::before'))
    const bridgeWidth = Number(/width:\s*([\d.]+)rem/.exec(bridge)?.[1])
    expect(gap).toBeGreaterThan(0)
    expect(bridge).toContain('right: 100%')
    expect(bridgeWidth).toBeGreaterThanOrEqual(gap)
  })
})

describe('AppShell', () => {
  it('publishes link styles in the global stylesheet, outside encapsulation', () => {
    const root = join(process.cwd(), 'projects/gabarit/src/lib')
    const utilities = readFileSync(join(root, 'tokens/_utilities.scss'), 'utf8')
    const componentScss = readFileSync(join(root, '../../app-shell/app-shell.scss'), 'utf8')
    expect(utilities).toContain('.gbt-app-shell__link')
    expect(componentScss).not.toContain('__link')
  })

  it('lays the ground under the whole shell: the rail, the bar and the page have no ground of their own', () => {
    const componentScss = readStylesheet('app-shell/app-shell.scss')
    const shell = componentScss
    const block = (start: string, end: string) =>
      shell.slice(shell.indexOf(start), shell.indexOf(end, shell.indexOf(start)))
    expect(block('.gbt-app-shell {', '&__skip')).toContain('@include glass.ground')
    expect(block('&__nav {', '&__brand')).not.toMatch(/background|frame-tokens/)
    expect(block('&__content {', '&:focus-visible')).not.toMatch(
      /background|border-top-left-radius/,
    )
    expect(block('&__header {', '\n  }')).toContain('var(--gbt-shell-header-bg, var(--gbt-ground))')
    expect(block('&__bottom {', '\n  }')).toContain('background-attachment: fixed')
    expect(shell).not.toMatch(/--frame|frame-tokens|frame-sheen|--gbt-bar-shade|\$corner/)
  })

  it('lets the nav blur with the page behind the search backdrop, except when the mobile drawer is open', () => {
    const componentScss = readStylesheet('app-shell/app-shell.scss')
    const desktopNav = componentScss.slice(
      componentScss.indexOf('&__nav {'),
      componentScss.indexOf('&__brand'),
    )
    const drawerNav = componentScss.slice(
      componentScss.indexOf('&__nav {', componentScss.indexOf('@media (max-width')),
      componentScss.indexOf('&--open'),
    )
    expect(desktopNav).not.toContain('z-index')
    expect(drawerNav).toContain('z-index: 1030')
  })

  it('narrows the nav to an icon rail when collapsed', () => {
    const componentScss = readStylesheet('app-shell/app-shell.scss')
    const desktopNav = componentScss.slice(
      componentScss.indexOf('&__nav {'),
      componentScss.indexOf('&__brand'),
    )
    expect(desktopNav).toContain('&--collapsed')
    expect(desktopNav).toContain('width: 64px')
    expect(desktopNav).toContain('transition: width')
    expect(desktopNav).toContain('overflow-x: hidden')
  })

  it('holds the rail and the header to the window, the rail scrolling on its own under a fixed bottom', () => {
    const componentScss = readStylesheet('app-shell/app-shell.scss')
    const rule = (selector: string) => {
      const start = componentScss.indexOf(selector)
      return componentScss.slice(start, componentScss.indexOf('\n  }', start))
    }
    const nav = rule('&__nav {')
    expect(nav).toContain('position: sticky')
    expect(nav).toContain('height: 100dvh')
    expect(nav).toContain('overflow-y: auto')
    const bottom = rule('&__bottom {')
    expect(bottom).toContain('position: sticky')
    expect(bottom).toContain('bottom: 0')
    const header = rule('&__header {')
    expect(header).toContain('position: sticky')
    expect(header).toContain('top: 0')
    expect(header).toContain('var(--gbt-shell-header-bg, var(--gbt-ground))')
  })

  it('draws the rail and the bar on the ground, with no sheen and no shadow of the bar', () => {
    const scss = readStylesheet('app-shell/app-shell.scss')
    const header = scss.slice(scss.indexOf('&__header {'), scss.indexOf('&__toggle {'))
    expect(header).not.toContain('box-shadow')
    expect(header).not.toContain('::after')
  })

  it('on a wide screen, holds the rail and the bar still and lets the page scroll its own content', () => {
    const componentScss = readStylesheet('app-shell/app-shell.scss')
    const block = (start: string, end: string) =>
      componentScss.slice(componentScss.indexOf(start), componentScss.indexOf(end))
    const frame = block('.gbt-app-shell {', '&__skip {')
    expect(frame).toMatch(
      /@media \(min-width: \$drawer-breakpoint \+ 1\) \{\s*height: 100vh;\s*height: 100dvh;\s*min-height: 0;\s*overflow: hidden;/,
    )
    const content = block('&__content {', '@media (max-width: $drawer-breakpoint)')
    expect(content).toMatch(
      /@media \(min-width: \$drawer-breakpoint \+ 1\) \{\s*min-height: 0;\s*overflow-y: auto;/,
    )
    expect(componentScss).not.toContain('radial-gradient')
    expect(frame).toMatch(/@media print \{\s*height: auto;\s*overflow: visible;/)
    expect(content).toMatch(/@media print \{\s*overflow: visible;/)
  })

  it('animates the collapse-toggle icon rotation, guarded by prefers-reduced-motion', () => {
    const componentScss = readStylesheet('app-shell/app-shell.scss')
    const toggleRule = componentScss.slice(
      componentScss.indexOf('&__collapse-toggle {'),
      componentScss.indexOf('&__body'),
    )
    expect(toggleRule).toContain('rotate(180deg)')
    expect(toggleRule).toContain('transition: transform')

    const reducedMotion = componentScss.slice(
      componentScss.indexOf('@media (prefers-reduced-motion: reduce)'),
    )
    expect(reducedMotion).toContain('&__nav')
    expect(reducedMotion).toContain('&__collapse-toggle')
  })

  it('hides the collapse-toggle button below the drawer breakpoint — collapsing to a rail is a desktop-only concept', () => {
    const componentScss = readStylesheet('app-shell/app-shell.scss')
    const desktopToggleRule = componentScss.slice(
      componentScss.indexOf('&__collapse-toggle {'),
      componentScss.indexOf('&__body'),
    )
    expect(desktopToggleRule).not.toContain('display: none')

    const drawerBlock = componentScss.slice(
      componentScss.indexOf('@media (max-width'),
      componentScss.lastIndexOf('@media (prefers-reduced-motion: reduce)'),
    )
    expect(drawerBlock).toContain('&__collapse-toggle')
    const drawerToggleRule = drawerBlock.slice(drawerBlock.indexOf('&__collapse-toggle'))
    expect(drawerToggleRule).toContain('display: none')
  })

  it('reveals a collapsed link label on hover/focus via the global stylesheet, not the component one', () => {
    const utilities = readStylesheet('src/lib/tokens/_utilities.scss')
    expect(utilities).toContain('.gbt-app-shell__nav--collapsed')
    const collapsedRule = utilities.slice(utilities.indexOf('.gbt-app-shell__nav--collapsed'))
    expect(collapsedRule).toContain('width: 0')
    expect(collapsedRule).toContain('opacity: 0')
    expect(collapsedRule.replace(/\s+/g, ' ')).toContain('transition: opacity')
    expect(collapsedRule).toContain(':hover > span')
    expect(collapsedRule).toContain(':focus-visible > span')

    const componentScss = readStylesheet('app-shell/app-shell.scss')
    expect(componentScss).not.toContain('__link')
  })

  it('keeps the collapsed link icon anchored — no justify-content jump, no static-to-absolute jump during the collapse animation itself', () => {
    const utilities = readStylesheet('src/lib/tokens/_utilities.scss')
    const collapsedBlock = utilities.slice(
      utilities.indexOf('.gbt-app-shell__nav--collapsed'),
      utilities.indexOf('.gbt-container'),
    )
    expect(collapsedBlock).not.toContain('justify-content')

    const baseSpanRule = collapsedBlock.slice(
      collapsedBlock.indexOf('> span {'),
      collapsedBlock.indexOf(':hover > span'),
    )
    expect(baseSpanRule).not.toContain('position: absolute')

    const hoverRule = collapsedBlock.slice(collapsedBlock.indexOf(':hover > span'))
    expect(hoverRule).toContain('@include flyout')
    const flyoutMixin = utilities.slice(
      utilities.indexOf('@mixin flyout'),
      utilities.indexOf('.gbt-app-shell__nav--collapsed'),
    )
    expect(flyoutMixin).toContain('position: absolute')
  })

  it("keeps the two files' desktop-only guards in sync (769px = 768px drawer breakpoint + 1)", () => {
    const componentScss = readStylesheet('app-shell/app-shell.scss')
    const breakpointMatch = componentScss.match(/\$drawer-breakpoint:\s*(\d+)px/)
    expect(breakpointMatch).not.toBeNull()
    const drawerBreakpoint = Number(breakpointMatch![1])

    const utilities = readStylesheet('src/lib/tokens/_utilities.scss')
    expect(utilities).toContain(`@media (min-width: ${drawerBreakpoint + 1}px)`)
  })
})

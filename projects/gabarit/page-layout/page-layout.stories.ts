import {
  type Meta,
  type StoryObj,
  componentWrapperDecorator,
  moduleMetadata,
} from '@storybook/angular-vite'
import { expect, waitFor } from 'storybook/test'
import { darkTheme } from '../.storybook/preview'
import type { StoryArgs } from '../.storybook/story-args'
import {
  demoCard,
  FILES_CARD,
  inContentArea,
  muted,
  NAV_LIST,
  README_CARD,
  withLayoutIcons,
} from '../.storybook/layout-story-helpers'
import { Badge } from '../badge/badge'
import { Button } from '../button/button'
import { PageHeader } from '../page-header/page-header'
import { Panel } from '../panel/panel'
import { UserChip } from '../user-chip/user-chip'
import { PageLayout } from './page-layout'

const HEADER = `
  <gbt-page-header heading="harbor">
    <gbt-badge header-badges>Public</gbt-badge>
    <span header-meta>florian · A self-hosted Git forge written in Rust</span>
    <gbt-button header-actions variant="secondary" size="small" text="Follow" />
  </gbt-page-header>`

const ASIDE = `
  <div page-aside>
    <gbt-panel heading="About" [headingLevel]="2">
      <p style="margin: 0 0 0.5rem;">A self-hosted Git forge written in Rust.</p>
      ${muted('Created 8 months ago · 12.4 MB')}
    </gbt-panel>
    <gbt-panel heading="Topics" [headingLevel]="2">
      <p style="margin: 0;">rust · git · self-hosting</p>
    </gbt-panel>
    <gbt-panel heading="Contributors" [headingLevel]="2">
      <ul style="display: flex; flex-direction: column; gap: 0.5rem; margin: 0; padding: 0; list-style: none;">
        <li><gbt-user-chip name="Florian Simon" /></li>
        <li><gbt-user-chip name="Alice Martin" /></li>
        <li><gbt-user-chip name="Bastien Petit" /></li>
      </ul>
    </gbt-panel>
  </div>`

const MAIN = `${HEADER}<div style="display: flex; flex-direction: column; gap: 1.5rem;">${FILES_CARD}${README_CARD}</div>`

const NAV = `
  <div page-nav>
    <gbt-panel heading="Files" [headingLevel]="2">${NAV_LIST}</gbt-panel>
  </div>`

async function expectCleanGrid({ canvasElement }: { canvasElement: HTMLElement }) {
  const host = canvasElement.querySelector('gbt-page-layout') as HTMLElement
  const grid = host.querySelector('.gbt-page-layout') as HTMLElement
  const region = (selector: string) => grid.querySelector(`:scope > ${selector}`) as HTMLElement
  const hasNav = region('.gbt-page-layout__nav').childNodes.length > 0
  const hasAside = region('.gbt-page-layout__aside').childNodes.length > 0
  const asideStart = host.dataset['asidePosition'] === 'start'
  const width = host.getBoundingClientRect().width
  if (width === 0) return // Hidden docs frame: no layout.

  const expectedColumns =
    width < 769 ? 1 : hasNav && hasAside && width >= 1101 ? 3 : hasNav || hasAside ? 2 : 1
  const style = getComputedStyle(grid)
  const columns = style.gridTemplateColumns.split(' ')
  const rows = style.gridTemplateRows.split(' ')
  await expect(columns, `columns at ${width}px`).toHaveLength(expectedColumns)
  await expect(
    columns.filter((track) => parseFloat(track) === 0),
    'empty column tracks',
  ).toEqual([])
  await expect(
    rows.filter((track) => parseFloat(track) === 0),
    'empty row tracks',
  ).toEqual([])

  const origin = grid.getBoundingClientRect()
  const main = region('.gbt-page-layout__main').getBoundingClientRect()
  if (!(hasNav && expectedColumns === 1)) {
    await expect(Math.round(main.top), 'main top').toBe(Math.round(origin.top))
  }
  if (!hasNav && !(asideStart && hasAside && expectedColumns > 1)) {
    await expect(Math.round(main.left), 'main left').toBe(Math.round(origin.left))
  }
}

async function expectStickyNav({ canvasElement }: { canvasElement: HTMLElement }) {
  await expectCleanGrid({ canvasElement })
  const doc = canvasElement.ownerDocument.documentElement
  const view = canvasElement.ownerDocument.defaultView!
  if (doc.clientWidth === 0) return // Hidden docs frame: no layout.
  const host = canvasElement.querySelector('gbt-page-layout') as HTMLElement
  const nav = host.querySelector('.gbt-page-layout__nav') as HTMLElement
  const main = host.querySelector('.gbt-page-layout__main') as HTMLElement
  await expect(host.hasAttribute('data-sticky-nav'), 'sticky-nav attribute').toBe(true)
  if (host.getBoundingClientRect().width < 769) {
    await expect(getComputedStyle(nav).position, 'stacked nav').not.toBe('sticky')
    return
  }
  await expect(getComputedStyle(nav).position, 'nav position').toBe('sticky')

  const navTop = nav.getBoundingClientRect().top + view.scrollY
  const distance = Math.min(600, doc.scrollHeight - doc.clientHeight)
  await expect(distance, 'room to scroll (a long main column)').toBeGreaterThan(navTop + 100)
  view.scrollTo(0, distance)
  try {
    await waitFor(() => expect(Math.round(view.scrollY)).toBe(Math.round(distance)))
    const box = nav.getBoundingClientRect()
    await expect(Math.round(box.top), 'nav 1rem under the top of the viewport').toBe(16)
    await expect(box.bottom, 'nav still in view').toBeLessThanOrEqual(view.innerHeight)
    await expect(main.getBoundingClientRect().top, 'main column scrolled up').toBeLessThan(0)
    await expect(box.height, 'nav as tall as its content').toBeLessThan(
      main.getBoundingClientRect().height,
    )
  } finally {
    view.scrollTo(0, 0)
  }
}

const meta: Meta<PageLayout> = {
  title: 'Layouts/PageLayout',
  component: PageLayout,
  parameters: { layout: 'fullscreen' },
  decorators: [
    withLayoutIcons,
    moduleMetadata({ imports: [PageHeader, Panel, UserChip, Badge, Button] }),
    inContentArea,
  ],
  argTypes: {
    width: { control: 'inline-radio', options: ['narrow', 'default', 'wide', 'full'] },
    asideWidth: { control: 'inline-radio', options: ['sm', 'md', 'lg'] },
    asidePosition: { control: 'inline-radio', options: ['start', 'end'] },
  },
  args: {
    width: 'default',
    asideWidth: 'md',
    asidePosition: 'end',
    navLabel: 'Page navigation',
    asideLabel: null,
    stickyNav: false,
  },
  play: expectCleanGrid,
}

export default meta
type Story = StoryObj<PageLayout>

const layout = (slots: string) => (args: StoryArgs<PageLayout>) => ({
  props: args,
  template: `<gbt-page-layout [width]="width" [asideWidth]="asideWidth" [asidePosition]="asidePosition" [navLabel]="navLabel" [asideLabel]="asideLabel" [stickyNav]="stickyNav">${slots}</gbt-page-layout>`,
})

export const MainOnly: Story = {
  render: layout(MAIN),
}

export const MainAndAside: Story = {
  render: layout(`${MAIN}${ASIDE}`),
}

export const AsideStart: Story = {
  args: { asidePosition: 'start' },
  render: layout(`${MAIN}${ASIDE}`),
}

export const NavMainAside: Story = {
  args: { width: 'full', navLabel: 'Repository files' },
  render: layout(`${NAV}${MAIN}${ASIDE}`),
}

export const NavAndMain: Story = {
  args: { width: 'full', navLabel: 'Repository files' },
  render: layout(`${NAV}${MAIN}`),
}

const LONG_MAIN = `${HEADER}<div style="display: flex; flex-direction: column; gap: 1.5rem;">${FILES_CARD}${README_CARD}${[
  'Installation',
  'Configuration',
  'Deployment',
  'Backups',
  'Upgrading',
]
  .map((title) =>
    demoCard(
      title,
      `${muted('A long section: the navigation column stays in view while the page scrolls.')}<p style="margin: 0.75rem 0 0;">${'Lorem ipsum dolor sit amet, consectetur adipiscing elit. '.repeat(6)}</p>`,
    ),
  )
  .join('')}</div>`

export const StickyNav: Story = {
  args: { width: 'wide', navLabel: 'Wiki pages', stickyNav: true },
  render: layout(`${NAV}${LONG_MAIN}`),
  play: expectStickyNav,
}

const widthDemo = (label: string) =>
  `${HEADER.replace('heading="harbor"', `heading="Width ${label}"`)}${demoCard('Content', muted('The layout centres itself and stops at this width; the shell already adds 1rem of margin.'))}`

export const WidthNarrow: Story = {
  args: { width: 'narrow' },
  render: layout(widthDemo('narrow (640px)')),
}

export const WidthDefault: Story = {
  args: { width: 'default' },
  render: layout(`${widthDemo('default (1200px)')}${ASIDE}`),
}

export const WidthWide: Story = {
  args: { width: 'wide' },
  render: layout(`${widthDemo('wide (1440px)')}${ASIDE}`),
}

export const WidthFull: Story = {
  args: { width: 'full' },
  render: layout(`${widthDemo('full (no limit)')}${ASIDE}`),
}

export const AsideSmall: Story = {
  args: { asideWidth: 'sm' },
  render: layout(`${MAIN}${ASIDE}`),
}

export const AsideLarge: Story = {
  args: { asideWidth: 'lg' },
  render: layout(`${MAIN}${ASIDE}`),
}

const atWidth = (px: number) =>
  componentWrapperDecorator(
    (story) =>
      `<div style="width: ${px}px; max-width: 100%; box-sizing: border-box; border: 1px dashed var(--border-color);">${story}</div>`,
  )

export const Resizable: Story = {
  args: { width: 'full', navLabel: 'Repository files' },
  render: layout(`${NAV}${MAIN}${ASIDE}`),
  decorators: [
    componentWrapperDecorator(
      (story) =>
        `<div style="width: 1200px; min-width: 300px; max-width: 100%; box-sizing: border-box; overflow: auto; resize: horizontal; border: 1px dashed var(--border-color); padding: 0.5rem;">${story}</div>`,
    ),
  ],
}

export const PhoneWidth: Story = {
  args: { width: 'full', navLabel: 'Repository files' },
  render: layout(`${NAV}${MAIN}${ASIDE}`),
  decorators: [atWidth(343)],
}

export const BelowTwoColumns: Story = {
  args: { width: 'full', navLabel: 'Repository files' },
  render: layout(`${NAV}${MAIN}${ASIDE}`),
  decorators: [atWidth(700)],
}

export const TwoColumnsWithNav: Story = {
  args: { width: 'full', navLabel: 'Repository files' },
  render: layout(`${NAV}${MAIN}${ASIDE}`),
  decorators: [atWidth(900)],
}

export const ThreeColumnsWide: Story = {
  args: { width: 'full', navLabel: 'Repository files' },
  render: layout(`${NAV}${MAIN}${ASIDE}`),
  decorators: [atWidth(1280)],
}

/** Conditional content needs one root element to reach its slot. */
export const ConditionalSlots: Story = {
  args: { width: 'wide' },
  render: (args) => ({
    props: { ...args, showAside: true },
    template: `
      <label style="display: inline-flex; gap: 0.5rem; margin-bottom: 1rem; color: var(--text-primary);">
        <input type="checkbox" [checked]="showAside" (change)="showAside = !showAside" /> Show the aside
      </label>
      <gbt-page-layout [width]="width" [asideWidth]="asideWidth">
        ${MAIN}
        @if (showAside) {
          ${ASIDE}
        }
      </gbt-page-layout>`,
  }),
}

export const Dark: Story = {
  decorators: [darkTheme],
  render: layout(`${MAIN}${ASIDE}`),
}

import { type Meta, type StoryObj, componentWrapperDecorator } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'
import { SkeletonList } from './skeleton-list'

const inCard = componentWrapperDecorator(
  (story) =>
    `<div style="box-sizing:border-box;max-width:36rem;margin:1rem;border-radius:var(--gbt-radius-glass);background:var(--gbt-glass-regular);backdrop-filter:var(--gbt-glass-blur);box-shadow:var(--gbt-glass-rim-light), var(--gbt-depth-glass);overflow:hidden">${story}</div>`,
)

const meta: Meta<SkeletonList> = {
  title: 'Molecules/SkeletonList',
  component: SkeletonList,
  decorators: [inCard],
  argTypes: {
    leading: { control: 'inline-radio', options: ['circle', 'square', 'none'] },
    lines: { control: 'inline-radio', options: [1, 2, 3] },
  },
  args: {
    rows: 4,
    leading: 'circle',
    leadingSize: '1rem',
    lines: 2,
    loadingLabel: 'Loading…',
    padded: true,
  },
}

export default meta
type Story = StoryObj<SkeletonList>

export const Default: Story = {}

export const Avatars: Story = { args: { leadingSize: '2.25rem', rows: 3 } }

export const Squares: Story = { args: { leading: 'square', leadingSize: '1.5rem' } }

export const SingleLine: Story = { args: { leading: 'none', lines: 1, rows: 5 } }

export const ThreeLines: Story = { args: { lines: 3, leadingSize: '2rem', rows: 3 } }

export const Bare: Story = { args: { padded: false } }

export const Dark: Story = { decorators: [darkTheme] }

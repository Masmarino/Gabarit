import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'
import { MediaButton } from '@masmarino/gabarit/media-button'
import { SectionHeader, SelectionBar } from './section-header'

const meta: Meta<SectionHeader> = {
  title: 'Molecules/SectionHeader',
  component: SectionHeader,
}

export default meta
type Story = StoryObj<SectionHeader>

const defaultTemplate = `<div style="display:grid;gap:12px;width:420px">
        <gbt-section-header title="Reminders"><span counts>3 to do</span><button gbtMediaButton type="button" icon="plus" aria-label="Add a reminder"></button></gbt-section-header>
        <gbt-selection-bar label="3 selected"><button gbtMediaButton type="button" icon="check" aria-label="Tick"></button><button gbtMediaButton type="button" icon="trash-2" aria-label="Delete"></button></gbt-selection-bar>
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [SectionHeader, SelectionBar, MediaButton] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }

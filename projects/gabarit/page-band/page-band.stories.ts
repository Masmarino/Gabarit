import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'
import { MediaButton } from '@masmarino/gabarit/media-button'
import { PageBand, WindowHeader } from './page-band'

const meta: Meta<PageBand> = {
  title: 'Organisms/PageBand',
  component: PageBand,
}

export default meta
type Story = StoryObj<PageBand>

const defaultTemplate = `<div style="width:460px">
        <gbt-window-header title="Settings" subtitle="Marie" icon="settings"><button gbtMediaButton type="button" icon="x" aria-label="Close"></button></gbt-window-header>
        <gbt-page-band icon="bell" title="Notifications" summary="What reaches you, and when." />
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [PageBand, WindowHeader, MediaButton] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }

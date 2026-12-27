import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'
import { MediaButton } from '@masmarino/gabarit/media-button'
import { HoverActions } from './hover-actions'

const meta: Meta<HoverActions> = {
  title: 'Molecules/HoverActions',
  component: HoverActions,
}

export default meta
type Story = StoryObj<HoverActions>

const defaultTemplate = `<div class="gbt-hover-group" tabindex="0" role="group" aria-label="A note" style="position:relative;width:260px;padding:14px;border:1px solid var(--gbt-hairline);border-radius:10px">
        Put the pointer on this note
        <gbt-hover-actions><button gbtMediaButton type="button" icon="pin" aria-label="Pin" size="26" iconSize="13"></button><button gbtMediaButton type="button" icon="x" aria-label="Delete" size="26" iconSize="13"></button></gbt-hover-actions>
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [HoverActions, MediaButton] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }

import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { MediaButton } from './media-button'

const meta: Meta<MediaButton> = {
  title: 'Atoms/MediaButton',
  component: MediaButton,
}

export default meta
type Story = StoryObj<MediaButton>

const defaultTemplate = `<div style="display:flex;gap:1rem;align-items:center;padding:1rem;background:#1d1a17">
        <button gbtMediaButton type="button" icon="mic" aria-label="Microphone" ground="#3a352f" ink="#fff" [toggled]="true"></button>
        <button gbtMediaButton type="button" icon="phone" aria-label="Hang up" ground="#c0392b" ink="#fff" size="44" iconSize="20"></button>
        <button gbtMediaButton type="button" icon="skip-forward" aria-label="Next" ink="#fff"></button>
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [MediaButton] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }

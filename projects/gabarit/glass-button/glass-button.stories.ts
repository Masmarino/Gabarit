import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { GlassButton } from './glass-button'

const meta: Meta<GlassButton> = {
  title: 'Atoms/GlassButton',
  component: GlassButton,
}

export default meta
type Story = StoryObj<GlassButton>

const defaultTemplate = `<div style="display:flex;gap:1rem;align-items:center">
        <button gbtGlassButton type="button" icon="x" aria-label="Close"></button>
        <button gbtGlassButton type="button" icon="plus" aria-label="Add" size="44"></button>
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [GlassButton] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }

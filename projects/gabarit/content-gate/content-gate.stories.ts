import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'
import { Button } from '@masmarino/gabarit/button'
import { MediaButton } from '@masmarino/gabarit/media-button'
import { ContentGate, WelcomeCard } from './content-gate'

const meta: Meta<ContentGate> = {
  title: 'Molecules/ContentGate',
  component: ContentGate,
}

export default meta
type Story = StoryObj<ContentGate>

const defaultTemplate = `<div style="width:440px">
        <gbt-welcome-card title="Welcome among the marmots" message="Say hello in the general channel."><button gbtMediaButton type="button" icon="x" aria-label="Close"></button></gbt-welcome-card>
        <div style="position:relative;height:290px;margin-top:12px"><gbt-content-gate mark="18+" title="For adults" message="This channel may hold pictures that are not for everyone."><gbt-button size="small" text="Go in" /></gbt-content-gate></div>
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [ContentGate, WelcomeCard, Button, MediaButton] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }

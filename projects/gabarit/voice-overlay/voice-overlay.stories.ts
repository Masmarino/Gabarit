import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'
import { Avatar } from '@masmarino/gabarit/avatar'
import { VoiceOverlayRow } from './voice-overlay'

const meta: Meta<VoiceOverlayRow> = {
  title: 'Molecules/VoiceOverlay',
  component: VoiceOverlayRow,
}

export default meta
type Story = StoryObj<VoiceOverlayRow>

const defaultTemplate = `<div style="padding:1rem;background:#5a6b7a;width:200px">
        <gbt-voice-overlay-row name="Ada" [speaking]="true"><gbt-avatar name="Ada" size="sm" /></gbt-voice-overlay-row>
        <gbt-voice-overlay-row name="Sam" [muted]="true"><gbt-avatar name="Sam" size="sm" /></gbt-voice-overlay-row>
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [VoiceOverlayRow, Avatar] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }

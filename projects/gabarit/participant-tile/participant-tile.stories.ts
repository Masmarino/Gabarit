import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'
import { Avatar } from '@masmarino/gabarit/avatar'
import { ParticipantTile } from './participant-tile'

const meta: Meta<ParticipantTile> = {
  title: 'Organisms/ParticipantTile',
  component: ParticipantTile,
}

export default meta
type Story = StoryObj<ParticipantTile>

const defaultTemplate = `<div style="display:grid;grid-template-columns:repeat(2,190px);gap:10px;padding:10px;background:#0e0d0c">
        <gbt-participant-tile name="Marie" speaking><gbt-avatar name="Marie Curie" size="lg" /></gbt-participant-tile>
        <gbt-participant-tile name="Hugo" [states]="['mic-off']" said="microphone off"><gbt-avatar name="Hugo Petit" size="lg" /></gbt-participant-tile>
        <gbt-participant-tile name="Camille with a long name" sharing><gbt-avatar name="Camille Roy" size="lg" /></gbt-participant-tile>
        <gbt-participant-tile name="Noa" compact style="width:96px"><gbt-avatar name="Noa" size="sm" /></gbt-participant-tile>
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [ParticipantTile, Avatar] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }

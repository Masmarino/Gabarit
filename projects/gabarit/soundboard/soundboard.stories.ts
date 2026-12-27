import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { Soundboard, SoundTile, SoundSection, Offer } from './soundboard'

const meta: Meta<Soundboard> = {
  title: 'Organisms/Soundboard',
  component: Soundboard,
}

export default meta
type Story = StoryObj<Soundboard>

const defaultTemplate = `<gbt-soundboard label="Sounds">
        <gbt-sound-section>Friends</gbt-sound-section>
        <button gbtSoundTile type="button" name="Applause">👏</button>
        <button gbtSoundTile type="button" name="Drum roll">🥁</button>
        <button gbtSoundTile type="button" name="A very long name of sound">🎺</button>
        <gbt-sound-section>Family</gbt-sound-section>
        <button gbtSoundTile type="button" name="Bell">🔔</button>
      </gbt-soundboard>
      <button gbtOffer type="button" style="width:288px;margin-top:8px">Use sounds from elsewhere</button>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [Soundboard, SoundTile, SoundSection, Offer] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }

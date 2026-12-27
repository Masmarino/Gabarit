import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'
import { Artwork } from '@masmarino/gabarit/artwork'
import { MediaButton } from '@masmarino/gabarit/media-button'
import { MiniPlayer, NowPlaying, PlayingTitle, Scrubber, PlayerToggle, PlayerNote } from './player'

const meta: Meta<MiniPlayer> = {
  title: 'Organisms/Player',
  component: MiniPlayer,
}

export default meta
type Story = StoryObj<MiniPlayer>

const defaultTemplate = `<div style="display:grid;gap:16px;width:360px">
        <gbt-now-playing label="Now playing" tint="#7a4e9c">
          <gbt-playing-title title="Harbour" subtitle="Lea Martin"><gbt-artwork [size]="180" tint="#7a4e9c" /></gbt-playing-title>
          <gbt-scrubber foot label="Position" [share]="0.4" elapsed="1:12" left="-2:03" mark="Lossless" />
          <div foot style="display:flex;justify-content:center;gap:8px">
            <button gbtPlayerToggle type="button" icon="shuffle" [on]="true" aria-label="Shuffle"></button>
            <button gbtPlayerToggle type="button" icon="repeat" [on]="false" aria-label="Repeat"></button>
            <button gbtPlayerToggle type="button" icon="clock" note="12 min" aria-label="Timer, 12 min"></button>
          </div>
          <gbt-player-note foot icon="monitor">Living room</gbt-player-note>
        </gbt-now-playing>
        <gbt-mini-player title="Harbour" subtitle="Lea Martin" label="Harbour, Lea Martin: open the player"><gbt-artwork cover [size]="34" [radius]="6" tint="#7a4e9c" /><button gbtMediaButton type="button" icon="pause" aria-label="Pause"></button><button gbtMediaButton type="button" icon="skip-forward" aria-label="Next"></button></gbt-mini-player>
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: {
      imports: [
        MiniPlayer,
        NowPlaying,
        PlayingTitle,
        Scrubber,
        PlayerToggle,
        PlayerNote,
        Artwork,
        MediaButton,
      ],
    },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }

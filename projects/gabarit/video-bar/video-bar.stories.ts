import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'
import { MediaButton } from '@masmarino/gabarit/media-button'
import { VideoBar } from './video-bar'

const meta: Meta<VideoBar> = {
  title: 'Molecules/VideoBar',
  component: VideoBar,
}

export default meta
type Story = StoryObj<VideoBar>

const defaultTemplate = `<gbt-video-bar label="Position in the video" [share]="0.3" at="0:12" length="1:40" style="width:380px"><button gbtMediaButton type="button" icon="pause" ink="#fff" ground="rgb(255 255 255 / 14%)" aria-label="Pause"></button></gbt-video-bar>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [VideoBar, MediaButton] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }

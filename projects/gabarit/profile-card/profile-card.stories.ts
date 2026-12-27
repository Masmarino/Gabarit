import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'
import { Avatar } from '@masmarino/gabarit/avatar'
import { MediaButton } from '@masmarino/gabarit/media-button'
import { ProfileCard, ProfileSection, ProfileReply } from './profile-card'

const meta: Meta<ProfileCard> = {
  title: 'Organisms/ProfileCard',
  component: ProfileCard,
}

export default meta
type Story = StoryObj<ProfileCard>

const defaultTemplate = `<div style="display:flex;gap:16px">
        <gbt-profile-card label="Marie" tint="#3a6b8a">
          <button menu gbtMediaButton type="button" icon="ellipsis" aria-label="More"></button>
          <gbt-avatar picture name="Marie Curie" size="lg" />
          <strong>Marie Curie</strong>
          <gbt-profile-section title="About">Walks, mountains, chemistry.</gbt-profile-section>
          <gbt-profile-section title="Member since" [card]="true">3 March 2026</gbt-profile-section>
          <gbt-profile-reply placeholder="Message @marie" value="Hello" />
        </gbt-profile-card>
        <gbt-profile-card label="Hugo" tint="#7a3b9a" tintEnd="#1f7a6a" [themed]="true">
          <gbt-avatar picture name="Hugo Petit" size="lg" />
          <strong>Hugo Petit</strong>
          <gbt-profile-reply placeholder="Message @hugo" />
        </gbt-profile-card>
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [ProfileCard, ProfileSection, ProfileReply, Avatar, MediaButton] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }

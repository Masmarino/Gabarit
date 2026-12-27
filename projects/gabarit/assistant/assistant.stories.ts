import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'
import { Button } from '@masmarino/gabarit/button'
import { Icon } from '@masmarino/gabarit/icon'
import { MediaButton } from '@masmarino/gabarit/media-button'
import { ProgressBar } from '@masmarino/gabarit/progress-bar'
import { Idea } from '@masmarino/gabarit/suggestion'
import {
  AssistantHeader,
  AssistantComposer,
  AssistantOffer,
  AssistantWelcome,
  InstallCard,
} from './assistant'

const meta: Meta<AssistantHeader> = {
  title: 'Organisms/Assistant',
  component: AssistantHeader,
}

export default meta
type Story = StoryObj<AssistantHeader>

const defaultTemplate = `<div style="display:grid;gap:14px;width:360px">
        <gbt-assistant-header name="Nova" status="Thinking…"><gbt-icon portrait name="sparkles" /><button gbtMediaButton type="button" icon="x" aria-label="Close"></button></gbt-assistant-header>
        <gbt-assistant-offer title="What can I do for you?" detail="In this conversation">
          <button gbtIdea type="button" look="row">Sum up what I missed</button>
          <button gbtIdea type="button" look="row" icon="calendar">Find an evening for everyone</button>
        </gbt-assistant-offer>
        <gbt-install-card title="Nova is on her way" message="You can close this window." note="1.2 GB of 2 GB"><gbt-progress-bar progress label="Download" [share]="0.6" /><gbt-button size="small" variant="secondary" text="Pause" /></gbt-install-card>
        <gbt-assistant-composer><input type="text" placeholder="Ask Nova" aria-label="Ask Nova" /><button after gbtMediaButton type="button" icon="arrow-up" aria-label="Send"></button></gbt-assistant-composer>
        <gbt-assistant-welcome title="Meet Nova" message="She helps you on this device, and tells no one." note="You can turn her off at any time."><gbt-button text="Turn on" /></gbt-assistant-welcome>
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: {
      imports: [
        AssistantHeader,
        AssistantComposer,
        AssistantOffer,
        AssistantWelcome,
        InstallCard,
        Button,
        Icon,
        MediaButton,
        ProgressBar,
        Idea,
      ],
    },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }

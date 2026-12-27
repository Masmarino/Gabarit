import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'
import { Button } from '@masmarino/gabarit/button'
import { GlassButton } from '@masmarino/gabarit/glass-button'
import {
  Composer,
  ComposerContext,
  Attachment,
  ComposerHint,
  ComposerClosed,
  ComposerGate,
} from './composer'

const meta: Meta<Composer> = {
  title: 'Organisms/Composer',
  component: Composer,
}

export default meta
type Story = StoryObj<Composer>

const defaultTemplate = `<div style="display:grid;gap:14px;width:420px">
        <div>
          <gbt-composer-context title="Answer to Camille">See you there at noon</gbt-composer-context>
          <div style="display:flex;gap:6px;padding:0 14px 6px"><gbt-attachment name="Quote.pdf" size="120 KB" /></div>
          <gbt-composer-hint icon="clock" [error]="true">Wait 5 seconds before the next message</gbt-composer-hint>
          <gbt-composer>
            <button before gbtGlassButton type="button" icon="plus" aria-label="Join a file" size="40"></button>
            <textarea rows="1" placeholder="Message" aria-label="Message"></textarea>
            <button after gbtGlassButton type="button" icon="mic" aria-label="Voice message" size="40"></button>
          </gbt-composer>
        </div>
        <gbt-composer-closed icon="lock">Only the moderators write here</gbt-composer-closed>
        <gbt-composer-gate title="Read the rules" detail="Before writing here" body="Be kind."><gbt-button size="small" text="I accept" /></gbt-composer-gate>
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: {
      imports: [
        Composer,
        ComposerContext,
        Attachment,
        ComposerHint,
        ComposerClosed,
        ComposerGate,
        Button,
        GlassButton,
      ],
    },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }

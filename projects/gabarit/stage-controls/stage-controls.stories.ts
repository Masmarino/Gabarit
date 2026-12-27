import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { StageButton, StageTabs, StagePill, StageSwitch } from './stage-controls'

const meta: Meta<StageButton> = {
  title: 'Molecules/StageControls',
  component: StageButton,
}

export default meta
type Story = StoryObj<StageButton>

const defaultTemplate = `<div style="display:grid;gap:14px;width:300px;padding:16px;background:#171513;border-radius:14px">
        <div style="display:flex;gap:8px"><button gbtStageButton type="button" icon="phone" tone="go">Join</button><button gbtStageButton type="button" icon="monitor" tone="stop">Stop</button><button gbtStageButton type="button" icon="monitor">Share</button></div>
        <gbt-stage-tabs label="What to share" [tabs]="[{ id: 'screens', label: 'Screens' }, { id: 'windows', label: 'Windows' }]" chosen="screens" />
        <div style="display:flex;gap:6px"><button gbtStagePill type="button" icon="monitor" chosen>Marie's screen</button><button gbtStagePill type="button" icon="users">Everyone</button></div>
        <button gbtStageSwitch type="button" icon="volume" title="Share the sound too" detail="What this computer plays" [on]="true"></button>
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [StageButton, StageTabs, StagePill, StageSwitch] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }

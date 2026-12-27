import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'
import { Button } from '@masmarino/gabarit/button'
import { Idea, Suggestion, SuggestionCard, SuggestionItem, ApprovalCard } from './suggestion'

const meta: Meta<Idea> = {
  title: 'Molecules/Suggestion',
  component: Idea,
}

export default meta
type Story = StoryObj<Idea>

const defaultTemplate = `<div style="display:grid;gap:12px;width:360px;justify-items:start">
        <button gbtIdea type="button">Plan my week</button>
        <button gbtIdea type="button" look="pill" icon="calendar">What do I have tomorrow?</button>
        <button gbtIdea type="button" look="row" icon="clock">Remind me of something</button>
        <gbt-suggestion title="Add to the calendar" detail="Train · tomorrow 9:12" icon="calendar" warning="Dentist at the same time" />
        <gbt-suggestion title="Added" detail="Train · tomorrow 9:12" [done]="true" undoLabel="Undo" />
        <gbt-suggestion-card title="Three things to do" style="width:100%;box-sizing:border-box">
          <button gbtSuggestionItem type="button" title="Book the refuge" detail="Before Friday"></button>
          <button gbtSuggestionItem type="button" title="Buy the tickets" [accepted]="true"></button>
        </gbt-suggestion-card>
        <gbt-approval-card question="Delete the three old reminders?"><gbt-button size="small" text="Delete" /><gbt-button size="small" variant="secondary" text="Keep" /></gbt-approval-card>
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: {
      imports: [Idea, Suggestion, SuggestionCard, SuggestionItem, ApprovalCard, Button],
    },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }

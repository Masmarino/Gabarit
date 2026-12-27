import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'
import { Avatar } from '@masmarino/gabarit/avatar'
import { Icon } from '@masmarino/gabarit/icon'
import { SearchResult, SuggestionRow } from './search-result'

const meta: Meta<SearchResult> = {
  title: 'Molecules/SearchResult',
  component: SearchResult,
}

export default meta
type Story = StoryObj<SearchResult>

const defaultTemplate = `<div style="display:grid;gap:4px;width:360px">
        <button gbtSearchResult type="button" title="Marie" place="# general" time="Yesterday" [excerpt]="[{ text: 'We leave for the ' }, { text: 'holidays', found: true }, { text: ' on Friday evening, bring your boots.' }]"><gbt-avatar portrait name="Marie Curie" /></button>
        <button gbtSuggestionRow type="button" title="Hugo Petit" detail="hugo" highlighted><gbt-avatar name="Hugo Petit" size="sm" /></button>
        <button gbtSuggestionRow type="button" title="In a channel" typed="in:" detail="the name of a channel" stacked><gbt-icon name="hash" /></button>
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [SearchResult, SuggestionRow, Avatar, Icon] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }

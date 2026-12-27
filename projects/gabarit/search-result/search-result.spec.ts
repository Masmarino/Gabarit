import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { Avatar } from '@masmarino/gabarit/avatar'
import { Icon } from '@masmarino/gabarit/icon'
import { SearchResult, SuggestionRow } from './search-result'

@Component({
  imports: [SearchResult, SuggestionRow, Avatar, Icon],
  template: `<div style="display:grid;gap:4px;width:360px">
    <button
      gbtSearchResult
      type="button"
      title="Marie"
      place="# general"
      time="Yesterday"
      [excerpt]="[
        { text: 'We leave for the ' },
        { text: 'holidays', found: true },
        { text: ' on Friday evening, bring your boots.' },
      ]"
    >
      <gbt-avatar portrait name="Marie Curie" />
    </button>
    <button gbtSuggestionRow type="button" title="Hugo Petit" detail="hugo" highlighted>
      <gbt-avatar name="Hugo Petit" size="sm" />
    </button>
    <button
      gbtSuggestionRow
      type="button"
      title="In a channel"
      typed="in:"
      detail="the name of a channel"
      stacked
    >
      <gbt-icon name="hash" />
    </button>
  </div>`,
})
class Examples {}

describe('SearchResult', () => {
  it('marks the words that were searched', () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    const found = fixture.nativeElement.querySelector('mark')
    expect(found.textContent).toBe('holidays')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})

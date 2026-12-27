import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import {
  PickerTabs,
  PickerRailItem,
  PickerSection,
  PickerCell,
  PickerEmpty,
  PickerFoot,
} from './emoji-picker'

@Component({
  imports: [PickerTabs, PickerRailItem, PickerSection, PickerCell, PickerEmpty, PickerFoot],
  template: `<div style="display:grid;gap:10px;width:360px">
    <gbt-picker-tabs
      label="What to send"
      [tabs]="[
        { id: 'emoji', label: 'Emojis', icon: 'smile' },
        { id: 'sticker', label: 'Stickers', icon: 'star' },
        { id: 'gif', label: 'GIFs', icon: 'image' },
      ]"
      chosen="emoji"
    />
    <gbt-picker-tabs
      label="Which pictures"
      look="pills"
      [tabs]="[
        { id: 'now', label: 'Trending', icon: 'activity' },
        { id: 'mine', label: 'Favourites', icon: 'star' },
      ]"
      chosen="now"
    />
    <div style="display:flex;gap:4px">
      <button gbtPickerRailItem type="button" aria-label="Faces" seen>😀</button
      ><button gbtPickerRailItem type="button" aria-label="Animals">🐻</button>
    </div>
    <gbt-picker-section title="Faces" icon="smile" [count]="3" />
    <div>
      <button gbtPickerCell type="button" aria-label="Smile">😀</button
      ><button gbtPickerCell type="button" aria-label="Laugh" chosen>😂</button
      ><button gbtPickerCell type="button" aria-label="Wink">😉</button>
    </div>
    <gbt-picker-empty title="No emoji found" detail="Try another word." />
    <gbt-picker-foot name="Laugh" from="Emojis" aside="⌘E"
      ><span aria-hidden="true">😂</span></gbt-picker-foot
    >
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(PickerTabs)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('PickerTabs', () => {
  it('opens another tab', () => {
    const { fixture, host } = setup({
      label: 'What to send',
      tabs: [
        { id: 'emoji', label: 'Emojis', icon: 'smile' },
        { id: 'gif', label: 'GIFs', icon: 'image' },
      ],
      chosen: 'emoji',
    })
    host.querySelectorAll<HTMLInputElement>('input')[1].click()
    expect(fixture.componentInstance.chosen()).toBe('gif')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})

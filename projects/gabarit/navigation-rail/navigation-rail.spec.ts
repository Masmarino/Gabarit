import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { Disc } from '@masmarino/gabarit/disc'
import { NavigationRail, RailItem, RailButton, RailSearch } from './navigation-rail'

@Component({
  imports: [NavigationRail, RailItem, RailButton, RailSearch, Disc],
  template: `<gbt-navigation-rail style="height:380px">
    <gbt-disc brand size="36">G</gbt-disc>
    <button gbtRailSearch type="button" title="Search" shortcut="⌘K" keys="Meta+K"></button>
    <button gbtRailItem type="button" icon="message-circle" [current]="true">Messages</button>
    <button gbtRailItem type="button" icon="users" [count]="3">Groups</button>
    <button gbtRailItem type="button" icon="calendar">Calendar</button>
    <button
      foot
      gbtRailButton
      type="button"
      icon="mic"
      aria-label="Voice"
      [on]="true"
      [busy]="true"
    ></button>
    <button foot gbtRailButton type="button" icon="bell" aria-label="Notifications"></button>
    <button
      foot
      gbtRailButton
      type="button"
      icon="settings"
      aria-label="Settings"
      [large]="true"
    ></button>
  </gbt-navigation-rail>`,
})
class Examples {}

describe('NavigationRail', () => {
  it('marks the open page and says what waits', () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    const [messages, groups]: HTMLElement[] = [
      ...fixture.nativeElement.querySelectorAll('button[gbtRailItem]'),
    ]
    expect(messages.getAttribute('aria-current')).toBe('page')
    expect(groups.getAttribute('aria-current')).toBeNull()
    expect(groups.textContent).toContain('3 unread')
  })

  it('has a setting one turns on, a plain button, a shortcut', () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    const buttons: HTMLElement[] = [
      ...fixture.nativeElement.querySelectorAll('button[gbtRailButton]'),
    ]
    expect(buttons.map((button) => button.getAttribute('aria-pressed'))).toEqual([
      'true',
      null,
      null,
    ])
    expect(
      fixture.nativeElement
        .querySelector('button[gbtRailSearch]')
        .getAttribute('aria-keyshortcuts'),
    ).toBe('Meta+K')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})

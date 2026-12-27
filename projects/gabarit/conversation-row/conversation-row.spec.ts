import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { Avatar } from '@masmarino/gabarit/avatar'
import { ConversationRow, ConversationTile } from './conversation-row'

@Component({
  imports: [ConversationRow, ConversationTile, Avatar],
  template: `<div style="width:320px">
    <div style="display:flex;gap:4px">
      <button gbtConversationTile type="button" title="Marie" [unread]="true">
        <gbt-avatar name="Marie Curie" size="lg" />
      </button>
      <button gbtConversationTile type="button" title="The mountain weekend" [selected]="true">
        <gbt-avatar name="The Mountain" size="lg" />
      </button>
    </div>
    <button
      gbtConversationRow
      type="button"
      title="Camille"
      time="10:42"
      preview="See you there at noon, in front of the station"
      [selected]="true"
    >
      <gbt-avatar name="Camille Roy" />
    </button>
    <button
      gbtConversationRow
      type="button"
      title="Hugo"
      time="09:00"
      typing="is typing…"
      [unread]="2"
    >
      <gbt-avatar name="Hugo Petit" />
    </button>
    <button
      gbtConversationRow
      type="button"
      title="Karim"
      time="Monday"
      preview="Take your time!"
      [muted]="true"
    >
      <gbt-avatar name="Karim Ali" />
    </button>
  </div>`,
})
class Examples {}

describe('ConversationRow', () => {
  it('says who, when, what waits and which is open', () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    const [camille, hugo, karim]: HTMLElement[] = [
      ...fixture.nativeElement.querySelectorAll('button[gbtConversationRow]'),
    ]
    expect(camille.getAttribute('aria-current')).toBe('true')
    expect(hugo.textContent).toContain('is typing…')
    expect(hugo.textContent).toContain('2 unread')
    expect(karim.textContent).toContain('muted')
  })

  it('marks a pinned one that has something new', () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    const tile: HTMLElement = fixture.nativeElement.querySelector('button[gbtConversationTile]')
    expect(tile.querySelector('.gbt-conversation-tile__dot')).not.toBeNull()
    expect(tile.textContent).toContain('unread')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})

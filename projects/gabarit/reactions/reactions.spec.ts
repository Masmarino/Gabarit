import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { ChatBubble } from '@masmarino/gabarit/chat-bubble'
import { ReactionCluster, ReactionBar, ReactionRow } from './reactions'

@Component({
  imports: [ReactionCluster, ReactionBar, ReactionRow, ChatBubble],
  template: `<div style="display:grid;gap:36px;width:360px;padding-top:20px">
    <gbt-chat-bubble style="position:relative"
      >The sunrise this morning<button
        gbtReactions
        type="button"
        aria-label="Reactions: heart, laugh"
        [reactions]="[{ emoji: '😍', mine: true }, { emoji: '😂' }]"
      ></button
    ></gbt-chat-bubble>
    <gbt-chat-bubble side="mine" style="position:relative;justify-self:end"
      >I arrive at 9:12<button
        gbtReactions
        type="button"
        aria-label="Reactions: pig"
        [mine]="true"
        [reactions]="[{ emoji: '🐷' }]"
      ></button
    ></gbt-chat-bubble>
    <gbt-reaction-bar
      chosen="👍"
      [emojis]="[
        { emoji: '❤️', label: 'Heart' },
        { emoji: '👍', label: 'Thumb up' },
        { emoji: '😂', label: 'Laugh' },
      ]"
    />
    <gbt-reaction-row name="Marie" detail="10:42" emoji="😍" />
  </div>`,
})
class Examples {}

describe('ReactionCluster', () => {
  it('hangs the reactions, mine apart', () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    const cluster: HTMLElement = fixture.nativeElement.querySelector('button[gbtReactions]')
    expect(cluster.querySelectorAll('.gbt-reactions__bubble').length).toBe(2)
    expect(cluster.querySelectorAll('.gbt-reactions__bubble--mine').length).toBe(1)
  })

  it('offers the quick ones, each by its name', () => {
    const fixture = TestBed.createComponent(ReactionBar)
    fixture.componentRef.setInput('emojis', [{ emoji: '❤️', label: 'Heart' }])
    fixture.componentRef.setInput('chosen', '❤️')
    const chosen = vi.fn()
    fixture.componentInstance.choose.subscribe(chosen)
    fixture.detectChanges()
    const heart: HTMLElement = fixture.nativeElement.querySelector('button')
    expect(heart.getAttribute('aria-label')).toBe('Heart')
    expect(heart.getAttribute('aria-pressed')).toBe('true')
    heart.click()
    expect(chosen).toHaveBeenCalledWith('❤️')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})

import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { Avatar } from '@masmarino/gabarit/avatar'
import { StoryCard, StoryHead, StoryViews, StoryReply, StoryPerson } from './story-viewer'

@Component({
  imports: [StoryCard, StoryHead, StoryViews, StoryReply, StoryPerson, Avatar],
  template: `<div style="display:grid;gap:14px;width:320px">
    <div style="display:flex">
      <gbt-story-person name="You" label="You: your story" addLabel="Publish a story"
        ><gbt-avatar name="Ada King" size="lg" /></gbt-story-person
      ><gbt-story-person name="Marie" label="Marie: open their stories"
        ><gbt-avatar name="Marie Curie" size="lg"
      /></gbt-story-person>
    </div>
    <gbt-story-card
      label="Marie's story, 1 of 3"
      words="At the sea until Sunday"
      [count]="3"
      color="#2f5f7a"
      style="height:420px"
    >
      <gbt-story-head head name="Marie" when="2 h ago"
        ><gbt-avatar portrait name="Marie Curie" size="sm"
      /></gbt-story-head>
      <gbt-story-reply
        ><input type="text" aria-label="Reply to Marie" placeholder="Reply…"
      /></gbt-story-reply>
    </gbt-story-card>
    <div style="background:#2f5f7a;padding:10px;border-radius:14px">
      <gbt-story-views
        label="Seen by"
        [people]="[
          { name: 'Hugo', when: '2 h' },
          { name: 'Camille', when: '3 h' },
        ]"
      />
    </div>
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(StoryCard)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('StoryCard', () => {
  it('goes back and on, and has nothing before the first', () => {
    const { fixture, host } = setup({ label: "Marie's story", count: 3, at: 0 })
    const next = vi.fn()
    fixture.componentInstance.next.subscribe(next)
    expect(host.querySelector('.gbt-story-card__back')).toBeNull()
    host.querySelector<HTMLButtonElement>('.gbt-story-card__next')!.click()
    expect(next).toHaveBeenCalledOnce()
    fixture.componentRef.setInput('at', 1)
    fixture.detectChanges()
    expect(host.querySelector('.gbt-story-card__back')).not.toBeNull()
    expect(host.querySelectorAll('.gbt-story-card__seen').length).toBe(2)
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})

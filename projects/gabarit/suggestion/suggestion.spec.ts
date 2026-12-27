import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { Button } from '@masmarino/gabarit/button'
import { Idea, Suggestion, SuggestionCard, SuggestionItem, ApprovalCard } from './suggestion'

@Component({
  imports: [Idea, Suggestion, SuggestionCard, SuggestionItem, ApprovalCard, Button],
  template: `<div style="display:grid;gap:12px;width:360px;justify-items:start">
    <button gbtIdea type="button">Plan my week</button>
    <button gbtIdea type="button" look="pill" icon="calendar">What do I have tomorrow?</button>
    <button gbtIdea type="button" look="row" icon="clock">Remind me of something</button>
    <gbt-suggestion
      title="Add to the calendar"
      detail="Train · tomorrow 9:12"
      icon="calendar"
      warning="Dentist at the same time"
    />
    <gbt-suggestion title="Added" detail="Train · tomorrow 9:12" [done]="true" undoLabel="Undo" />
    <gbt-suggestion-card title="Three things to do" style="width:100%;box-sizing:border-box">
      <button
        gbtSuggestionItem
        type="button"
        title="Book the refuge"
        detail="Before Friday"
      ></button>
      <button gbtSuggestionItem type="button" title="Buy the tickets" [accepted]="true"></button>
    </gbt-suggestion-card>
    <gbt-approval-card question="Delete the three old reminders?"
      ><gbt-button size="small" text="Delete" /><gbt-button
        size="small"
        variant="secondary"
        text="Keep"
    /></gbt-approval-card>
  </div>`,
})
class Examples {}

describe('Idea', () => {
  it('accepts, dismisses, then says it is done and can be undone', () => {
    const fixture = TestBed.createComponent(Suggestion)
    fixture.componentRef.setInput('title', 'Add to the calendar')
    fixture.componentRef.setInput('undoLabel', 'Undo')
    const [accept, dismiss, undo] = [vi.fn(), vi.fn(), vi.fn()]
    fixture.componentInstance.accept.subscribe(accept)
    fixture.componentInstance.dismiss.subscribe(dismiss)
    fixture.componentInstance.undo.subscribe(undo)
    fixture.detectChanges()
    const buttons = () =>
      [...fixture.nativeElement.querySelectorAll('button')] as HTMLButtonElement[]
    buttons()[0].click()
    expect(buttons()[1].getAttribute('aria-label')).toBe('Dismiss')
    buttons()[1].click()
    expect(accept).toHaveBeenCalledOnce()
    expect(dismiss).toHaveBeenCalledOnce()
    fixture.componentRef.setInput('done', true)
    fixture.detectChanges()
    expect(buttons()[0].disabled).toBe(true)
    buttons()[1].click()
    expect(undo).toHaveBeenCalledOnce()
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})

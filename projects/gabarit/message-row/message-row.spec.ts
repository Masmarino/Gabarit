import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { Avatar } from '@masmarino/gabarit/avatar'
import { MessageRow } from './message-row'

@Component({
  imports: [MessageRow, Avatar],
  template: `<div style="width:400px">
    <gbt-message-row author="Marie" time="10:42"
      ><gbt-avatar avatar name="Marie Curie" /> The refuge is booked.</gbt-message-row
    >
    <gbt-message-row author="Marie" time="10:43" [grouped]="true"
      >See you on Saturday.</gbt-message-row
    >
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(MessageRow)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('MessageRow', () => {
  it('hides the name of a message that follows, but not from a screen reader', () => {
    const { fixture, host } = setup({ author: 'Marie', time: '10:42' })
    expect(host.querySelector('.gbt-message-row__author')!.textContent).toBe('Marie')
    fixture.componentRef.setInput('grouped', true)
    fixture.detectChanges()
    expect(host.querySelector('.gbt-message-row__head--hidden')).not.toBeNull()
    expect(host.textContent).toContain('Marie')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})

import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { LongList } from './long-list'

@Component({
  imports: [LongList],
  template: `<gbt-long-list label="Conversation" fromEnd style="height:160px;width:280px">
    <p>Are you there?</p>
    <p>Yes!</p>
    <p>We leave at eight.</p>
    <p>I bring the bread.</p>
    <p>And the cheese?</p>
    <p>The last message, in view.</p>
  </gbt-long-list>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(LongList)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('LongList', () => {
  it('follows its end when it is a conversation', () => {
    const { host } = setup({ label: 'Conversation', fromEnd: true, rowHeight: 40 })
    expect(host.classList).toContain('gbt-long-list--end')
    expect(host.style.getPropertyValue('--row')).toBe('40px')
    expect(host.tabIndex).toBe(0)
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})

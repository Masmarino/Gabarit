import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { TranscriptEntry } from './transcript'

@Component({
  imports: [TranscriptEntry],
  template: `<div style="display:grid;gap:8px;width:420px">
    <gbt-transcript-entry who="You" [mine]="true">Run the tests again.</gbt-transcript-entry>
    <gbt-transcript-entry who="Assistant">All the tests pass.</gbt-transcript-entry>
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(TranscriptEntry)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('TranscriptEntry', () => {
  it('says who speaks', () => {
    const { host } = setup({ who: 'You', mine: true })
    expect(host.querySelector('.gbt-transcript-entry__who')!.textContent).toBe('You')
    expect(host.classList).toContain('gbt-transcript-entry--mine')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})

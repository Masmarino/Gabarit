import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { StepRow } from './step-row'

@Component({
  imports: [StepRow],
  template: `<div role="list" aria-label="Steps" style="display:grid;gap:12px;width:300px">
    <gbt-step-row [number]="1" title="Open the app" detail="On your phone" />
    <gbt-step-row [number]="2" title="Scan the code" />
    <gbt-step-row state="done" stateLabel="done" title="Download" />
    <gbt-step-row state="running" stateLabel="under way" title="Install" />
    <gbt-step-row state="waiting" stateLabel="to come" title="Start" />
  </div>`,
})
class Examples {}

describe('StepRow', () => {
  it('shows its number, then its state', () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    const steps: HTMLElement[] = [...fixture.nativeElement.querySelectorAll('gbt-step-row')]
    expect(steps[1].querySelector('.gbt-step-row__number')!.textContent).toBe('2')
    expect(steps[2].textContent).toContain('done')
    expect(steps[2].querySelector('.gbt-step-row__number')).toBeNull()
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})

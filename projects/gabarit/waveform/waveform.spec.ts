import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { Waveform, reduceLevels } from './waveform'

@Component({
  imports: [Waveform],
  template: `<div style="display:grid;gap:1rem">
    <gbt-waveform [progress]="0.4" />
    <gbt-waveform [levels]="[0.1, 0.4, 0.9, 0.6, 0.3, 0.7, 1, 0.2]" count="8" />
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(Waveform)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('Waveform', () => {
  it('draws a bar per part, the played ones in colour', () => {
    const { host } = setup({ count: 10, progress: 0.4 })
    expect(host.querySelectorAll('i').length).toBe(10)
    expect(host.querySelectorAll('.gbt-waveform__played').length).toBe(4)
  })

  it('keeps the loudest of each part', () => {
    expect(reduceLevels([0.1, 0.9, 0.2, 0.3], 2)).toEqual([0.9, 0.3])
    expect(reduceLevels([0.5], 3)).toEqual([0.5, 0.5, 0.5])
    expect(reduceLevels([], 4).every((level) => level > 0 && level <= 1)).toBe(true)
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})

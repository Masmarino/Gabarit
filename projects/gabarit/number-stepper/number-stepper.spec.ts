import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { NumberStepper } from './number-stepper'

@Component({
  imports: [NumberStepper],
  template: `<div style="width:280px">
    <gbt-number-stepper label="People" [value]="4" min="2" max="12" />
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(NumberStepper)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('NumberStepper', () => {
  it('goes up and down within its bounds', () => {
    const { fixture, host } = setup({ label: 'People', value: 2, min: 2, max: 3 })
    const [less, more] = [...host.querySelectorAll('button')]
    expect(less.disabled).toBe(true)
    more.click()
    fixture.detectChanges()
    expect(fixture.componentInstance.value()).toBe(3)
    expect(more.disabled).toBe(true)
  })

  it('is a spin button for the keyboard', () => {
    const { fixture, host } = setup({ label: 'People', value: 5, max: 9 })
    const spin = host.querySelector('[role=spinbutton]')!
    const press = (key: string) => spin.dispatchEvent(new KeyboardEvent('keydown', { key }))
    press('ArrowDown')
    expect(fixture.componentInstance.value()).toBe(4)
    press('End')
    expect(fixture.componentInstance.value()).toBe(9)
    press('Home')
    expect(fixture.componentInstance.value()).toBe(0)
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})

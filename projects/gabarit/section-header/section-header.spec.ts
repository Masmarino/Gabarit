import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { MediaButton } from '@masmarino/gabarit/media-button'
import { SectionHeader, SelectionBar } from './section-header'

@Component({
  imports: [SectionHeader, SelectionBar, MediaButton],
  template: `<div style="display:grid;gap:12px;width:420px">
    <gbt-section-header title="Reminders"
      ><span counts>3 to do</span
      ><button gbtMediaButton type="button" icon="plus" aria-label="Add a reminder"></button
    ></gbt-section-header>
    <gbt-selection-bar label="3 selected"
      ><button gbtMediaButton type="button" icon="check" aria-label="Tick"></button
      ><button gbtMediaButton type="button" icon="trash-2" aria-label="Delete"></button
    ></gbt-selection-bar>
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(SectionHeader)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('SectionHeader', () => {
  it('is a real heading', () => {
    const { host } = setup({ title: 'Reminders' })
    expect(host.querySelector('h2')!.textContent).toBe('Reminders')
  })

  it('says how many are selected', () => {
    const fixture = TestBed.createComponent(SelectionBar)
    fixture.componentRef.setInput('label', '3 selected')
    fixture.detectChanges()
    expect(fixture.nativeElement.getAttribute('role')).toBe('toolbar')
    expect(fixture.nativeElement.querySelector('[role=status]').textContent).toBe('3 selected')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})

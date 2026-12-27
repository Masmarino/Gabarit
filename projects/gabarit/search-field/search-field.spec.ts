import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { SearchField } from './search-field'

@Component({
  imports: [SearchField],
  template: `<div style="display:grid;gap:10px;width:300px">
    <gbt-search-field label="Search the messages" placeholder="Search" size="large" />
    <gbt-search-field label="Search the notes" value="holidays" />
    <gbt-search-field label="Add an item" placeholder="Add an item" icon="plus" size="small" />
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(SearchField)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('SearchField', () => {
  it('empties itself and keeps the keyboard', () => {
    const { fixture, host } = setup({ label: 'Search', value: 'sea' })
    document.body.append(host)
    host.querySelector('button')!.click()
    fixture.detectChanges()
    expect(fixture.componentInstance.value()).toBe('')
    expect(host.querySelector('button')).toBeNull()
    expect(document.activeElement).toBe(host.querySelector('input'))
    host.remove()
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})

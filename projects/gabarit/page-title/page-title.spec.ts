import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { PageTitle } from './page-title'

@Component({
  imports: [PageTitle],
  template: `<gbt-page-title title="Appearance" summary="The colours and the size of the text." />`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(PageTitle)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('PageTitle', () => {
  it('is the h1 of the page, its summary optional', () => {
    const { fixture, host } = setup({ title: 'Appearance' })
    expect(host.querySelector('h1')!.textContent).toBe('Appearance')
    expect(host.querySelector('p')).toBeNull()
    fixture.componentRef.setInput('summary', 'The colours.')
    fixture.detectChanges()
    expect(host.querySelector('p')!.textContent).toBe('The colours.')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})

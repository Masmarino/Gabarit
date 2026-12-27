import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { QrCode } from './qr-code'

@Component({
  imports: [QrCode],
  template: `<gbt-qr-code
    label="Add Marie"
    [width]="3"
    [modules]="[true, false, true, false, true, false, true, true, false]"
    size="160"
    radius="12"
  />`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(QrCode)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('QrCode', () => {
  it('draws a square for each dark module, inside a margin of four', () => {
    const { host } = setup({ label: 'Add Marie', width: 2, modules: [true, false, false, true] })
    expect(host.querySelector('svg')!.getAttribute('viewBox')).toBe('0 0 10 10')
    expect(host.querySelector('path')!.getAttribute('d')).toBe('M4 4h1v1h-1zM5 5h1v1h-1z')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})

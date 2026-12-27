import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { Button } from '@masmarino/gabarit/button'
import { Notice } from './notice'

@Component({
  imports: [Notice, Button],
  template: `<div style="display:grid;gap:10px;width:340px">
    <gbt-notice icon="info">This session is open elsewhere.</gbt-notice>
    <gbt-notice tone="warning" icon="alert-triangle"
      >The connection is slow.<gbt-button action size="small" variant="secondary" text="Try again"
    /></gbt-notice>
    <gbt-notice tone="error" icon="alert-circle" bare>The photo was not sent.</gbt-notice>
    <gbt-notice tone="success" icon="check-circle" small>Saved</gbt-notice>
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(Notice)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('Notice', () => {
  it('is a quiet status, in its tone', () => {
    const { host } = setup({ tone: 'warning', icon: 'info' })
    expect(host.getAttribute('role')).toBe('status')
    expect(host.dataset['tone']).toBe('warning')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})

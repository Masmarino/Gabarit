import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { TextLink } from '@masmarino/gabarit/text-link'
import { ThreadLine } from './thread-line'

@Component({
  imports: [ThreadLine, TextLink],
  template: `<div style="display:grid;gap:8px;justify-items:center">
    <gbt-thread-line icon="phone" title="Audio call" detail="10:42 · 3 min" />
    <gbt-thread-line icon="phone" title="Missed call" detail="11:05" [failed]="true"
      ><button gbtTextLink type="button" [strong]="true" [boxed]="true">
        Call back
      </button></gbt-thread-line
    >
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(ThreadLine)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('ThreadLine', () => {
  it('says what happened, in red when it failed', () => {
    const { host } = setup({ icon: 'phone', title: 'Missed call', failed: true })
    expect(host.querySelector('.gbt-thread-line__title')!.textContent).toBe('Missed call')
    expect(host.classList).toContain('gbt-thread-line--failed')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})

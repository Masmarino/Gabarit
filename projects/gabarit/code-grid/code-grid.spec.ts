import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { CodeGrid } from './code-grid'

@Component({
  imports: [CodeGrid],
  template: `<div style="display:grid;gap:1rem;width:380px">
    <gbt-code-grid
      label="Recovery words"
      [numbered]="true"
      [items]="['anchor', 'bridge', 'candle', 'desert', 'engine', 'forest']"
    />
    <gbt-code-grid label="Safety number" [items]="['48213', '90417', '22860', '71935']" />
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(CodeGrid)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('CodeGrid', () => {
  it('is a list in order for words, a plain one for groups', () => {
    const { fixture, host } = setup({
      label: 'Recovery words',
      numbered: true,
      items: ['anchor', 'bridge'],
    })
    expect(host.querySelectorAll('ol li').length).toBe(2)
    expect(host.querySelector('ol')!.getAttribute('aria-label')).toBe('Recovery words')
    fixture.componentRef.setInput('numbered', false)
    fixture.detectChanges()
    expect(host.querySelector('ol')).toBeNull()
    expect(host.querySelectorAll('ul li').length).toBe(2)
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})

import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { MediaButton } from '@masmarino/gabarit/media-button'
import { PageBand, WindowHeader } from './page-band'

@Component({
  imports: [PageBand, WindowHeader, MediaButton],
  template: `<div style="width:460px">
    <gbt-window-header title="Settings" subtitle="Marie" icon="settings"
      ><button gbtMediaButton type="button" icon="x" aria-label="Close"></button
    ></gbt-window-header>
    <gbt-page-band icon="bell" title="Notifications" summary="What reaches you, and when." />
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(PageBand)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('PageBand', () => {
  it('is the title of its page', () => {
    const { host } = setup({ icon: 'bell', title: 'Notifications', summary: 'What reaches you.' })
    expect(host.querySelector('h1')!.textContent).toBe('Notifications')
    expect(host.textContent).toContain('What reaches you.')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})

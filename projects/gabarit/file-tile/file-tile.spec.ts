import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { MediaButton } from '@masmarino/gabarit/media-button'
import { FileTile, FileCard, FileChip } from './file-tile'

@Component({
  imports: [FileTile, FileCard, FileChip, MediaButton],
  template: `<div style="display:grid;gap:10px;width:340px;justify-items:start">
    <gbt-file-tile name="Quote.pdf" detail="120 KB" style="justify-self:stretch"
      ><button gbtMediaButton type="button" icon="download" aria-label="Save Quote.pdf"></button
    ></gbt-file-tile>
    <button
      gbtFileCard
      type="button"
      aria-label="Open the file, 2 MB"
      name="A very long name of a file for a small card.pdf"
      detail="2 MB"
    ></button>
    <gbt-file-chip name="Quote.pdf" detail="120 KB" />
    <gbt-file-chip name="Video.mov" detail="2 GB" [dropped]="true" />
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(FileTile)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('FileTile', () => {
  it('writes the name over the size', () => {
    const { host } = setup({ name: 'Quote.pdf', detail: '120 KB' })
    expect(host.querySelector('.gbt-file__name')!.textContent).toBe('Quote.pdf')
    expect(host.querySelector('.gbt-file__detail')!.textContent).toBe('120 KB')
  })

  it('has a card one opens, a native button', () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    expect(fixture.nativeElement.querySelector('button[gbtFileCard]').textContent).toContain('2 MB')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})

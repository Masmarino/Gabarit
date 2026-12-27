import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { MediaButton } from '@masmarino/gabarit/media-button'
import { VideoBar } from './video-bar'

@Component({
  imports: [VideoBar, MediaButton],
  template: `<gbt-video-bar
    label="Position in the video"
    [share]="0.3"
    at="0:12"
    length="1:40"
    style="width:380px"
    ><button
      gbtMediaButton
      type="button"
      icon="pause"
      ink="#fff"
      ground="rgb(255 255 255 / 14%)"
      aria-label="Pause"
    ></button
  ></gbt-video-bar>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(VideoBar)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('VideoBar', () => {
  it('moves in the video, and says where in time', () => {
    const { fixture, host } = setup({ label: 'Position', share: 0.3, at: '0:12', length: '1:40' })
    const seek = vi.fn()
    fixture.componentInstance.seek.subscribe(seek)
    const range = host.querySelector('input')!
    expect(range.getAttribute('aria-valuetext')).toBe('0:12')
    range.value = '0.75'
    range.dispatchEvent(new Event('input'))
    expect(seek).toHaveBeenCalledWith(0.75)
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})

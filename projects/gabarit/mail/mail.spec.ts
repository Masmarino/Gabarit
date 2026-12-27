import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { Avatar } from '@masmarino/gabarit/avatar'
import { MediaButton } from '@masmarino/gabarit/media-button'
import { MailRow, FoldedMail, MailPaper, PicturePlace, AddressToken, HeaderLine } from './mail'

@Component({
  imports: [
    MailRow,
    FoldedMail,
    MailPaper,
    PicturePlace,
    AddressToken,
    HeaderLine,
    Avatar,
    MediaButton,
  ],
  template: `<div style="display:grid;gap:10px;width:360px">
    <button
      gbtMailRow
      type="button"
      from="Ada King"
      subject="Lunch on Friday"
      excerpt="See you at noon in front of the station, I have booked a table for four."
      time="10:12"
      unread
      starred
      [count]="3"
    >
      <gbt-avatar portrait name="Ada King" />
    </button>
    <button
      gbtMailRow
      type="button"
      from="Paul Noir"
      subject="Your tickets"
      excerpt="They are joined to this mail."
      time="Yesterday"
      folder="Travel"
      chosen
    >
      <gbt-avatar portrait name="Paul Noir" />
    </button>
    <button
      gbtFoldedMail
      type="button"
      from="Ada"
      excerpt="Noon suits me too, thank you!"
      time="9:58"
    >
      <gbt-avatar name="Ada King" size="sm" />
    </button>
    <div>
      <gbt-header-line title="To"
        ><gbt-address-token name="Ada" address="ada@example.org"
          ><button
            gbtMediaButton
            type="button"
            icon="x"
            [size]="18"
            [iconSize]="10"
            aria-label="Remove Ada"
          ></button></gbt-address-token
        ><gbt-address-token name="hugo" [valid]="false"
      /></gbt-header-line>
    </div>
    <gbt-mail-paper
      ><p>Hello,</p>
      <blockquote>See you at noon?</blockquote>
      <gbt-picture-place [width]="220" [height]="70"
        >Picture blocked</gbt-picture-place
      ></gbt-mail-paper
    >
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(MailRow)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('MailRow', () => {
  it('says that it is not read, and how many it holds', () => {
    const { fixture, host } = setup({ from: 'Ada', subject: 'Lunch', unread: true, count: 3 })
    expect(host.textContent).toContain('unread')
    expect(host.querySelector('.gbt-mail-row__count')!.textContent).toBe('3')
    fixture.componentRef.setInput('count', 1)
    fixture.detectChanges()
    expect(host.querySelector('.gbt-mail-row__count')).toBeNull()
  })

  it('says that an address is wrong', () => {
    const fixture = TestBed.createComponent(AddressToken)
    fixture.componentRef.setInput('name', 'hugo')
    fixture.componentRef.setInput('valid', false)
    fixture.detectChanges()
    expect(fixture.nativeElement.textContent).toContain('not an address')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})

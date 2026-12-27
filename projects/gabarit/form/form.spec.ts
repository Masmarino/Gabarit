import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { Form, FormSection, FormRow, FormRowButton, LabeledContent } from './form'

@Component({
  imports: [Form, FormSection, FormRow, FormRowButton, LabeledContent],
  template: `<div style="width:400px">
    <gbt-form title="Notifications" detail="What reaches you, and when.">
      <gbt-form-section title="Sounds" icon="volume" note="Calls always ring.">
        <gbt-form-row><gbt-labeled-content title="Sound">Bell</gbt-labeled-content></gbt-form-row>
        <gbt-form-row
          ><gbt-labeled-content title="Quiet hours">22:00 – 7:00</gbt-labeled-content></gbt-form-row
        >
        <button gbtFormRowButton type="button" icon="plus">Add a sound</button>
      </gbt-form-section>
      <gbt-form-section title="This device" separated>
        <gbt-form-row><gbt-labeled-content title="Name">Mac</gbt-labeled-content></gbt-form-row>
        <button gbtFormRowButton type="button" icon="trash-2" destructive>
          Remove this device
        </button>
      </gbt-form-section>
    </gbt-form>
  </div>`,
})
class Examples {}

describe('Form', () => {
  it('gives its page a title, and its sections theirs', () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    const host: HTMLElement = fixture.nativeElement
    expect(host.querySelector('h1')!.textContent).toBe('Notifications')
    expect([...host.querySelectorAll('h2')].map((title) => title.textContent!.trim())).toEqual([
      'Sounds',
      'This device',
    ])
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})

import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { TimeGrid, MonthGrid, AgendaRow, cascade } from './calendar'

@Component({
  imports: [TimeGrid, AgendaRow],
  template: `<div style="display:grid;gap:16px;width:420px">
    <gbt-time-grid
      style="height:280px"
      label="Hours of the week"
      [now]="10.4"
      [from]="8"
      [days]="[
        {
          id: 'mon',
          name: 'MON',
          number: '3',
          label: 'Monday 3 March',
          events: [{ id: 'a', title: 'Dentist', time: '9:00', from: 9, to: 10, color: '#2f8f6f' }],
        },
        {
          id: 'tue',
          name: 'TUE',
          number: '4',
          label: 'Tuesday 4 March',
          today: true,
          allDay: [{ id: 'b', title: 'Holidays', color: '#4b6dc8' }],
          events: [
            { id: 'c', title: 'Team', time: '9:30', from: 9.5, to: 11.5 },
            { id: 'd', title: 'Call', time: '10:30', from: 10.5, to: 12, color: '#7a4e9c' },
          ],
        },
      ]"
    />
    <div>
      <button
        gbtAgendaRow
        type="button"
        title="Team lunch"
        time="12:30 – 14:00"
        place="Café des Arts"
        color="#2f8f6f"
      ></button>
      <button gbtAgendaRow type="button" title="Call Marie" time="18:00"></button>
    </div>
  </div>`,
})
class Examples {}

describe('TimeGrid', () => {
  it('cascades the events that overlap', () => {
    const placed = cascade([
      { id: 'b', title: 'B', from: 10, to: 12 },
      { id: 'a', title: 'A', from: 9, to: 11 },
      { id: 'c', title: 'C', from: 13, to: 14 },
    ])
    expect(placed.map((event) => event.id)).toEqual(['a', 'b', 'c'])
    expect(placed[0].left).toBe(0)
    expect(placed[1].left + placed[1].width).toBeCloseTo(100)
    expect(placed[2].width).toBe(100)
  })

  it('opens an event, and a day', () => {
    const fixture = TestBed.createComponent(MonthGrid)
    fixture.componentRef.setInput('names', ['MON'])
    fixture.componentRef.setInput('days', [
      { id: 'd', number: '3', label: '3 March', today: true, events: [{ id: 'e', title: 'Team' }] },
    ])
    const said: string[] = []
    fixture.componentInstance.opened.subscribe((id) => said.push(id))
    fixture.componentInstance.dayOpened.subscribe((id) => said.push(id))
    fixture.detectChanges()
    const buttons: HTMLButtonElement[] = [...fixture.nativeElement.querySelectorAll('button')]
    expect(buttons[0].getAttribute('aria-current')).toBe('date')
    buttons.forEach((button) => button.click())
    expect(said).toEqual(['d', 'e'])
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})

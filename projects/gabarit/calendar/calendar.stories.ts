import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { TimeGrid, MonthGrid, CalendarEvent, AgendaRow } from './calendar'

const meta: Meta<TimeGrid> = {
  title: 'Organisms/Calendar',
  component: TimeGrid,
}

export default meta
type Story = StoryObj<TimeGrid>

const defaultTemplate = `<div style="display:grid;gap:16px;width:420px">
        <gbt-time-grid style="height:280px" label="Hours of the week" [now]="10.4" [from]="8" [days]="[
          { id: 'mon', name: 'MON', number: '3', label: 'Monday 3 March', events: [{ id: 'a', title: 'Dentist', time: '9:00', from: 9, to: 10, color: '#2f8f6f' }] },
          { id: 'tue', name: 'TUE', number: '4', label: 'Tuesday 4 March', today: true, allDay: [{ id: 'b', title: 'Holidays', color: '#4b6dc8' }], events: [{ id: 'c', title: 'Team', time: '9:30', from: 9.5, to: 11.5 }, { id: 'd', title: 'Call', time: '10:30', from: 10.5, to: 12, color: '#7a4e9c' }] }
        ]" />
        <div>
          <button gbtAgendaRow type="button" title="Team lunch" time="12:30 – 14:00" place="Café des Arts" color="#2f8f6f"></button>
          <button gbtAgendaRow type="button" title="Call Marie" time="18:00"></button>
        </div>
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [TimeGrid, MonthGrid, CalendarEvent, AgendaRow] },
  }),
}

const monthTemplate = `<gbt-month-grid style="width:560px" [names]="['MON', 'TUE', 'WED', 'THU', 'FRI', 'SAT', 'SUN']" [days]="[
        { id: '1', number: '24', label: '24 February', outside: true }, { id: '2', number: '25', label: '25 February', outside: true }, { id: '3', number: '26', label: '26 February', outside: true }, { id: '4', number: '27', label: '27 February', outside: true }, { id: '5', number: '28', label: '28 February', outside: true }, { id: '6', number: '1', label: '1 March' }, { id: '7', number: '2', label: '2 March' },
        { id: '8', number: '3', label: '3 March', events: [{ id: 'a', title: 'Dentist', color: '#2f8f6f' }] }, { id: '9', number: '4', label: '4 March', today: true, events: [{ id: 'b', title: 'Team' }], more: '+ 2 more' }, { id: '10', number: '5', label: '5 March' }, { id: '11', number: '6', label: '6 March' }, { id: '12', number: '7', label: '7 March' }, { id: '13', number: '8', label: '8 March' }, { id: '14', number: '9', label: '9 March' }
      ]" />`

export const Month: Story = {
  render: () => ({
    template: monthTemplate,
    moduleMetadata: { imports: [TimeGrid, MonthGrid, CalendarEvent, AgendaRow] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }

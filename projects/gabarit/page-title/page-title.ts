import { ChangeDetectionStrategy, Component, input } from '@angular/core'

@Component({
  selector: 'gbt-page-title',
  template: `
    <h1>{{ title() }}</h1>
    @if (summary()) {
      <p>{{ summary() }}</p>
    }
  `,
  styleUrl: './page-title.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class PageTitle {
  title = input.required<string>()
  summary = input('')
}

import { ChangeDetectionStrategy, Component, input } from '@angular/core'

@Component({
  selector: 'gbt-section-header',
  template: `
    <h2>{{ title() }}</h2>
    <ng-content select="[counts]" />
    <span class="gbt-section-header__space"></span>
    <ng-content />
  `,
  styleUrl: './section-header.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SectionHeader {
  title = input.required<string>()
}

@Component({
  selector: 'gbt-selection-bar',
  template: `
    <span class="gbt-selection-bar__label" role="status">{{ label() }}</span>
    <ng-content />
  `,
  styleUrl: './selection-bar.scss',
  host: { role: 'toolbar', '[attr.aria-label]': 'label()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SelectionBar {
  label = input.required<string>()
}
